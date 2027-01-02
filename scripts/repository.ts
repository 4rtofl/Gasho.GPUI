// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// The repositories from which apt, dnf and pacman get Gasho Canary, and the cask of Homebrew's tap
// (4rtofl/Gasho.Epic#2168). Once a day repositories.yml takes the packages of the newest release (packages.ts), signs them
// with the key KEY_FINGERPRINT, and publishes them:
//
//   the release gpui-packages-v<version>   what signing makes that is large or of one version alone: the .rpm with its
//                                          signature in it, and the .sig of pacman's package. The .deb and pacman's
//                                          package stay in the app's own release, as they are
//   repository.json on the branch packages every index of every repository, the key and the cask, in one file: one
//                                          commit switches all of them from a version to the next, or none
//
// The Worker of infra/install answers https://gasho.4rtofl.org/gpui/ with them (src/repository.ts there): the indexes from
// repository.json, and a package by a redirect to its release, which its name tells. A run that fails before the commit
// leaves the repositories as they were, and the next one does all of it again.
//
//   node scripts/repository.ts plan              says in $GITHUB_OUTPUT the version to publish, if it is not out yet
//   node scripts/repository.ts sign <in> <out>   signs the packages in the folder <in> into <out>. The key is read from
//                                                GASHO_PACKAGES_KEY and GASHO_PACKAGES_PASSPHRASE, and is gone after it
//   node scripts/repository.ts publish <out>     makes the release, and then the commit on the branch
//   node scripts/repository.ts cask <file>       writes the published cask into <file>, of a checkout of the tap
//
// Gasho (Stable) has none yet. It gets its own by being in APPS: its packages have other names, and its version tells its
// releases (releaseTag).
import { execFileSync, spawnSync } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import zlib from "node:zlib";
import { type MacApp, GASHO_CANARY, packageFiles } from "./app.ts";
import { BASE, cask } from "./cask.ts";

/** The key that signs all of it: "Gasho Packages". Its public part is gasho.asc, and README.md says the same. */
export const KEY_FINGERPRINT = "ED770E490FC311E8BBF64E4F2BB6856AD7C8B44B";
export const BRANCH = "packages";
export const REPOSITORY_FILE = "repository.json";
const REPO = "4rtofl/Gasho.GPUI";
/** The apps that have packages. */
const APPS: MacApp[] = [GASHO_CANARY];

/** What is published: the versions, each file by its path after /gpui/ (in base64), and the casks by their name. */
export interface Repository {
  versions: Record<string, string>;
  files: Record<string, string>;
  casks: Record<string, string>;
}

const VERSION_RE = /^\d{1,9}\.\d{1,9}\.\d{1,9}$/;
const sha256 = (b: Buffer | string) => crypto.createHash("sha256").update(b).digest("hex");

/** The tag of the app's own release of `version` (as infra/install's releaseFiles), and of what signing made of it. */
export function releaseTag(version: string): string {
  return `${Number(version.split(".")[2]) >= 100 ? "gpui-stable-v" : "gpui-v"}${version}`;
}
export function signedTag(version: string): string {
  return `gpui-packages-v${version}`;
}

/** Runs gpg with the key that was given to withKey. What gpg says is not shown: it has the key's user id. */
export interface Signer {
  gpg(...args: string[]): Buffer;
  sign(data: string | Buffer, how: "--detach-sign" | "--clearsign", armor?: boolean): Buffer;
  /** The public key, in ASCII. */
  publicKey: string;
  home: string;
  passphraseFile: string;
}

/**
 * Lets `use` sign with `key` (the secret key, in ASCII), whose fingerprint has to be `fingerprint`. It is in a folder of
 * this user alone while `use` runs, and never in an argument, the environment of a program, or what is printed.
 */
