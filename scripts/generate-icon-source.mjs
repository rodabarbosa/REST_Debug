#!/usr/bin/env node
// req-0001 · RF-009 — Generates the square source image consumed by `tauri icon`.
//
// The source is a solid brand-neutral square written as a PNG with the Node
// standard library only (zlib plus the PNG chunk layout), so the repository
// needs no image dependency to regenerate the application icon.
//
// Usage: node scripts/generate-icon-source.mjs <output.png>

import { deflateSync } from "node:zlib";
import { writeFileSync } from "node:fs";

const SIZE = 1024;
const CHANNELS = 4; // RGBA

/** Colour of the square: the brand accent of the application. */
const RED = 0x2f;
const GREEN = 0x6d;
const BLUE = 0xf6;
const ALPHA = 0xff;

/** Builds the raw scan lines of the image: one filter byte plus the pixels. */
function buildRawScanlines() {
  const stride = SIZE * CHANNELS;
  const raw = Buffer.alloc((stride + 1) * SIZE);

  for (let y = 0; y < SIZE; y += 1) {
    const rowStart = y * (stride + 1);
    raw[rowStart] = 0; // filter type "None"

    for (let x = 0; x < SIZE; x += 1) {
      const pixel = rowStart + 1 + x * CHANNELS;
      raw[pixel] = RED;
      raw[pixel + 1] = GREEN;
      raw[pixel + 2] = BLUE;
      raw[pixel + 3] = ALPHA;
    }
  }

  return raw;
}

/** CRC-32 of a buffer, as required by the PNG chunk layout. */
function crc32(buffer) {
  let crc = 0xffffffff;

  for (const byte of buffer) {
    crc ^= byte;
    for (let bit = 0; bit < 8; bit += 1) {
      crc = crc & 1 ? (crc >>> 1) ^ 0xedb88320 : crc >>> 1;
    }
  }

  return (crc ^ 0xffffffff) >>> 0;
}

/** Builds one PNG chunk: length, type, payload and CRC. */
function chunk(type, payload) {
  const length = Buffer.alloc(4);
  length.writeUInt32BE(payload.length, 0);

  const typeAndPayload = Buffer.concat([Buffer.from(type, "ascii"), payload]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(typeAndPayload), 0);

  return Buffer.concat([length, typeAndPayload, crc]);
}

/** Builds the whole PNG file. */
function buildPng() {
  const signature = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);

  const header = Buffer.alloc(13);
  header.writeUInt32BE(SIZE, 0);
  header.writeUInt32BE(SIZE, 4);
  header[8] = 8; // bit depth
  header[9] = 6; // colour type: RGBA
  header[10] = 0; // deflate
  header[11] = 0; // adaptive filtering
  header[12] = 0; // no interlace

  return Buffer.concat([
    signature,
    chunk("IHDR", header),
    chunk("IDAT", deflateSync(buildRawScanlines(), { level: 9 })),
    chunk("IEND", Buffer.alloc(0)),
  ]);
}

const target = process.argv[2];

if (!target) {
  console.error("usage: node scripts/generate-icon-source.mjs <output.png>");
  process.exit(1);
}

writeFileSync(target, buildPng());
console.log(`icon source written: ${target} (${SIZE}x${SIZE})`);
