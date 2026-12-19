// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// A stand-in for gasho-gpui.exe in the tests (pack.test.ts, check-release.test.ts): the least of a Windows program
// (PE32+) that check-release.ts reads, its headers and a section of resources, laid out as link.exe and rc.exe do.

export interface FakeExe {
  /** 2 for the GUI (as build.rs's program), 3 for a console. */
  subsystem?: number;
  /** The version of its VERSIONINFO, or none for a program without one. */
  version?: string | null;
  strings?: Record<string, string>;
  /** Whether it has an icon of ID 1. */
  icon?: boolean;
}

const align = (n: number, to = 4) => Math.ceil(n / to) * to;
const pad = (b: Buffer, to = 4) => Buffer.concat([b, Buffer.alloc(align(b.length, to) - b.length)]);
const utf16 = (s: string) => Buffer.from(`${s}\0`, "utf16le");

/** A node of VERSIONINFO: its header and key, its value, and its children, each on 4 bytes. */
function versionNode(key: string, value: Buffer | string | undefined, children: Buffer[] = []): Buffer {
  const text = typeof value === "string";
  const data = value === undefined ? Buffer.alloc(0) : text ? utf16(value) : value;
  const head = Buffer.alloc(6);
  const body = Buffer.concat([pad(Buffer.concat([head, utf16(key)])), pad(data), ...children.map((c) => pad(c))]);
  head.writeUInt16LE(body.length, 0);
  head.writeUInt16LE(text ? data.length / 2 : data.length, 2);
  head.writeUInt16LE(text || value === undefined ? 1 : 0, 4);
  head.copy(body);
  return body;
}

function versionInfo(version: string, strings: Record<string, string>): Buffer {
  const [major, minor, patch] = version.split(/[-+]/)[0].split(".").map(Number);
  const fixed = Buffer.alloc(52);
  fixed.writeUInt32LE(0xfeef04bd, 0);
  fixed.writeUInt32LE(0x00010000, 4);
  for (const at of [8, 16]) {
    fixed.writeUInt32LE(((major << 16) | minor) >>> 0, at);
    fixed.writeUInt32LE((patch << 16) >>> 0, at + 4);
  }
  const table = versionNode("040904B0", undefined, Object.entries(strings).map(([k, v]) => versionNode(k, v)));
  return versionNode("VS_VERSION_INFO", fixed, [versionNode("StringFileInfo", undefined, [table])]);
}

/** The resource section at the address `va`: a directory of types, then of IDs, then of languages, for each. */
function resources(list: { type: number; id: number; data: Buffer }[], va: number): Buffer {
  const directory = (entries: [number, number][]) => {
    const b = Buffer.alloc(16 + 8 * entries.length);
    b.writeUInt16LE(entries.length, 14);
    entries.forEach(([id, at], i) => {
      b.writeUInt32LE(id, 16 + 8 * i);
      b.writeUInt32LE(at >>> 0, 20 + 8 * i);
    });
    return b;
  };
  const SUBDIRECTORY = 0x80000000;
  const types: [number, number][] = [];
  const parts: Buffer[] = [];
  let at = 16 + 8 * list.length;
  for (const r of list) {
    types.push([r.type, SUBDIRECTORY | at]);
    const entry = Buffer.alloc(16);
    entry.writeUInt32LE(va + at + 64, 0);
    entry.writeUInt32LE(r.data.length, 4);
    parts.push(directory([[r.id, SUBDIRECTORY | (at + 24)]]), directory([[0x409, at + 48]]), entry, pad(r.data));
    at += 64 + align(r.data.length);
  }
  return Buffer.concat([directory(types), ...parts]);
}

export function fakeExe({ subsystem = 2, version = "1.8.0", strings, icon = true }: FakeExe = {}): Buffer {
  const list: { type: number; id: number; data: Buffer }[] = [];
  // RT_GROUP_ICON: one icon of 16 px (GRPICONDIR and a GRPICONDIRENTRY).
  if (icon) list.push({ type: 14, id: 1, data: Buffer.from("000001000100101000000100200068040000" + "0100", "hex") });
  if (version !== null) {
    const s = strings ?? { ProductName: "Gasho", FileDescription: "Gasho", FileVersion: version, ProductVersion: version };
    list.push({ type: 16, id: 1, data: versionInfo(version, s) });
  }
  const va = 0x1000;
  const raw = 0x200;
  const section = list.length > 0 ? resources(list, va) : Buffer.alloc(0);

  const headers = Buffer.alloc(raw);
  headers.writeUInt16LE(0x5a4d, 0); // MZ
  headers.writeUInt32LE(0x40, 0x3c);
  headers.writeUInt32LE(0x00004550, 0x40); // PE\0\0
  const coff = 0x44;
  headers.writeUInt16LE(0x8664, coff); // x64
  headers.writeUInt16LE(1, coff + 2);
  headers.writeUInt16LE(240, coff + 16);
  const optional = coff + 20;
  headers.writeUInt16LE(0x20b, optional); // PE32+
  headers.writeUInt16LE(subsystem, optional + 68);
  headers.writeUInt32LE(16, optional + 108);
  if (section.length > 0) {
    headers.writeUInt32LE(va, optional + 112 + 2 * 8);
    headers.writeUInt32LE(section.length, optional + 112 + 2 * 8 + 4);
  }
  const header = optional + 240;
  headers.write(".rsrc", header, "latin1");
  headers.writeUInt32LE(section.length, header + 8);
  headers.writeUInt32LE(va, header + 12);
  headers.writeUInt32LE(align(section.length, 0x200), header + 16);
  headers.writeUInt32LE(raw, header + 20);
  return Buffer.concat([headers, pad(section, 0x200)]);
}
