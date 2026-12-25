// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// A stand-in for Linux's gasho-gpui in the tests (pack.test.ts, elf.test.ts): the least of an ELF program that elf.ts
// reads, its header and the sections that say the versions it asks of each library, laid out as ld does.

/** An ELF program (64-bit, little-endian) that asks each library of `needs` for the versions beside it. */
export function fakeElf(needs: Record<string, string[]> = { "libc.so.6": ["GLIBC_2.2.5", "GLIBC_2.35"], "libgcc_s.so.1": ["GCC_3.0"] }): Buffer {
  let strings = "\0";
  const string = (s: string): number => {
    const at = strings.length;
    strings += `${s}\0`;
    return at;
  };
  // Of each library a Verneed, then a Vernaux of each version, all of 16 bytes.
  const libraries = Object.entries(needs);
  const versions = Buffer.concat(
    libraries.flatMap(([library, names], i) => {
      const need = Buffer.alloc(16);
      need.writeUInt16LE(1, 0);
      need.writeUInt16LE(names.length, 2);
      need.writeUInt32LE(string(library), 4);
      need.writeUInt32LE(16, 8);
      need.writeUInt32LE(i === libraries.length - 1 ? 0 : 16 * (names.length + 1), 12);
      const auxes = names.map((name, j) => {
        const aux = Buffer.alloc(16);
        aux.writeUInt32LE(string(name), 8);
        aux.writeUInt32LE(j === names.length - 1 ? 0 : 16, 12);
        return aux;
      });
      return [need, ...auxes];
    }),
  );
  const table = Buffer.from(strings, "latin1");

  const header = Buffer.alloc(64);
  header.write("\x7fELF", 0, "latin1");
  header[4] = 2; // 64-bit
  header[5] = 1; // little-endian
  header[6] = 1;
  header.writeUInt16LE(3, 16); // a position-independent program
  header.writeUInt16LE(62, 18); // x86-64
  header.writeBigUInt64LE(BigInt(64 + versions.length + table.length), 40);
  header.writeUInt16LE(64, 58);
  header.writeUInt16LE(3, 60);

  const section = (type: number, offset: number, size: number, link: number, info: number) => {
    const s = Buffer.alloc(64);
    s.writeUInt32LE(type, 4);
    s.writeBigUInt64LE(BigInt(offset), 24);
    s.writeBigUInt64LE(BigInt(size), 32);
    s.writeUInt32LE(link, 40);
    s.writeUInt32LE(info, 44);
    return s;
  };
  return Buffer.concat([
    header,
    versions,
    table,
    Buffer.alloc(64),
    section(0x6ffffffe, 64, versions.length, 2, libraries.length), // .gnu.version_r
    section(3, 64 + versions.length, table.length, 0, 0), // .dynstr
  ]);
}
