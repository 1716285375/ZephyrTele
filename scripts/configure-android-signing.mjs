import { readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const gradlePath = "src-tauri/gen/android/app/build.gradle.kts";
const marker = "val zephyrTeleKeystorePropertiesFile";
const androidAnchor = "android {";
const buildTypesAnchor = "    buildTypes {";
const releaseAnchor = '        getByName("release") {';

export function configureAndroidSigning(source) {
  if (source.includes(marker)) {
    return source;
  }

  for (const anchor of [androidAnchor, buildTypesAnchor, releaseAnchor]) {
    if (!source.includes(anchor)) {
      throw new Error(`Unable to configure Android signing: missing ${anchor}`);
    }
  }

  source = source.replace(
    androidAnchor,
    `val zephyrTeleKeystorePropertiesFile = rootProject.file("keystore.properties")
val zephyrTeleKeystoreProperties = Properties().apply {
    zephyrTeleKeystorePropertiesFile.inputStream().use { load(it) }
}

${androidAnchor}`,
  );

  source = source.replace(
    buildTypesAnchor,
    `    signingConfigs {
        create("release") {
            keyAlias = zephyrTeleKeystoreProperties.getProperty("keyAlias")
            keyPassword = zephyrTeleKeystoreProperties.getProperty("password")
            storeFile = file(zephyrTeleKeystoreProperties.getProperty("storeFile"))
            storePassword = zephyrTeleKeystoreProperties.getProperty("password")
        }
    }
${buildTypesAnchor}`,
  );

  source = source.replace(
    releaseAnchor,
    `${releaseAnchor}
            signingConfig = signingConfigs.getByName("release")`,
  );

  return source;
}

const entrypoint = process.argv[1];

if (entrypoint && import.meta.url === pathToFileURL(resolve(entrypoint)).href) {
  const source = await readFile(gradlePath, "utf8");
  const configured = configureAndroidSigning(source);
  await writeFile(gradlePath, configured);
  console.log(
    configured === source
      ? "Android signing is already configured."
      : "Configured Android release signing.",
  );
}
