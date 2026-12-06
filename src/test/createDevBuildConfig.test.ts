import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { afterEach, describe, expect, it } from "vitest";

const temporaryDirectories: string[] = [];

function outputPath(): string {
  const directory = mkdtempSync(join(tmpdir(), "sessiondock-dev-config-"));
  temporaryDirectories.push(directory);
  return join(directory, "config.json");
}

function runGenerator(path: string, publicKey?: string) {
  const env = { ...process.env };
  if (publicKey === undefined) {
    delete env.SESSIONDOCK_DEV_UPDATER_PUBLIC_KEY;
  } else {
    env.SESSIONDOCK_DEV_UPDATER_PUBLIC_KEY = publicKey;
  }
  return spawnSync(
    process.execPath,
    ["scripts/create-dev-build-config.mjs", "2.1.3-dev.8", path, "--updater"],
    { cwd: process.cwd(), env, encoding: "utf8" },
  );
}

afterEach(() => {
  for (const directory of temporaryDirectories.splice(0)) {
    rmSync(directory, { recursive: true, force: true });
  }
});

describe("private Dev build config", () => {
  it("injects the encoded Minisign public key into updater builds", () => {
    const minisignKey = [
      "untrusted comment: minisign public key: 0000000000000000",
      "RWQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
    ].join("\n");
    const publicKey = Buffer.from(minisignKey, "utf8").toString("base64");
    const path = outputPath();

    const result = runGenerator(path, publicKey);

    expect(result.status).toBe(0);
    expect(JSON.parse(readFileSync(path, "utf8"))).toEqual({
      version: "2.1.3-dev.8",
      bundle: { createUpdaterArtifacts: true },
      plugins: { updater: { pubkey: publicKey } },
    });
  });

  it("fails closed when the updater public key is unavailable", () => {
    const path = outputPath();

    const result = runGenerator(path);

    expect(result.status).toBe(1);
    expect(result.stderr).toContain("encoded Minisign public key");
    expect(existsSync(path)).toBe(false);
  });
});