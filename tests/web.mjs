// Run after ./build-web.sh with Node 22+ to exercise the standalone Wasm path.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import init, { open_image } from "../dist/auto-mosaic/core.js";

const wasm = new URL("../dist/auto-mosaic/core_bg.wasm", import.meta.url);
await init({ module_or_path: await readFile(wasm) });

// A 24-bit RGB ramp in memory, with no photo fixture.
const size = 64;
const bmp = Buffer.alloc(54 + size * size * 3);
bmp.write("BM");
bmp.writeUInt32LE(bmp.length, 2);
bmp.writeUInt32LE(54, 10);
bmp.writeUInt32LE(40, 14);
bmp.writeUInt32LE(size, 18);
bmp.writeUInt32LE(size, 22);
bmp.writeUInt16LE(1, 26);
bmp.writeUInt16LE(24, 28);
for (let i = 0; i < size * size; i++) {
  bmp[54 + i * 3 + 1] = Math.floor(i / size) * 4;
  bmp[54 + i * 3 + 2] = (i % size) * 4;
}

await assert.rejects(open_image(new Uint8Array([1, 2, 3])));
const editor = await open_image(bmp);
try {
  const original = editor.preview(size, size);
  assert.equal(editor.detection_failed(), false);
  assert.equal(editor.can_export(), false);
  assert.throws(() => editor.export(false));
  assert(editor.add(32, 32, 0, 0));
  assert.equal(editor.can_export(), false);
  await editor.render();
  assert.equal(editor.can_export(), true);
  assert.equal(editor.engine(), "CPU");
  const masked = editor.preview(size, size);
  assert.notDeepEqual(masked.slice(0, 4), original.slice(0, 4));
  assert.deepEqual(masked.slice(0, 4), masked.slice(4, 8));
  assert.deepEqual(masked.slice(128, 256), original.slice(128, 256));
  assert(editor.set_block(28));
  assert.throws(() => editor.export(false));
  await editor.render();
  assert(editor.undo());
  await editor.render();
  assert.deepEqual(editor.preview(size, size), masked);
  const png = await open_image(editor.export(false));
  assert.deepEqual(png.preview(size, size), masked);
  png.free();
  assert.deepEqual([...editor.export(true).slice(0, 2)], [0xff, 0xd8]);
  assert(editor.toggle(0));
  await editor.render();
  assert.equal(editor.can_export(), false);
  console.log("Wasm editing and export passed.");
} finally {
  editor.free();
}