export function withKey<T>(key: string, passphrase: string, fingerprint: string, use: (signer: Signer) => T): T {
  const home = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-key-"));
  fs.chmodSync(home, 0o700);
  const env = { PATH: process.env.PATH, GNUPGHOME: home, LC_ALL: "C" };
  const passphraseFile = path.join(home, "passphrase");
  const gpg = (input: string | Buffer | undefined, ...args: string[]) => {
    const all = ["--batch", "--no-tty", "--quiet", "--pinentry-mode", "loopback", "--passphrase-file", passphraseFile, ...args];
    const r = spawnSync("gpg", all, { env, input, maxBuffer: 64 << 20 });
    if (r.status !== 0) throw new Error(`gpg ${args[0]} failed (${r.error?.message ?? `exit ${r.status}`})`);
    return r.stdout;
  };
  try {
    fs.writeFileSync(passphraseFile, passphrase, { mode: 0o600 });
    gpg(key, "--import");
    const listed = gpg(undefined, "--list-secret-keys", "--with-colons").toString();
    const primaries = [...listed.matchAll(/^sec:.*\n(?:(?!sec:).*\n)*?fpr:+([0-9A-F]+):/gm)].map((m) => m[1]);
    if (primaries.length !== 1 || primaries[0] !== fingerprint) throw new Error(`the key is not ${fingerprint}, but ${primaries.join(", ") || "no secret key"}`);
    const sign: Signer["sign"] = (data, how, armor = false) => gpg(Buffer.from(data as string), "--local-user", fingerprint, "--digest-algo", "SHA256", ...(armor ? ["--armor"] : []), "--output", "-", how);
    const publicKey = gpg(undefined, "--armor", "--export-options", "export-minimal", "--export", fingerprint).toString();
    return use({ gpg: (...args) => gpg(undefined, ...args), sign, publicKey, home, passphraseFile });
  } finally {
    spawnSync("gpgconf", ["--kill", "all"], { env });
    fs.rmSync(home, { recursive: true, force: true });
  }
}

/** apt's indexes of the .deb files: the folder dists/gasho, with the component main. */
export function aptIndexes(debs: string[], signer: Pick<Signer, "sign">, now: Date): Record<string, Buffer> {
  const packages = debs
    .map((file) => {
      const bytes = fs.readFileSync(file);
      const control = execFileSync("dpkg-deb", ["--field", file], { encoding: "utf8" }).trimEnd();
      return `${control}\nFilename: pool/${path.basename(file)}\nSize: ${bytes.length}\nSHA256: ${sha256(bytes)}\n`;
    })
    .join("\n");
  const index = { "main/binary-amd64/Packages": Buffer.from(packages), "main/binary-amd64/Packages.gz": zlib.gzipSync(packages) };
  const release = [
    "Origin: Gasho",
    "Label: Gasho",
    "Suite: gasho",
    "Codename: gasho",
    `Date: ${now.toUTCString().replace("GMT", "+0000")}`,
    "Architectures: amd64",
    "Components: main",
    "Description: Gasho's apps",
    "SHA256:",
    ...Object.entries(index).map(([name, b]) => ` ${sha256(b)} ${b.length} ${name}`),
    "",
  ].join("\n");
  const files = { ...index, Release: Buffer.from(release), "Release.gpg": signer.sign(release, "--detach-sign", true), InRelease: signer.sign(release, "--clearsign") };
  return Object.fromEntries(Object.entries(files).map(([name, b]) => [`apt/dists/gasho/${name}`, b]));
}

/** What .PKGINFO of a pacman package says: several values where a name comes again. */
function packageInfo(file: string): Record<string, string[]> {
  const text = execFileSync("tar", ["--zstd", "-xOf", file, ".PKGINFO"], { encoding: "utf8" });
  const info: Record<string, string[]> = {};
  for (const [, name, value] of text.matchAll(/^([a-z]+) = (.*)$/gm)) (info[name] ??= []).push(value);
  return info;
}

