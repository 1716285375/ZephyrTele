import { describe, expect, it } from "vitest";
import { formatBytes, initials } from "./format";

describe("formatBytes", () => {
  it("uses readable binary units", () => {
    expect(formatBytes(1024)).toBe("1.0 KB");
    expect(formatBytes(10 * 1024 * 1024)).toBe("10 MB");
  });
});

describe("initials", () => {
  it("supports unicode group titles", () => {
    expect(initials("开发者社区")).toBe("开发");
  });
});

