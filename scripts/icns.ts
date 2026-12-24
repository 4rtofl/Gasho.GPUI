// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// The icon of a macOS app (.icns): PNGs of its sizes in one file, as Apple's iconutil puts them together on a Mac.
// Written here so that it can be made, and read by check-release.ts, on any machine.
//
//   node scripts/icns.ts <out.icns> <png>...     one PNG for each size (REUSE.toml says how gasho.icns' are drawn)
import fs from "node:fs";

/** The types of an image that hold a PNG, and its side in pixels: 16 to 256 points at 2x (ic11 to ic14), and 128 to
 * 512 at 1x. macOS draws 16 and 32 points at 1x from the larger ones. */
const TYPES: [type: string, size: number][] = [
  ["ic11", 32],
  ["ic12", 64],
  ["ic07", 128],
  ["ic13", 256],
  ["ic08", 256],
  ["ic14", 512],
  ["ic09", 512],
];

export interface IcnsImage {
  type: string;
  size: number;
  png: Buffer;
}

/** The side of a square PNG, from its header. */
function pngSize(png: Buffer): number {
  if (png.length < 24 || png.readUInt32BE(0) !== 0x89504e47 || png.readUInt32BE(4) !== 0x0d0a1a0a) throw new Error("not a PNG");
  const [width, height] = [png.readUInt32BE(16), png.readUInt32BE(20)];
  if (width !== height) throw new Error(`a PNG of ${width}x${height}, not a square`);
  return width;
}

/** An .icns of the PNGs, each under every type of its size. */
export function writeIcns(pngs: Buffer[]): Buffer {
  const bySize = new Map(pngs.map((png) => [pngSize(png), png]));
  for (const size of bySize.keys()) if (!TYPES.some(([, s]) => s === size)) throw new Error(`no type of an .icns has a PNG of ${size} px`);
  const images = TYPES.flatMap(([type, size]) => {
    const png = bySize.get(size);
    if (!png) return [];
    const head = Buffer.alloc(8);
    head.write(type, 0, "latin1");
    head.writeUInt32BE(8 + png.length, 4);
    return [head, png];
  });
  const head = Buffer.alloc(8);
  head.write("icns", 0, "latin1");
  head.writeUInt32BE(8 + images.reduce((n, b) => n + b.length, 0), 4);
  return Buffer.concat([head, ...images]);
}

/** The images of an .icns, each a PNG of the size its type says. Anything else throws. */
export function readIcns(buf: Buffer): IcnsImage[] {
  if (buf.length < 8 || buf.toString("latin1", 0, 4) !== "icns") throw new Error("not an icns");
  if (buf.readUInt32BE(4) !== buf.length) throw new Error(`${buf.length} bytes, the icns says ${buf.readUInt32BE(4)}`);
  const images: IcnsImage[] = [];
  for (let at = 8; at < buf.length; ) {
    const type = buf.toString("latin1", at, at + 4);
    const length = at + 8 <= buf.length ? buf.readUInt32BE(at + 4) : 0;
    if (length < 8 || at + length > buf.length) throw new Error(`the image ${type} runs past the end of the icns`);
    const png = buf.subarray(at + 8, at + length);
    const size = TYPES.find(([t]) => t === type)?.[1];
    if (size === undefined) throw new Error(`an image of the type ${type}`);
    if (pngSize(png) !== size) throw new Error(`the image ${type} is of ${pngSize(png)} px, not ${size}`);
    images.push({ type, size, png });
    at += length;
  }
  if (images.length === 0) throw new Error("no image in the icns");
  return images;
}

if (import.meta.main) {
  const [out, ...pngs] = process.argv.slice(2);
  if (!out || pngs.length === 0) {
    console.error("usage: node scripts/icns.ts <out.icns> <png>...");
    process.exit(2);
  }
  fs.writeFileSync(out, writeIcns(pngs.map((f) => fs.readFileSync(f))));
}
