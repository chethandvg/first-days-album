// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
//
// A QR code for an address: ISO/IEC 18004, bytes, error correction level M (15 % of the code may be lost), versions 1 to 6,
// which holds up to 106 bytes. Its codes were read back with libquirc, up to a text of 100 bytes.

/** For versions 1 to 6 at level M: the number of blocks, and the data bytes and the correction bytes of each. */
const BLOCKS = [[1, 16, 10], [1, 28, 16], [1, 44, 26], [2, 32, 18], [2, 43, 24], [4, 27, 16]];
/** The longest text in bytes. */
export const LONGEST = 106;
/** Where the small square stands, beside the three large ones; version 1 has none. */
const SQUARE = [undefined, 18, 22, 26, 30, 34];

// The field with 256 elements in which the correction bytes are worked out.
const POWER = new Uint8Array(512);
const LOG = new Uint8Array(256);
for (let i = 0, x = 1; i < 255; i += 1) {
  POWER[i] = POWER[i + 255] = x;
  LOG[x] = i;
  x = (x << 1) ^ (x & 128 ? 0x11d : 0);
}
const times = (a, b) => (a && b ? POWER[LOG[a] + LOG[b]] : 0);

/** The correction bytes of a block: the remainder by (x - 1)(x - 2)(x - 4) ... */
export function correction(data, count) {
  let divisor = [1];
  for (let i = 0; i < count; i += 1) divisor = [...divisor, 0].map((c, k) => c ^ times(divisor[k - 1] ?? 0, POWER[i]));
  const rest = [...data, ...new Array(count).fill(0)];
  for (let i = 0; i < data.length; i += 1) {
    const lead = rest[i];
    if (lead) divisor.forEach((c, k) => (rest[i + k] ^= times(c, lead)));
  }
  return rest.slice(data.length);
}

/** The bytes in the order in which they are drawn, for a text and a version. */
function codewords(bytes, version) {
  const [many, long, count] = BLOCKS[version - 1];
  const bits = [];
  const push = (value, length) => {
    for (let i = length - 1; i >= 0; i -= 1) bits.push((value >> i) & 1);
  };
  push(0b0100, 4); // bytes
  push(bytes.length, 8);
  for (const byte of bytes) push(byte, 8);
  push(0, Math.min(4, 8 * many * long - bits.length));
  while (bits.length % 8) bits.push(0);
  const data = [];
  for (let i = 0; i < bits.length; i += 8) data.push(Number.parseInt(bits.slice(i, i + 8).join(""), 2));
  for (let pad = 0xec; data.length < many * long; pad ^= 0xec ^ 0x11) data.push(pad);
  const blocks = Array.from({ length: many }, (_, k) => data.slice(k * long, (k + 1) * long));
  const checks = blocks.map((block) => correction(block, count));
  // One byte of each block in turn.
  const across = (lists, length) => Array.from({ length }, (_, i) => lists.map((list) => list[i])).flat();
  return [...across(blocks, long), ...across(checks, count)];
}

const MASKS = [
  (r, c) => (r + c) % 2, (r) => r % 2, (_, c) => c % 3, (r, c) => (r + c) % 3, (r, c) => ((r >> 1) + Math.floor(c / 3)) % 2,
  (r, c) => ((r * c) % 2) + ((r * c) % 3), (r, c) => (((r * c) % 2) + ((r * c) % 3)) % 2, (r, c) => (((r + c) % 2) + ((r * c) % 3)) % 2,
];

/** The remainder of `value`, moved up, by a generator of the format's own small codes. */
function small(value, generator, length) {
  let rest = value << length;
  for (let bit = 31 - Math.clz32(rest); bit >= length; bit = 31 - Math.clz32(rest)) rest ^= generator << (bit - length);
  return (value << length) | rest;
}

