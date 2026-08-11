use std::collections::HashMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use grammers_session::types::{
    ChannelState, DcOption, PeerId, PeerInfo, UpdateState, UpdatesState,
};
use grammers_session::{BoxFuture, Session, SessionData};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct PersistedSession {
    home_dc: i32,
    dc_options: Vec<DcOption>,
    peer_infos: Vec<PeerInfo>,
    updates_state: UpdatesState,
}

impl From<&SessionData> for PersistedSession {
    fn from(data: &SessionData) -> Self {
        Self {
            home_dc: data.home_dc,
            dc_options: data.dc_options.values().cloned().collect(),
            peer_infos: data.peer_infos.values().cloned().collect(),
            updates_state: data.updates_state.clone(),
        }
    }
}

impl From<PersistedSession> for SessionData {
    fn from(value: PersistedSession) -> Self {
        Self {
            home_dc: value.home_dc,
            dc_options: value
                .dc_options
                .into_iter()
                .map(|option| (option.id, option))
                .collect::<HashMap<_, _>>(),
            peer_infos: value
                .peer_infos
                .into_iter()
                .map(|peer| (peer.id(), peer))
                .collect::<HashMap<_, _>>(),
            updates_state: value.updates_state,
        }
    }
}

#[derive(Debug)]
pub enum FileSessionError {
    Poisoned,
    Io(std::io::Error),
    Json(serde_json::Error),
}

impl fmt::Display for FileSessionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Poisoned => write!(formatter, "session lock is poisoned"),
            Self::Io(error) => write!(formatter, "session file error: {error}"),
            Self::Json(error) => write!(formatter, "session data error: {error}"),
        }
    }
}

impl std::error::Error for FileSessionError {}

pub struct FileSession {
    path: PathBuf,
    data: Mutex<SessionData>,
}

impl FileSession {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, FileSessionError> {
        let path = path.as_ref().to_path_buf();
        let data = if path.exists() {
            let bytes = std::fs::read(&path).map_err(FileSessionError::Io)?;
            serde_json::from_slice::<PersistedSession>(&bytes)
                .map(SessionData::from)
                .map_err(FileSessionError::Json)?
        } else {
            SessionData::default()
        };
        Ok(Self {
            path,
            data: Mutex::new(data),
        })
    }

    fn data(&self) -> Result<MutexGuard<'_, SessionData>, FileSessionError> {
        self.data.lock().map_err(|_| FileSessionError::Poisoned)
    }

    fn persist(&self, data: &SessionData) -> Result<(), FileSessionError> {
        let bytes =
            serde_json::to_vec(&PersistedSession::from(data)).map_err(FileSessionError::Json)?;
        std::fs::write(&self.path, bytes).map_err(FileSessionError::Io)
    }
}

impl Session for FileSession {
    type Error = FileSessionError;

    fn home_dc_id(&self) -> Result<i32, Self::Error> {
        Ok(self.data()?.home_dc)
    }

    fn set_home_dc_id(&self, dc_id: i32) -> BoxFuture<'_, Result<(), Self::Error>> {
        Box::pin(async move {
            let mut data = self.data()?;
            data.home_dc = dc_id;
            self.persist(&data)
        })
    }

    fn dc_option(&self, dc_id: i32) -> Result<Option<DcOption>, Self::Error> {
        Ok(self.data()?.dc_options.get(&dc_id).cloned())
    }

    fn set_dc_option(&self, dc_option: &DcOption) -> BoxFuture<'_, Result<(), Self::Error>> {
        let dc_option = dc_option.clone();
        Box::pin(async move {
            let mut data = self.data()?;
            data.dc_options.insert(dc_option.id, dc_option);
            self.persist(&data)
        })
    }

    fn peer(&self, peer: PeerId) -> BoxFuture<'_, Result<Option<PeerInfo>, Self::Error>> {
        Box::pin(async move { Ok(self.data()?.peer_infos.get(&peer).cloned()) })
    }

    fn cache_peer(&self, peer: &PeerInfo) -> BoxFuture<'_, Result<(), Self::Error>> {
        let peer = peer.clone();
        Box::pin(async move {
            let mut data = self.data()?;
            data.peer_infos
                .entry(peer.id())
                .or_insert_with(|| peer.clone())
                .extend_info(&peer);
            self.persist(&data)
        })
    }

    fn updates_state(&self) -> BoxFuture<'_, Result<UpdatesState, Self::Error>> {
        Box::pin(async move { Ok(self.data()?.updates_state.clone()) })
    }

    fn set_update_state(&self, update: UpdateState) -> BoxFuture<'_, Result<(), Self::Error>> {
        Box::pin(async move {
            let mut data = self.data()?;
            match update {
                UpdateState::All(state) => data.updates_state = state,
                UpdateState::Primary { pts, date, seq } => {
                    data.updates_state.pts = pts;
                    data.updates_state.date = date;
                    data.updates_state.seq = seq;
                }
                UpdateState::Secondary { qts } => data.updates_state.qts = qts,
                UpdateState::Channel { id, pts } => {
                    data.updates_state
                        .channels
                        .retain(|channel| channel.id != id);
                    data.updates_state.channels.push(ChannelState { id, pts });
                }
            }
            self.persist(&data)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn persists_home_datacenter() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("telegram.session");
        let session = FileSession::open(&path).unwrap();
        session.set_home_dc_id(4).await.unwrap();
        drop(session);

        assert_eq!(FileSession::open(path).unwrap().home_dc_id().unwrap(), 4);
    }
}
