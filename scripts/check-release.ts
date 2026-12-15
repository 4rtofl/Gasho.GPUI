// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Checks the files of a release that pack.ts built (or that were downloaded from one), as what reads them will:
//
//   - manifest.json has the version in Cargo.toml, and an archive for each of RELEASE_TARGETS
//   - each archive is there, with the name, size and SHA-256 manifest.json says
//   - each archive has the program of its machine (gasho-gpui, or gasho-gpui.exe on Windows) at its top and the licenses
//     of pack.ts's LICENSES, and nothing else; a .zip has each entry's CRC-32 checked too
//
//   node scripts/check-release.ts [dir]      dir: dist/release by default
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { RELEASE_TARGETS, ROOT } from "./native.ts";
import { archiveEntries, archiveName, gpuiVersion, MANIFEST, type Manifest, OUT, readManifest, readZip, sha256 } from "./pack.ts";

/** What is wrong with the release in `dir`, against the source in `root`: nothing when it is empty. */
export function check(dir: string, root = ROOT): string[] {
  const problems: string[] = [];
  let manifest: Manifest;
  try {
    manifest = readManifest(dir);
  } catch (e) {
    return [`${MANIFEST}: ${(e as Error).message}`];
  }
  const want = gpuiVersion(root);
  if (manifest.version !== want) problems.push(`${MANIFEST} says ${manifest.version}, not ${want}`);
  const platforms = Object.keys(manifest.platforms ?? {}).sort();
  const missing = Object.keys(RELEASE_TARGETS).filter((p) => !platforms.includes(p));
  if (missing.length > 0) problems.push(`no archive for ${missing.join(", ")}`);

  for (const platform of platforms) {
    const p = manifest.platforms[platform];
    if (p.file !== archiveName(platform)) problems.push(`${platform}: the file is ${p.file}, not ${archiveName(platform)}`);
    const file = path.join(dir, p.file);
    if (!fs.existsSync(file)) {
      problems.push(`${platform}: ${p.file} is not there`);
      continue;
    }
    const size = fs.statSync(file).size;
    const hash = sha256(file);
    if (size !== p.size) problems.push(`${platform}: ${p.file} is ${size} bytes, ${MANIFEST} says ${p.size}`);
    if (hash !== p.sha256) problems.push(`${platform}: ${p.file} has sha256 ${hash}, ${MANIFEST} says ${p.sha256}`);
    let names: string[];
    try {
      names = p.file.endsWith(".zip")
        ? readZip(fs.readFileSync(file)).map((e) => e.name)
        : execFileSync("tar", ["-tzf", file], { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }).split("\n").filter(Boolean).map((e) => e.replace(/^\.\//, ""));
    } catch (e) {
      problems.push(`${platform}: ${p.file} cannot be read: ${(e as Error).message.split("\n")[0]}`);
      continue;
    }
    const want = archiveEntries(platform);
    if (names.join(" ") !== want.join(" ")) problems.push(`${platform}: ${p.file} has ${names.join(", ") || "nothing"}, not ${want.join(", ")}`);
    console.log(`${platform}: ${p.file} ${size} bytes, sha256 ${hash}`);
  }
  return problems;
}

if (import.meta.main) {
  const problems = check(path.resolve(process.argv[2] ?? OUT));
  if (problems.length > 0) {
    for (const p of problems) console.error(`✗ ${p}`);
    process.exit(1);
  }
  console.log(`✓ gasho-gpui ${gpuiVersion()}: ${Object.keys(RELEASE_TARGETS).join(", ")}`);
}
