import assert from "node:assert/strict";
import test from "node:test";

import { configureAndroidSigning } from "./configure-android-signing.mjs";

const template = `import java.util.Properties

android {
    buildTypes {
        getByName("debug") {
        }
        getByName("release") {
        }
    }
}
`;

test("configures the jiezcode release keystore", () => {
  const configured = configureAndroidSigning(template);

  assert.match(configured, /rootProject\.file\("keystore\.properties"\)/);
  assert.match(configured, /keyAlias = zephyrTeleKeystoreProperties/);
  assert.match(
    configured,
    /signingConfig = signingConfigs\.getByName\("release"\)/,
  );
});

test("is idempotent", () => {
  const configured = configureAndroidSigning(template);

  assert.equal(configureAndroidSigning(configured), configured);
});

test("rejects an unexpected Gradle template", () => {
  assert.throws(
    () => configureAndroidSigning("android {}"),
    /missing\s+buildTypes/,
  );
});