/** How hard a drawn code is to read, by the standard's four rules. */
function penalty(grid) {
  const size = grid.length;
  let sum = 0;
  const line = (at) => {
    for (let i = 0; i < size; i += 1) {
      let run = 1;
      let past = "";
      for (let k = 0; k < size; k += 1) {
        const dark = at(i, k);
        past = (past + (dark ? 1 : 0)).slice(-11);
        if (past === "10111010000" || past === "00001011101") sum += 40;
        if (k && dark === at(i, k - 1)) run += 1;
        else run = 1;
        if (run === 5) sum += 3;
        else if (run > 5) sum += 1;
      }
    }
  };
  line((i, k) => grid[i][k]);
  line((i, k) => grid[k][i]);
  let dark = 0;
  for (let r = 0; r < size; r += 1) {
    for (let c = 0; c < size; c += 1) {
      dark += grid[r][c] ? 1 : 0;
      if (r && c && grid[r][c] === grid[r - 1][c] && grid[r][c] === grid[r][c - 1] && grid[r][c] === grid[r - 1][c - 1]) sum += 3;
    }
  }
  return sum + 10 * Math.floor(Math.abs((20 * dark) / (size * size) - 10));
}

/**
 * The code for a text as rows of true (dark) and false, without the quiet border of four squares that it needs around it.
 * @param {string} text
 * @returns {boolean[][]}
 */
export function qr(text) {
  const bytes = [...new TextEncoder().encode(text)];
  const version = 1 + BLOCKS.findIndex(([many, long]) => many * long >= bytes.length + 2);
  if (!version) throw new RangeError(`a QR code here holds ${LONGEST} bytes, the text has ${bytes.length}`);
  const size = 17 + 4 * version;
  /** @type {(boolean | undefined)[][]} */
  const fixed = Array.from({ length: size }, () => new Array(size));
  const set = (r, c, dark) => {
    if (r >= 0 && c >= 0 && r < size && c < size) fixed[r][c] = dark;
  };
  for (const [top, left] of [[0, 0], [0, size - 7], [size - 7, 0]]) {
    for (let r = -1; r < 8; r += 1) {
      for (let c = -1; c < 8; c += 1) {
        const ring = Math.max(Math.abs(r - 3), Math.abs(c - 3));
        set(top + r, left + c, ring !== 2 && ring < 4);
      }
    }
  }
  for (let i = 8; i < size - 8; i += 1) fixed[6][i] = fixed[i][6] = i % 2 === 0;
  const at = SQUARE[version - 1];
  if (at) for (let y = -2; y < 3; y += 1) for (let x = -2; x < 3; x += 1) set(at + y, at + x, Math.max(Math.abs(y), Math.abs(x)) !== 1);
  /** The fifteen bits that name the level (M is 0) and the mask, in both of their places. */
  const format = (grid, mask) => {
    const bits = small(mask, 0x537, 10) ^ 0x5412;
    for (let i = 0; i < 15; i += 1) {
      const dark = ((bits >> i) & 1) === 1;
      grid[i < 6 ? i : i < 8 ? i + 1 : size - 15 + i][8] = dark;
      grid[8][i < 8 ? size - 1 - i : i < 9 ? 7 : 14 - i] = dark;
    }
    grid[size - 8][8] = true;
    return grid;
  };
  format(fixed, 0); // keeps the places free of data
  const words = codewords(bytes, version);
  const drawn = (mask) => {
    const grid = fixed.map((row) => [...row]);
    let bit = 0;
    for (let right = size - 1; right > 0; right -= 2) {
      if (right === 6) right = 5;
      for (let i = 0; i < size; i += 1) {
        const r = Math.floor((size - 1 - right + (right < 6 ? 1 : 0)) / 2) % 2 ? i : size - 1 - i;
        for (const c of [right, right - 1]) {
          if (fixed[r][c] !== undefined) continue;
          const dark = ((words[bit >> 3] ?? 0) >> (7 - (bit & 7))) & 1;
          bit += 1;
          grid[r][c] = (dark ^ (MASKS[mask](r, c) === 0 ? 1 : 0)) === 1;
        }
      }
    }
    return format(grid, mask);
  };
  return MASKS.map((_, mask) => drawn(mask)).reduce((best, grid) => (penalty(grid) < penalty(best) ? grid : best));
}

/** The code as the path of an SVG picture whose unit is one square, with the quiet border around it. */
export function qrPath(text) {
  const grid = qr(text);
  const path = grid.flatMap((row, r) => row.flatMap((dark, c) => (dark ? [`M${c + 4} ${r + 4}h1v1h-1z`] : []))).join("");
  return { path, size: grid.length + 8 };
}