/** pacman's databases of the packages: gasho.db, and gasho.files, which has the packages' files too. As repo-add makes. */
export function pacmanIndexes(packages: string[], signer: Pick<Signer, "sign">): Record<string, Buffer> {
  const out: Record<string, Buffer> = {};
  for (const kind of ["db", "files"]) {
    const dir = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-pacman-"));
    try {
      for (const file of packages) {
        const bytes = fs.readFileSync(file);
        const info = packageInfo(file);
        const fields: [string, string[] | undefined][] = [
          ["FILENAME", [path.basename(file)]],
          ["NAME", info.pkgname],
          ["BASE", info.pkgbase ?? info.pkgname],
          ["VERSION", info.pkgver],
          ["DESC", info.pkgdesc],
          ["CSIZE", [String(bytes.length)]],
          ["ISIZE", info.size],
          ["SHA256SUM", [sha256(bytes)]],
          ["URL", info.url],
          ["LICENSE", info.license],
          ["ARCH", info.arch],
          ["BUILDDATE", info.builddate],
          ["PACKAGER", info.packager],
          ["REPLACES", info.replaces],
          ["CONFLICTS", info.conflict],
          ["PROVIDES", info.provides],
          ["DEPENDS", info.depend],
          ["OPTDEPENDS", info.optdepend],
        ];
        const folder = path.join(dir, `${info.pkgname[0]}-${info.pkgver[0]}`);
        fs.mkdirSync(folder);
        fs.writeFileSync(path.join(folder, "desc"), fields.flatMap(([name, values]) => (values ? [`%${name}%\n${values.join("\n")}\n\n`] : [])).join(""));
        if (kind === "files") {
          const has = execFileSync("tar", ["--zstd", "-tf", file], { encoding: "utf8", maxBuffer: 64 << 20 }).split("\n");
          fs.writeFileSync(path.join(folder, "files"), `%FILES%\n${has.filter((f) => f && !f.startsWith(".")).sort().join("\n")}\n`);
        }
      }
      const tar = execFileSync("tar", ["--sort=name", "--owner=0", "--group=0", "--numeric-owner", "--mtime=@0", "-cf", "-", "-C", dir, ...fs.readdirSync(dir).sort()], { maxBuffer: 64 << 20 });
      const db = zlib.gzipSync(tar);
      out[`arch/x86_64/gasho.${kind}`] = db;
      out[`arch/x86_64/gasho.${kind}.sig`] = signer.sign(db, "--detach-sign");
    } finally {
      fs.rmSync(dir, { recursive: true, force: true });
    }
  }
  return out;
}

/** Signs the .rpm in its place. */
export function signRpm(file: string, signer: Signer, fingerprint: string): void {
  const extra = `--batch --no-tty --pinentry-mode loopback --passphrase-file ${signer.passphraseFile}`;
  // Ubuntu's rpm asks for gpg2, which its gnupg has no more.
  const gpg = execFileSync("sh", ["-c", "command -v gpg"], { encoding: "utf8" }).trim();
  const args = ["--define", `__gpg ${gpg}`, "--define", `_gpg_name ${fingerprint}`, "--define", `_gpg_sign_cmd_extra_args ${extra}`, "--define", "_gpg_digest_algo sha256", "--addsign", file];
  const r = spawnSync("rpmsign", args, { env: { PATH: process.env.PATH, HOME: signer.home, GNUPGHOME: signer.home, LC_ALL: "C" } });
  if (r.status !== 0) throw new Error(`rpmsign of ${path.basename(file)} failed (${r.error?.message ?? `exit ${r.status}`})`);
}

