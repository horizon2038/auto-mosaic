import init, { open_image } from "./core.js";

let editor, filename;
let ready;

function frame() {
  const width = editor.width(), height = editor.height();
  const scale = Math.min(1, 2048 / Math.max(width, height));
  const w = Math.max(1, Math.round(width * scale));
  const h = Math.max(1, Math.round(height * scale));
  const pixels = editor.preview(w, h);
  const masks = editor.regions();
  const regions = [];
  for (let i = 0; i < masks.length; i += 6) {
    const [x, y, w, h, face, enabled] = masks.subarray(i, i + 6);
    regions.push({ x, y, w, h, face, enabled });
  }
  postMessage({
    type: "frame", width, height, w, h, pixels, regions, filename,
    padding: editor.padding(), block: editor.block(), engine: editor.engine(),
    failed: editor.detection_failed(), undo: editor.can_undo(),
    redo: editor.can_redo(), canExport: editor.can_export()
  }, [pixels.buffer]);
}

// The UI admits one operation at a time. The worker owns the full-size image;
// only the scaled preview and explicit downloads leave it.
self.onmessage = async ({data}) => {
  try {
    if (!ready) {
      await init();
      ready = true;
    }
    if (data.type === "open") {
      const bytes = new Uint8Array(await data.file.arrayBuffer());
      const next = await open_image(bytes);
      editor?.free();
      editor = next;
      filename = data.file.name;
    } else if (data.type === "save") {
      const jpeg = data.format === "jpg";
      const bytes = editor.export(jpeg);
      const name = filename.replace(/\.[^.]*$/, "") + (jpeg ? "_mosaic.jpg" : "_mosaic.png");
      const blob = new Blob([bytes], { type: jpeg ? "image/jpeg" : "image/png" });
      postMessage({type: "download", blob, name});
      return;
    } else {
      let changed;
      switch (data.type) {
        case "add": changed = editor.add(...data.corners); break;
        case "toggle": changed = editor.toggle(data.index); break;
        case "block": changed = editor.set_block(data.value); break;
        case "padding": changed = editor.set_padding(data.value); break;
        case "undo": changed = editor.undo(); break;
        case "redo": changed = editor.redo(); break;
        default: throw new Error("Invalid command");
      }
      if (changed) await editor.render();
    }
    frame();
  } catch (error) {
    if (!ready) {
      postMessage({type: "error", fatal: true, message: "Wasmを読み込めませんでした"});
      return;
    }
    const fatal = !editor || error instanceof WebAssembly.RuntimeError || data.type !== "open";
    const message = data.type === "open"
      ? "画像を開けませんでした"
      : "画像を処理できませんでした";
    postMessage({type: "error", message, fatal});
  }
};
