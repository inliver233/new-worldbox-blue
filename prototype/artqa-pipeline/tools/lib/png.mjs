// Minimal self-contained PNG encoder/decoder (RGBA8, non-interlaced).
// - PNG container, IHDR/IDAT/IEND chunks and CRC32 are written by hand.
// - Two zlib stream modes:
//     'deflate' : node:zlib deflateSync (built-in, zero npm deps) — real compression
//     'stored'  : pure-JS zlib stored-block writer (no zlib module used for encoding)
// - Decoder verifies CRC32 of every chunk and parses the zlib stream with node:zlib inflateSync.

import zlib from 'node:zlib';

const PNG_SIG = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);

const CRC_TABLE = (() => {
  const t = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    t[n] = c >>> 0;
  }
  return t;
})();

export function crc32(buf, start = 0, end = buf.length) {
  let c = 0xffffffff;
  for (let i = start; i < end; i++) c = CRC_TABLE[(c ^ buf[i]) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

function adler32(buf) {
  let a = 1;
  let b = 0;
  const MOD = 65521;
  for (let i = 0; i < buf.length; i++) {
    a = (a + buf[i]) % MOD;
    b = (b + a) % MOD;
  }
  return ((b << 16) | a) >>> 0;
}

/** Pure-JS zlib stream using stored (uncompressed) deflate blocks. */
export function zlibStored(raw) {
  const blocks = [];
  let off = 0;
  do {
    const len = Math.min(65535, raw.length - off);
    const final = off + len >= raw.length ? 1 : 0;
    const hdr = Buffer.alloc(5);
    hdr[0] = final; // BFINAL=1/0, BTYPE=00 (stored)
    hdr.writeUInt16LE(len, 1);
    hdr.writeUInt16LE(~len & 0xffff, 3);
    blocks.push(hdr, raw.subarray(off, off + len));
    off += len;
  } while (off < raw.length);
  const head = Buffer.from([0x78, 0x01]); // CMF/FLG: deflate, 32K window, check bits valid
  const tail = Buffer.alloc(4);
  tail.writeUInt32BE(adler32(raw), 0);
  return Buffer.concat([head, ...blocks, tail]);
}

function chunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length, 0);
  const typeBuf = Buffer.from(type, 'ascii');
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(Buffer.concat([typeBuf, data])), 0);
  return Buffer.concat([len, typeBuf, data, crc]);
}

/**
 * Encode RGBA8 pixels to PNG.
 * @param {number} width
 * @param {number} height
 * @param {Uint8Array|Buffer} rgba  length width*height*4
 * @param {{mode?: 'deflate'|'stored', level?: number}} [opts]
 * @returns {Buffer}
 */
export function encodePng(width, height, rgba, opts = {}) {
  if (!Number.isInteger(width) || !Number.isInteger(height) || width <= 0 || height <= 0) {
    throw new Error(`encodePng: invalid size ${width}x${height}`);
  }
  if (rgba.length !== width * height * 4) {
    throw new Error(`encodePng: rgba length ${rgba.length} != ${width * height * 4}`);
  }
  const stride = width * 4;
  const raw = Buffer.alloc((stride + 1) * height);
  for (let y = 0; y < height; y++) {
    raw[y * (stride + 1)] = 0; // filter type 0 (None)
    Buffer.from(rgba.buffer, rgba.byteOffset + y * stride, stride).copy(raw, y * (stride + 1) + 1);
  }
  const mode = opts.mode || 'deflate';
  let z;
  if (mode === 'stored') z = zlibStored(raw);
  else if (mode === 'deflate') z = zlib.deflateSync(raw, { level: opts.level ?? 9 });
  else throw new Error(`encodePng: unknown mode ${mode}`);

  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(width, 0);
  ihdr.writeUInt32BE(height, 4);
  ihdr[8] = 8; // bit depth
  ihdr[9] = 6; // color type RGBA
  ihdr[10] = 0; // compression
  ihdr[11] = 0; // filter
  ihdr[12] = 0; // interlace

  return Buffer.concat([PNG_SIG, chunk('IHDR', ihdr), chunk('IDAT', z), chunk('IEND', Buffer.alloc(0))]);
}

/**
 * Decode a PNG produced by encodePng (RGBA8, non-interlaced, filter 0 rows).
 * Verifies chunk CRC32. Returns { width, height, data: Buffer, chunks: string[], idatBytes }.
 */
export function decodePng(buf) {
  if (!Buffer.isBuffer(buf)) buf = Buffer.from(buf);
  if (buf.length < 8 || !buf.subarray(0, 8).equals(PNG_SIG)) throw new Error('decodePng: bad signature');
  let off = 8;
  let ihdr = null;
  const idats = [];
  const chunks = [];
  while (off + 8 <= buf.length) {
    const len = buf.readUInt32BE(off);
    const type = buf.toString('ascii', off + 4, off + 8);
    const dataStart = off + 8;
    const dataEnd = dataStart + len;
    if (dataEnd + 4 > buf.length) throw new Error(`decodePng: truncated chunk ${type}`);
    const expectCrc = buf.readUInt32BE(dataEnd);
    const actualCrc = crc32(buf, off + 4, dataEnd);
    if (expectCrc !== actualCrc) throw new Error(`decodePng: CRC mismatch in ${type} (${actualCrc.toString(16)} != ${expectCrc.toString(16)})`);
    const data = buf.subarray(dataStart, dataEnd);
    chunks.push(type);
    if (type === 'IHDR') {
      ihdr = {
        width: data.readUInt32BE(0),
        height: data.readUInt32BE(4),
        bitDepth: data[8],
        colorType: data[9],
        compression: data[10],
        filter: data[11],
        interlace: data[12],
      };
    } else if (type === 'IDAT') {
      idats.push(Buffer.from(data));
    } else if (type === 'IEND') {
      off = dataEnd + 4;
      break;
    }
    off = dataEnd + 4;
  }
  if (!ihdr) throw new Error('decodePng: missing IHDR');
  if (ihdr.bitDepth !== 8 || ihdr.colorType !== 6) throw new Error(`decodePng: unsupported format bitDepth=${ihdr.bitDepth} colorType=${ihdr.colorType}`);
  if (ihdr.compression !== 0 || ihdr.filter !== 0 || ihdr.interlace !== 0) throw new Error('decodePng: unsupported compression/filter/interlace');
  const z = Buffer.concat(idats);
  const raw = zlib.inflateSync(z);
  const { width, height } = ihdr;
  const stride = width * 4;
  if (raw.length !== (stride + 1) * height) throw new Error(`decodePng: inflated size ${raw.length} != ${(stride + 1) * height}`);
  const data = Buffer.alloc(stride * height);
  for (let y = 0; y < height; y++) {
    const f = raw[y * (stride + 1)];
    if (f !== 0) throw new Error(`decodePng: unsupported filter ${f} on row ${y}`);
    raw.copy(data, y * stride, y * (stride + 1) + 1, y * (stride + 1) + 1 + stride);
  }
  return { width, height, data, chunks, idatBytes: z.length, ihdr };
}
