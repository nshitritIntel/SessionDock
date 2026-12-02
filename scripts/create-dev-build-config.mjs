import { writeFileSync } from "node:fs";
import { resolve } from "node:path";

const [, , version, outputPath] = process.argv;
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

writeFileSync(
  resolve(outputPath),
  `${JSON.stringify({ version }, null, 2)}\n`,
  {
    encoding: "utf8",
    flag: "wx",
  },
);
