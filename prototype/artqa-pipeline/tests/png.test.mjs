import { test } from 'node:test';
import assert from 'node:assert/strict';
import { encodePng, decodePng, crc32, zlibStored } from '../tools/lib/png.mjs';
import { Rng } from '../tools/lib/prng.mjs';

function makeImage(w, h, seed = 7) {
  const rng = new Rng(seed);
  const data = Buffer.alloc(w * h * 4);
  for (let i = 0; i < w * h; i++) {
    const a = rng.nextU32() % 3 === 0 ? 0 : 255;
    data[i * 4] = rng.int(256);
    data[i * 4 + 1] = rng.int(256);
    data[i * 4 + 2] = rng.int(256);
    data[i * 4 + 3] = a;
  }
  return data;
}

test('PNG encode/decode roundtrip (deflate mode)', () => {
  const w = 17;
  const h = 13;
  const data = makeImage(w, h, 11);
  const png = encodePng(w, h, data);
  const dec = decodePng(png);
  assert.equal(dec.width, w);
  assert.equal(dec.height, h);
  assert.deepEqual(dec.data, data);
  assert.deepEqual(dec.chunks, ['IHDR', 'IDAT', 'IEND']);
  assert.equal(dec.ihdr.bitDepth, 8);
  assert.equal(dec.ihdr.colorType, 6);
});

test('PNG stored-block mode (pure JS zlib) roundtrips and decodes identically', () => {
  const w = 32;
  const h = 32;
  const data = Buffer.alloc(w * h * 4);
  for (let i = 0; i < w * h; i++) {
    data[i * 4] = 0x5a;
    data[i * 4 + 1] = (i % 7) * 20;
    data[i * 4 + 2] = 0xc3;
    data[i * 4 + 3] = i % 5 === 0 ? 0 : 255;
  }
  const stored = encodePng(w, h, data, { mode: 'stored' });
  const defl = encodePng(w, h, data, { mode: 'deflate' });
  const d1 = decodePng(stored);
  const d2 = decodePng(defl);
  assert.deepEqual(d1.data, data);
  assert.deepEqual(d2.data, data);
  assert.deepEqual(d1.data, d2.data);
  assert.ok(stored.length > defl.length, 'stored stream should be larger than deflated stream');
});

test('PNG encoding is deterministic (same pixels -> identical bytes)', () => {
  const data = makeImage(16, 16, 5);
  const a = encodePng(16, 16, data);
  const b = encodePng(16, 16, data);
  assert.ok(a.equals(b));
});

test('PNG decoder rejects corrupted CRC', () => {
  const data = makeImage(8, 8, 9);
  const png = encodePng(8, 8, data);
  const corrupted = Buffer.from(png);
  // flip a byte inside the IDAT payload
  corrupted[40] ^= 0xff;
  assert.throws(() => decodePng(corrupted), /CRC mismatch/);
});

test('PNG decoder rejects bad signature', () => {
  const png = encodePng(4, 4, Buffer.alloc(4 * 4 * 4));
  const bad = Buffer.from(png);
  bad[1] = 0x00;
  assert.throws(() => decodePng(bad), /bad signature/);
});

test('crc32 matches known vector and zlib stored stream inflates to the original bytes', async () => {
  const zlib = (await import('node:zlib')).default;
  assert.equal(crc32(Buffer.from('123456789', 'ascii')), 0xcbf43926);
  const raw = Buffer.from('hello world hello world hello world');
  const z = zlibStored(raw);
  assert.equal(z[0], 0x78);
  assert.equal(z[1], 0x01);
  assert.deepEqual(zlib.inflateSync(z), raw);
});
