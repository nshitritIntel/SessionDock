import { writeFileSync } from "node:fs";
import { resolve } from "node:path";

const [, , version, outputPath, mode] = process.argv;
const prereleasePattern = /^\d+\.\d+\.\d+-(?:dev|rc)\.\d+$/;

if (!version || !prereleasePattern.test(version)) {
  console.error(
    "Version must use MAJOR.MINOR.PATCH-dev.N or MAJOR.MINOR.PATCH-rc.N.",
  );
  process.exit(1);
}

if (!outputPath) {
  console.error("An output path is required.");
  process.exit(1);
}

if (mode && mode !== "--updater") {
  console.error("The optional mode must be --updater.");
  process.exit(1);
}

const config = { version };
if (mode === "--updater") {
  const updaterPublicKey = process.env.SESSIONDOCK_DEV_UPDATER_PUBLIC_KEY?.trim();
  let decodedPublicKey;
  try {
    decodedPublicKey = Buffer.from(updaterPublicKey ?? "", "base64").toString("utf8");
  } catch {
    decodedPublicKey = "";
  }
  const publicKeyLines = decodedPublicKey.trim().split(/\r?\n/);
  if (
    !updaterPublicKey ||
    !/^[A-Za-z0-9+/]+={0,2}$/.test(updaterPublicKey) ||
    updaterPublicKey.length % 4 !== 0 ||
    publicKeyLines.length !== 2 ||
    !publicKeyLines[0].startsWith("untrusted comment:") ||
    !/^[A-Za-z0-9+/]+={0,2}$/.test(publicKeyLines[1])
  ) {
    console.error("SESSIONDOCK_DEV_UPDATER_PUBLIC_KEY must contain an encoded Minisign public key.");
    process.exit(1);
  }
  config.bundle = { createUpdaterArtifacts: true };
  config.plugins = { updater: { pubkey: updaterPublicKey } };
}

writeFileSync(
  resolve(outputPath),
  `${JSON.stringify(config, null, 2)}\n`,
  {
    encoding: "utf8",
    flag: "wx",
  },
);
