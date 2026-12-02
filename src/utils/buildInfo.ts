export interface BuildInfo {
  edition: string;
  version: string;
  package_version: string;
  commit_sha: string;
  branch: string;
  build_date: string;
  build_number: string;
  update_channel: string;
  operating_system: string;
  architecture: string;
}

export function formatBuildInfo(info: BuildInfo): string {
  return [
    "SessionDock Build Information",
    `Edition: ${info.edition}`,
    `Version: ${info.version}`,
    `Package version: ${info.package_version}`,
    `Commit: ${info.commit_sha}`,
    `Branch: ${info.branch}`,
    `Build date: ${info.build_date}`,
    `Build number: ${info.build_number}`,
    `Update channel: ${info.update_channel}`,
    `Operating system: ${info.operating_system}`,
    `Architecture: ${info.architecture}`,
  ].join("\n");
}
