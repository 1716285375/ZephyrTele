import { describe, expect, it } from "vitest";
import { hasTelegramCredentials } from "./settings";

describe("hasTelegramCredentials", () => {
  it("requires both a positive API ID and a saved API Hash", () => {
    expect(hasTelegramCredentials({ api_id: null, api_hash_set: false })).toBe(false);
    expect(hasTelegramCredentials({ api_id: 123, api_hash_set: false })).toBe(false);
    expect(hasTelegramCredentials({ api_id: null, api_hash_set: true })).toBe(false);
    expect(hasTelegramCredentials({ api_id: 123, api_hash_set: true })).toBe(true);
  });
});
