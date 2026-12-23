// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// The glibc a Linux program needs, read of its ELF headers as the loader (ld.so) reads them: a program asks each library
// for the versions of the symbols it was linked with, and one linked on a newer Linux asks for versions an older glibc
// does not have, and does not start there. check-release.ts refuses such a gasho-gpui (4rtofl/Gasho.GPUI#775).

/** The newest glibc gasho-gpui may need: Ubuntu 22.04's, which it is built on (.github/workflows/release-build.yml). */
export const GLIBC_MAX = "2.35";

/** SHT_GNU_verneed: the section of the versions asked of each library. */
const VERSION_NEEDS = 0x6ffffffe;

/** The versions `elf` asks glibc for (GLIBC_2.35), in its order. Throws when it is not an ELF program for x86-64. */
export function glibcVersions(elf: Buffer): string[] {
  if (elf.length < 64 || elf.toString("latin1", 0, 4) !== "\x7fELF") throw new Error("no ELF header");
  if (elf[4] !== 2 || elf[5] !== 1 || elf.readUInt16LE(18) !== 62) throw new Error("not one for x86-64");
  const sections = Number(elf.readBigUInt64LE(40));
  const size = elf.readUInt16LE(58);
  const count = elf.readUInt16LE(60);
  const section = (i: number) => {
    const at = sections + i * size;
    return { type: elf.readUInt32LE(at + 4), offset: Number(elf.readBigUInt64LE(at + 24)), link: elf.readUInt32LE(at + 40), info: elf.readUInt32LE(at + 44) };
  };
  const names = new Set<string>();
  for (let i = 0; i < count; i++) {
    const needs = section(i);
    if (needs.type !== VERSION_NEEDS) continue;
    const strings = section(needs.link).offset;
    // A Verneed for each library, and from each a list of Vernaux, one for each version.
    let need = needs.offset;
    for (let n = 0; n < needs.info; n++) {
      let aux = need + elf.readUInt32LE(need + 8);
      for (let v = elf.readUInt16LE(need + 2); v > 0; v--) {
        const start = strings + elf.readUInt32LE(aux + 8);
        names.add(elf.toString("latin1", start, elf.indexOf(0, start)));
        aux += elf.readUInt32LE(aux + 12);
      }
      need += elf.readUInt32LE(need + 12);
    }
  }
  return [...names].filter((name) => name.startsWith("GLIBC_"));
}

/** Whether GLIBC_MAX has the version `name`. One that is no number (GLIBC_ABI_DT_RELR, of 2.36) is taken as newer. */
function has(name: string): boolean {
  const asked = /^GLIBC_(\d+(?:\.\d+)*)$/.exec(name)?.[1].split(".").map(Number);
  if (!asked) return false;
  const max = GLIBC_MAX.split(".").map(Number);
  for (let i = 0; i < Math.max(asked.length, max.length); i++) {
    const difference = (asked[i] ?? 0) - (max[i] ?? 0);
    if (difference !== 0) return difference < 0;
  }
  return true;
}

/** What keeps `elf` from starting on the glibc of GLIBC_MAX: nothing when it is empty. */
export function glibcProblems(elf: Buffer): string[] {
  let versions: string[];
  try {
    versions = glibcVersions(elf);
  } catch (e) {
    return [`it cannot be read as a Linux program: ${(e as Error).message}`];
  }
  if (versions.length === 0) return ["it asks no version of glibc, which gasho-gpui is linked with"];
  const newer = versions.filter((v) => !has(v));
  return newer.length > 0 ? [`it asks glibc for ${newer.join(", ")}, newer than ${GLIBC_MAX}: it does not start on Ubuntu 22.04`] : [];
}
