import { describe, expect, it } from "vitest";
import { parseAppEdition, storageKeyFor } from "../config/edition";

describe("application edition", () => {
  it("keeps Stable as the fail-safe default", () => {
    expect(parseAppEdition(undefined)).toBe("stable");
    expect(parseAppEdition("unexpected")).toBe("stable");
  });

  it("uses isolated persistence keys for Dev", () => {
    expect(storageKeyFor("sessiondock-settings", "stable")).toBe("sessiondock-settings");
    expect(storageKeyFor("sessiondock-settings", "dev")).toBe("sessiondock-settings-dev");
  });
});