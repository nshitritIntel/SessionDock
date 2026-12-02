import { describe, expect, it } from "vitest";
import { formatBuildInfo, type BuildInfo } from "../utils/buildInfo";

const buildInfo: BuildInfo = {
  edition: "Development",
  version: "2.1.3-dev.7",
  package_version: "2.1.3-dev.7",
  commit_sha: "0123456789abcdef",
  branch: "develop",
  build_date: "2026-12-02T10:00:00Z",
  build_number: "7",
  update_channel: "development-private",
  operating_system: "windows",
  architecture: "x86_64",
};

describe("build information", () => {
  it("formats every troubleshooting field without losing source identity", () => {
    const report = formatBuildInfo(buildInfo);

    expect(report).toContain("Edition: Development");
    expect(report).toContain("Version: 2.1.3-dev.7");
    expect(report).toContain("Commit: 0123456789abcdef");
    expect(report).toContain("Branch: develop");
    expect(report).toContain("Build number: 7");
    expect(report).toContain("Update channel: development-private");
    expect(report).toContain("Operating system: windows");
    expect(report).toContain("Architecture: x86_64");
  });
});