/** dnf's indexes of the signed .rpm files. */
export function rpmIndexes(rpms: string[], signer: Pick<Signer, "sign">): Record<string, Buffer> {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "gasho-rpm-"));
  try {
    fs.mkdirSync(path.join(dir, "packages"));
    for (const file of rpms) fs.copyFileSync(file, path.join(dir, "packages", path.basename(file)));
    execFileSync("createrepo_c", ["--quiet", "--no-database", "--compress-type", "gz", "--general-compress-type", "gz", dir], { stdio: ["ignore", "ignore", "inherit"] });
    const made = fs.readdirSync(path.join(dir, "repodata")).sort();
    const files = Object.fromEntries(made.map((f) => [`rpm/repodata/${f}`, fs.readFileSync(path.join(dir, "repodata", f))]));
    return { ...files, "rpm/repodata/repomd.xml.asc": signer.sign(files["rpm/repodata/repomd.xml"], "--detach-sign", true) };
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

/** What dnf reads to know of the repository: README.md has people put it in /etc/yum.repos.d/. */
export const DNF_REPO = ["[gasho]", "name=Gasho", `baseurl=${BASE}/rpm`, "enabled=1", "gpgcheck=1", "repo_gpgcheck=1", "metadata_expire=6h", `gpgkey=${BASE}/gasho.asc`, ""].join("\n");

/**
 * Signs the packages of `versions` (an app's package name and its version) that are in `dir`, as packageFiles names them, and
 * writes into `out` what publish puts out: repository.json, and in the folder signed/<version>/ the files of its release.
 */
export function signAll(dir: string, out: string, versions: Record<string, string>, key: string, passphrase: string, fingerprint = KEY_FINGERPRINT, now = new Date()): Repository {
  fs.rmSync(out, { recursive: true, force: true });
  const apps = Object.entries(versions).map(([name, version]) => {
    const app = APPS.find((a) => a.package === name);
    if (!app || !VERSION_RE.test(version)) throw new Error(`no packages of ${name} ${version}`);
    const signed = path.join(out, "signed", version);
    fs.mkdirSync(signed, { recursive: true });
    return { app, version, files: packageFiles(app, version), signed };
  });
  const repository = withKey(key, passphrase, fingerprint, (signer): Repository => {
    for (const { files, signed } of apps) {
      fs.copyFileSync(path.join(dir, files.rpm), path.join(signed, files.rpm));
      signRpm(path.join(signed, files.rpm), signer, fingerprint);
      fs.writeFileSync(path.join(signed, `${files.archlinux}.sig`), signer.sign(fs.readFileSync(path.join(dir, files.archlinux)), "--detach-sign"));
    }
    const files: Record<string, Buffer> = {
      ...aptIndexes(apps.map(({ files }) => path.join(dir, files.deb)), signer, now),
      ...rpmIndexes(apps.map(({ files, signed }) => path.join(signed, files.rpm)), signer),
      ...pacmanIndexes(apps.map(({ files }) => path.join(dir, files.archlinux)), signer),
      "gasho.asc": Buffer.from(signer.publicKey),
      "gasho.repo": Buffer.from(DNF_REPO),
    };
    // What the app asks where a package manager keeps it: the newest version its command gets, in the form of a release's
    // manifest.json (crates/core/src/self_update/feed.rs).
    for (const { app, version } of apps) files[`packages/${app.package}.json`] = Buffer.from(`${JSON.stringify({ version, platforms: {} })}\n`);
    return {
      versions,
      files: Object.fromEntries(Object.entries(files).sort(([a], [b]) => (a < b ? -1 : 1)).map(([name, b]) => [name, b.toString("base64")])),
      casks: Object.fromEntries(apps.map(({ app, version, files }) => [app.package, cask(app, version, { dmg: sha256(fs.readFileSync(path.join(dir, files.dmg))), brew: sha256(fs.readFileSync(path.join(dir, files.brew))) })])),
    };
  });
  const text = `${JSON.stringify(repository, null, 1)}\n`;
  if (/PRIVATE KEY/.test(text)) throw new Error("a private key is in what is to be published");
  fs.writeFileSync(path.join(out, REPOSITORY_FILE), text);
  return repository;
}

const gh = (...args: string[]) => execFileSync("gh", args, { encoding: "utf8", stdio: ["ignore", "pipe", "inherit"], maxBuffer: 64 << 20 });
const git = (input: string | undefined, ...args: string[]) => execFileSync("git", args, { encoding: "utf8", input, stdio: ["pipe", "pipe", "inherit"], maxBuffer: 64 << 20 }).trim();

/** The commit of the branch on GitHub, and what it publishes: undefined before the first. */
function published(): { commit: string; repository: Repository } | undefined {
  const commit = git(undefined, "ls-remote", "origin", `refs/heads/${BRANCH}`).split("\t")[0];
  if (!commit) return undefined;
  git(undefined, "fetch", "--quiet", "--depth=1", "origin", commit);
  return { commit, repository: JSON.parse(git(undefined, "show", `${commit}:${REPOSITORY_FILE}`)) as Repository };
}

/** Whether `a` is newer than `b`, both x.y.z. */
export function newer(a: string, b: string): boolean {
  const [x, y] = [a, b].map((v) => v.split(".").map(Number));
  const at = x.findIndex((n, i) => n !== y[i]);
  return at >= 0 && x[at] > y[at];
}

/** The version to publish, of the newest release and the one that is out: none when it is not newer, or has no packages. */
export function toPublish(newest: { version: string; assets: string[] }, out: string | undefined): { version?: string; why: string } {
  const { version, assets } = newest;
  const lacks = Object.values(packageFiles(GASHO_CANARY, version)).filter((f) => !assets.includes(f));
  if (!VERSION_RE.test(version)) return { why: `the newest release is ${version}, which is no version` };
  if (lacks.length > 0) return { why: `the release of ${version} has no ${lacks.join(", ")}` };
  if (out !== undefined && !newer(version, out)) return { why: `${out} is out, and the newest release is ${version}` };
  return { version, why: `${version} comes after ${out ?? "nothing"}` };
}

function plan(): void {
  const release = JSON.parse(gh("release", "view", "-R", REPO, "--json", "tagName,assets")) as { tagName: string; assets: { name: string }[] };
  const newest = { version: release.tagName.replace(/^gpui-v/, ""), assets: release.assets.map((a) => a.name) };
  const { version, why } = toPublish(newest, published()?.repository.versions[GASHO_CANARY.package]);
  console.log(`::notice::${why}${version ? "" : ": nothing to publish"}`);
  if (process.env.GITHUB_OUTPUT) fs.appendFileSync(process.env.GITHUB_OUTPUT, `version=${version ?? ""}\n`);
}

/** Puts the signed files on releases of their own, and then the repository on the branch: the last step alone is seen. */
function publish(out: string): void {
  const text = fs.readFileSync(path.join(out, REPOSITORY_FILE), "utf8");
  for (const version of Object.values((JSON.parse(text) as Repository).versions)) {
    const tag = signedTag(version);
    const dir = path.join(out, "signed", version);
    const files = fs.readdirSync(dir).map((f) => path.join(dir, f));
    if (spawnSync("gh", ["release", "view", tag, "-R", REPO], { stdio: "ignore" }).status !== 0) {
      const commit = JSON.parse(gh("api", `repos/${REPO}/commits/${releaseTag(version)}`)) as { sha: string };
      const notes = `apt・dnf・pacman のリポジトリが使う、${releaseTag(version)} の署名済みのファイルです。入れ方は README にあります。`;
      gh("release", "create", tag, "-R", REPO, "--target", commit.sha, "--latest=false", "--title", `Packages ${version}`, "--notes", notes);
    }
    gh("release", "upload", tag, "-R", REPO, "--clobber", ...files);
  }
  const before = published();
  const blob = git(text, "hash-object", "-w", "--stdin");
  const tree = git(`100644 blob ${blob}\t${REPOSITORY_FILE}\n`, "mktree");
  const versions = Object.entries((JSON.parse(text) as Repository).versions).map((v) => v.join(" ")).join(", ");
  const commit = git(undefined, "-c", "user.name=github-actions[bot]", "-c", "user.email=41898282+github-actions[bot]@users.noreply.github.com", "commit-tree", tree, ...(before ? ["-p", before.commit] : []), "-m", `${versions} を配る`);
  // Not forced: when another run was first, this one fails, and the next looks again.
  git(undefined, "push", "--quiet", "origin", `${commit}:refs/heads/${BRANCH}`);
  console.log(`::notice::${versions} is published`);
}

if (import.meta.main) {
  const [what, ...args] = process.argv.slice(2);
  if (what === "plan") plan();
  else if (what === "sign" && args.length === 2) {
    const { GASHO_PACKAGES_KEY: key = "", GASHO_PACKAGES_PASSPHRASE: passphrase = "", VERSION: version = "" } = process.env;
    // No program that is started has them in its environment.
    delete process.env.GASHO_PACKAGES_KEY;
    delete process.env.GASHO_PACKAGES_PASSPHRASE;
    if (!key || !passphrase) throw new Error("GASHO_PACKAGES_KEY and GASHO_PACKAGES_PASSPHRASE are not both set");
    signAll(args[0], args[1], { [GASHO_CANARY.package]: version }, key, passphrase);
  } else if (what === "publish" && args.length === 1) publish(args[0]);
  else if (what === "cask" && args.length === 1) {
    const text = published()?.repository.casks[GASHO_CANARY.package];
    if (!text) console.log("::notice::nothing is published yet");
    else {
      fs.mkdirSync(path.dirname(args[0]), { recursive: true });
      fs.writeFileSync(args[0], text);
    }
  } else throw new Error("node scripts/repository.ts plan | sign <in> <out> | publish <out> | cask <file>");
}
