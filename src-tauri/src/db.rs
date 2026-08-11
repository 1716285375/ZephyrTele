use std::collections::HashMap;
use std::path::Path;
use std::str::FromStr;

use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{QueryBuilder, Sqlite, SqlitePool};

use crate::error::AppResult;
use crate::models::{GroupSummary, ResourceItem, ResourceKind};

const SCHEMA: &str = r#"
PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS groups (
    id INTEGER PRIMARY KEY,
    title TEXT NOT NULL,
    username TEXT,
    kind TEXT NOT NULL,
    unread_count INTEGER NOT NULL DEFAULT 0,
    last_message_at TEXT,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS messages (
    group_id INTEGER NOT NULL,
    message_id INTEGER NOT NULL,
    text TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL,
    PRIMARY KEY (group_id, message_id),
    FOREIGN KEY (group_id) REFERENCES groups(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS resources (
    id TEXT PRIMARY KEY,
    group_id INTEGER NOT NULL,
    message_id INTEGER NOT NULL,
    kind TEXT NOT NULL,
    text TEXT NOT NULL DEFAULT '',
    file_name TEXT,
    mime_type TEXT,
    size INTEGER,
    created_at TEXT NOT NULL,
    local_path TEXT,
    FOREIGN KEY (group_id, message_id) REFERENCES messages(group_id, message_id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_resources_group_kind
    ON resources(group_id, kind, created_at DESC);
"#;

#[derive(Debug, Clone)]
pub struct NewResource {
    pub id: String,
    pub group_id: i64,
    pub message_id: i32,
    pub kind: ResourceKind,
    pub text: String,
    pub file_name: Option<String>,
    pub mime_type: Option<String>,
    pub size: Option<i64>,
    pub created_at: String,
}

#[derive(Clone)]
pub struct Database {
    pool: SqlitePool,
}

impl Database {
    pub async fn connect(path: &Path) -> AppResult<Self> {
        let options = SqliteConnectOptions::from_str(path.to_string_lossy().as_ref())?
            .create_if_missing(true)
            .foreign_keys(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(options)
            .await?;
        for statement in SCHEMA
            .split(';')
            .map(str::trim)
            .filter(|sql| !sql.is_empty())
        {
            sqlx::query(statement).execute(&pool).await?;
        }
        Ok(Self { pool })
    }

    pub async fn upsert_group(
        &self,
        id: i64,
        title: &str,
        username: Option<&str>,
        kind: &str,
        unread_count: i64,
        last_message_at: Option<&str>,
    ) -> AppResult<()> {
        sqlx::query(
            r#"INSERT INTO groups (id, title, username, kind, unread_count, last_message_at)
               VALUES (?, ?, ?, ?, ?, ?)
               ON CONFLICT(id) DO UPDATE SET
                 title = excluded.title,
                 username = excluded.username,
                 kind = excluded.kind,
                 unread_count = excluded.unread_count,
                 last_message_at = COALESCE(excluded.last_message_at, groups.last_message_at),
                 updated_at = CURRENT_TIMESTAMP"#,
        )
        .bind(id)
        .bind(title)
        .bind(username)
        .bind(kind)
        .bind(unread_count)
        .bind(last_message_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn upsert_message(
        &self,
        group_id: i64,
        message_id: i32,
        text: &str,
        created_at: &str,
    ) -> AppResult<()> {
        sqlx::query(
            r#"INSERT INTO messages (group_id, message_id, text, created_at)
               VALUES (?, ?, ?, ?)
               ON CONFLICT(group_id, message_id) DO UPDATE SET
                 text = excluded.text, created_at = excluded.created_at"#,
        )
        .bind(group_id)
        .bind(message_id)
        .bind(text)
        .bind(created_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn upsert_resource(&self, resource: &NewResource) -> AppResult<()> {
        sqlx::query(
            r#"INSERT INTO resources
               (id, group_id, message_id, kind, text, file_name, mime_type, size, created_at)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
               ON CONFLICT(id) DO UPDATE SET
                 text = excluded.text,
                 file_name = excluded.file_name,
                 mime_type = excluded.mime_type,
                 size = excluded.size,
                 created_at = excluded.created_at"#,
        )
        .bind(&resource.id)
        .bind(resource.group_id)
        .bind(resource.message_id)
        .bind(resource.kind.as_str())
        .bind(&resource.text)
        .bind(&resource.file_name)
        .bind(&resource.mime_type)
        .bind(resource.size)
        .bind(&resource.created_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn groups(&self) -> AppResult<Vec<GroupSummary>> {
        Ok(sqlx::query_as::<_, GroupSummary>(
            r#"SELECT g.id, g.title, g.username, g.kind, g.unread_count, g.last_message_at,
                      COUNT(DISTINCT m.message_id) AS synced_messages,
                      COUNT(DISTINCT r.id) AS synced_resources
               FROM groups g
               LEFT JOIN messages m ON m.group_id = g.id
               LEFT JOIN resources r ON r.group_id = g.id
               GROUP BY g.id
               ORDER BY COALESCE(g.last_message_at, g.updated_at) DESC"#,
        )
        .fetch_all(&self.pool)
        .await?)
    }

    pub async fn list_resources(
        &self,
        group_id: i64,
        kind: Option<ResourceKind>,
    ) -> AppResult<Vec<ResourceItem>> {
        let mut query = QueryBuilder::<Sqlite>::new(
            "SELECT id, group_id, message_id, kind, text, file_name, mime_type, size, created_at, local_path FROM resources WHERE group_id = ",
        );
        query.push_bind(group_id);
        if let Some(kind) = kind {
            query.push(" AND kind = ").push_bind(kind.as_str());
        }
        query.push(" ORDER BY created_at DESC, message_id DESC LIMIT 5000");
        Ok(query
            .build_query_as::<ResourceItem>()
            .fetch_all(&self.pool)
            .await?)
    }

    pub async fn list_downloaded_resources(
        &self,
        kind: Option<ResourceKind>,
    ) -> AppResult<Vec<ResourceItem>> {
        let mut query = QueryBuilder::<Sqlite>::new(
            "SELECT id, group_id, message_id, kind, text, file_name, mime_type, size, created_at, local_path FROM resources WHERE local_path IS NOT NULL",
        );
        if let Some(kind) = kind {
            query.push(" AND kind = ").push_bind(kind.as_str());
        }
        query.push(" ORDER BY created_at DESC, message_id DESC LIMIT 5000");
        Ok(query
            .build_query_as::<ResourceItem>()
            .fetch_all(&self.pool)
            .await?)
    }

    pub async fn selected_resources(
        &self,
        group_id: i64,
        resource_ids: &[String],
    ) -> AppResult<Vec<ResourceItem>> {
        if resource_ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut query = QueryBuilder::<Sqlite>::new(
            "SELECT id, group_id, message_id, kind, text, file_name, mime_type, size, created_at, local_path FROM resources WHERE group_id = ",
        );
        query.push_bind(group_id).push(" AND id IN (");
        let mut separated = query.separated(", ");
        for resource_id in resource_ids {
            separated.push_bind(resource_id);
        }
        separated.push_unseparated(") ORDER BY created_at DESC, message_id DESC");
        Ok(query
            .build_query_as::<ResourceItem>()
            .fetch_all(&self.pool)
            .await?)
    }

    pub async fn set_local_path(&self, resource_id: &str, path: &Path) -> AppResult<()> {
        sqlx::query("UPDATE resources SET local_path = ? WHERE id = ?")
            .bind(path.to_string_lossy().as_ref())
            .bind(resource_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn clear_local_path(&self, resource_id: &str) -> AppResult<()> {
        sqlx::query("UPDATE resources SET local_path = NULL WHERE id = ?")
            .bind(resource_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn resource_counts(&self) -> AppResult<HashMap<ResourceKind, i64>> {
        let rows = sqlx::query_as::<_, (String, i64)>(
            "SELECT kind, COUNT(*) FROM resources GROUP BY kind",
        )
        .fetch_all(&self.pool)
        .await?;
        let mut counts = ResourceKind::ALL
            .into_iter()
            .map(|kind| (kind, 0))
            .collect::<HashMap<_, _>>();
        for (kind, count) in rows {
            if let Ok(kind) = kind.parse() {
                counts.insert(kind, count);
            }
        }
        Ok(counts)
    }

    pub async fn downloaded_counts(&self) -> AppResult<HashMap<ResourceKind, i64>> {
        let rows = sqlx::query_as::<_, (String, i64)>(
            "SELECT kind, COUNT(*) FROM resources WHERE local_path IS NOT NULL GROUP BY kind",
        )
        .fetch_all(&self.pool)
        .await?;
        let mut counts = ResourceKind::ALL
            .into_iter()
            .map(|kind| (kind, 0))
            .collect::<HashMap<_, _>>();
        for (kind, count) in rows {
            if let Ok(kind) = kind.parse() {
                counts.insert(kind, count);
            }
        }
        Ok(counts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn filters_resources_by_kind() {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::connect(&dir.path().join("test.db"))
            .await
            .unwrap();
        db.upsert_group(1, "Test", None, "group", 0, None)
            .await
            .unwrap();
        db.upsert_message(1, 7, "hello", "2026-01-01T00:00:00Z")
            .await
            .unwrap();
        for kind in [ResourceKind::Text, ResourceKind::Photo] {
            db.upsert_resource(&NewResource {
                id: format!("1:7:{}", kind.as_str()),
                group_id: 1,
                message_id: 7,
                kind,
                text: "hello".into(),
                file_name: None,
                mime_type: None,
                size: None,
                created_at: "2026-01-01T00:00:00Z".into(),
            })
            .await
            .unwrap();
        }

        let photos = db
            .list_resources(1, Some(ResourceKind::Photo))
            .await
            .unwrap();
        assert_eq!(photos.len(), 1);
        assert_eq!(photos[0].kind, "photo");
    }

    #[tokio::test]
    async fn lists_and_counts_only_downloaded_resources() {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::connect(&dir.path().join("downloads.db"))
            .await
            .unwrap();
        db.upsert_group(1, "Test", None, "group", 0, None)
            .await
            .unwrap();
        db.upsert_message(1, 8, "downloaded", "2026-01-01T00:00:00Z")
            .await
            .unwrap();
        db.upsert_message(1, 9, "pending", "2026-01-02T00:00:00Z")
            .await
            .unwrap();
        for (id, message_id, kind) in [
            ("downloaded", 8, ResourceKind::Photo),
            ("pending", 9, ResourceKind::File),
        ] {
            db.upsert_resource(&NewResource {
                id: id.into(),
                group_id: 1,
                message_id,
                kind,
                text: id.into(),
                file_name: None,
                mime_type: None,
                size: None,
                created_at: "2026-01-01T00:00:00Z".into(),
            })
            .await
            .unwrap();
        }
        db.set_local_path("downloaded", Path::new("downloads/photo.jpg"))
            .await
            .unwrap();

        let resources = db.list_downloaded_resources(None).await.unwrap();
        let counts = db.downloaded_counts().await.unwrap();

        assert_eq!(resources.len(), 1);
        assert_eq!(resources[0].id, "downloaded");
        assert_eq!(counts[&ResourceKind::Photo], 1);
        assert_eq!(counts[&ResourceKind::File], 0);
    }

    #[tokio::test]
    async fn selects_only_requested_resources_from_the_group() {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::connect(&dir.path().join("selected.db"))
            .await
            .unwrap();
        for (group_id, title) in [(1, "One"), (2, "Two")] {
            db.upsert_group(group_id, title, None, "group", 0, None)
                .await
                .unwrap();
            db.upsert_message(group_id, 1, title, "2026-01-01T00:00:00Z")
                .await
                .unwrap();
            db.upsert_resource(&NewResource {
                id: format!("{group_id}:1:text"),
                group_id,
                message_id: 1,
                kind: ResourceKind::Text,
                text: title.into(),
                file_name: None,
                mime_type: None,
                size: None,
                created_at: "2026-01-01T00:00:00Z".into(),
            })
            .await
            .unwrap();
        }
        db.upsert_message(1, 2, "second", "2026-01-02T00:00:00Z")
            .await
            .unwrap();
        db.upsert_resource(&NewResource {
            id: "1:2:file".into(),
            group_id: 1,
            message_id: 2,
            kind: ResourceKind::File,
            text: "second".into(),
            file_name: Some("second.bin".into()),
            mime_type: None,
            size: None,
            created_at: "2026-01-02T00:00:00Z".into(),
        })
        .await
        .unwrap();

        let selected = db
            .selected_resources(1, &["1:2:file".into(), "2:1:text".into()])
            .await
            .unwrap();

        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].id, "1:2:file");
    }
}
