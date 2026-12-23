const icons = {
  lock: "M5 10H19V21H5Z M8 10V7A4 4 0 0 1 16 7V10 M12 14V17",
  folder: "M3 18V6Q3 4 5 4H10L12.5 7H19Q21 7 21 9V10 M3 18L6 11H23L20 19Q19.7 20 18 20H5Q3 20 3 18Z",
  undo: "M8 5L3 10L8 15M3 10H14C23 10 23 20 15 20H12",
  redo: "M16 5L21 10L16 15M21 10H10C1 10 1 20 9 20H12",
  download: "M12 3V15M6 9L12 15L18 9M4 15V20H20V15",
  sliders: "M3 7H6 M10 7H21 M3 17H14 M18 17H21 M11 7A2.5 2.5 0 1 1 6 7A2.5 2.5 0 1 1 11 7 M19 17A2.5 2.5 0 1 1 14 17A2.5 2.5 0 1 1 19 17",
  close: "M5 5L19 19M5 19L19 5",
  check: "M4 12L10 18L20 6",
  trash: "M4 6H20M9 6V3H15V6M6 6L7 21H17L18 6M10 10V17M14 10V17",
};
const icon = name => `<svg class="icon" aria-hidden="true" viewBox="0 0 24 24"><path d="${icons[name]}"/></svg>`;

const template = document.createElement("template");
template.innerHTML = `
<link rel="stylesheet">
<section class="shell" lang="ja" aria-label="Auto Mosaic">
  <input id="file" type="file" hidden accept=".jpg,.jpeg,.png,.webp,.bmp,.tif,.tiff">
  <header>
    <div class="brand"><span class="logo" aria-hidden="true">${"<i></i>".repeat(9)}</span>Auto Mosaic</div>
    <span class="local">${icon("lock")} 端末内で処理</span>
    <button id="close" hidden title="画像を閉じる" aria-label="画像を閉じる">${icon("close")}</button>
  </header>
  <div class="drop" id="drop">
    <svg class="picture" aria-hidden="true" viewBox="0 0 160 120" fill="none">
      <rect x="26" y="22" width="93" height="76" rx="10" transform="rotate(-11 72 60)" fill="#34304e" stroke="#696096" stroke-width="2"/>
      <rect x="39" y="30" width="95" height="76" rx="10" fill="#26233c" stroke="#c2b3ff" stroke-width="3"/>
      <circle cx="67" cy="52" r="8" fill="#d7caff"/>
      <path d="M49 90L71 68L86 83L105 60L124 79V96H49Z" fill="#8272ca"/>
      <path d="M49 90L71 68L99 96H49Z" fill="#baa9ff"/>
      <path d="M98 22H143V67H98Z" fill="#18191f"/>
      <g fill="#b8a6ff">
        <rect x="98" y="25" width="14" height="14" rx="2"/><rect x="115" y="42" width="14" height="14" rx="2"/>
        <rect x="133" y="16" width="10" height="10" rx="2"/><rect x="98" y="59" width="14" height="14" rx="2"/>
      </g>
      <g fill="#7664bc"><rect x="98" y="42" width="14" height="14" rx="2"/><rect x="115" y="59" width="14" height="14" rx="2"/>
         <rect x="115" y="25" width="14" height="14" rx="2"/><rect x="134" y="35" width="11" height="11" rx="2"/></g>
      <path d="M135 55V75" stroke="#c2b3ff" stroke-width="3"/>
    </svg>
    <h2>画像をここにドロップ</h2>
    <button class="primary" id="open">${icon("folder")}画像を選択</button>
    <small>JPEG · PNG · WebP · BMP · TIFF</small>
  </div>
  <div id="workspace" hidden>
    <div class="tools">
      <button id="replace">${icon("folder")}開く</button>
      <span id="filename"></span>
      <span id="dimensions"></span>
      <span id="engine"></span>
      <button id="undo" aria-label="元に戻す" title="元に戻す">${icon("undo")}</button>
      <button id="redo" aria-label="やり直す" title="やり直す">${icon("redo")}</button>
    </div>
    <div class="editor">
      <div class="preview">
        <div class="stage"><canvas aria-label="画像上でドラッグしてモザイク範囲を追加"></canvas></div>
        <div class="hint"><span>ドラッグで範囲を追加</span><label><input id="guides" type="checkbox" checked>枠を表示</label></div>
      </div>
      <aside>
        <h3>${icon("sliders")}モザイク設定</h3>
        <label for="block">ブロックサイズ<output id="block-value"></output></label>
        <input type="range" min="4" max="128" id="block">
        <label for="padding">顔まわりの余白<output id="padding-value"></output></label>
        <input type="range" min="0" max="60" id="padding">
        <h3 class="masks">適用範囲<span id="count"></span></h3>
        <div id="regions"></div>
        <div class="actions">
          <select id="format" aria-label="保存形式"><option value="png">PNG</option><option value="jpg">JPEG</option></select>
          <button class="primary" id="save">${icon("download")}保存</button>
        </div>
      </aside>
    </div>
  </div>
  <footer id="status" role="status" aria-live="polite"></footer>
</section>`;

class AutoMosaic extends HTMLElement {
  constructor() {
    super();
    const root = this.attachShadow({mode: "open"});
    const content = template.content.cloneNode(true);
    content.querySelector("link").href = new URL("./style.css", import.meta.url);
    root.append(content);
    const $ = this.$ = selector => root.querySelector(selector);
    this.canvas = $("canvas");
    this.ctx = this.canvas.getContext("2d");
    const file = $("#file");
    $("#open").onclick = $("#replace").onclick = () => file.click();
    file.onchange = () => {
      this.open(file.files[0]);
      file.value = "";
    };
    $("#close").onclick = () => this.reset();
    $("#guides").onchange = () => this.draw();
    $("#undo").onclick = () => this.send({type: "undo"});
    $("#redo").onclick = () => this.send({type: "redo"});
    $("#save").onclick = () => this.send({type: "save", format: $("#format").value});
    for (const key of ["block", "padding"]) {
      const slider = $("#" + key);
      slider.oninput = () => {
        $("#" + key + "-value").value = slider.value + (key === "block" ? " px" : "%");
      };
      slider.onchange = () => this.send({type: key, value: slider.valueAsNumber});
    }
    const shell = $(".shell");
    shell.ondragover = event => {
      event.preventDefault();
      if (!this.busy) shell.classList.add("over");
    };
    shell.ondragleave = event => {
      if (!shell.contains(event.relatedTarget)) shell.classList.remove("over");
    };
    shell.ondrop = event => {
      event.preventDefault();
      shell.classList.remove("over");
      this.open(event.dataTransfer.files[0]);
    };
    shell.onkeydown = event => {
      if (event.key === "Escape") this.cancel();
      if (!(event.ctrlKey || event.metaKey) || event.key.toLowerCase() !== "z" || !this.frame) return;
      event.preventDefault();
      $(event.shiftKey ? "#redo" : "#undo").click();
    };
    this.bindCanvas();
  }

  disconnectedCallback() { this.reset(); }

  reset() {
    this.worker?.terminate();
    this.worker = this.frame = this.bitmap = this.start = null;
    this.canvas.width = this.canvas.height = 1;
    this.$("#regions").replaceChildren();
    this.$("#filename").textContent = "";
    this.$("#engine").textContent = "";
    this.$("#workspace").hidden = this.$("#close").hidden = true;
    this.$("#drop").hidden = false;
    this.setBusy(false);
  }

  open(file) {
    if (!file || this.busy) return;
    if (!this.worker) {
      try {
        this.worker = new Worker(new URL("./worker.js", import.meta.url), {type: "module"});
      } catch {
        this.fail();
        return;
      }
      const worker = this.worker;
      worker.onmessage = ({data}) => {
        if (this.worker === worker) this.receive(data);
      };
      worker.onerror = () => {
        if (this.worker === worker) this.fail();
      };
    }
    this.send({type: "open", file});
  }

  fail() {
    this.reset();
    this.setBusy(false, "処理を開始できませんでした");
  }

  send(data) {
    if (this.busy || !this.worker) return;
    this.cancel();
    const message = {open: "顔を検出中…", save: "画像を書き出しています…"}[data.type];
    this.setBusy(true, message || "モザイクを反映中…");
    this.worker.postMessage(data);
  }

  setBusy(busy, message = "") {
    this.busy = busy;
    this.$(".shell").setAttribute("aria-busy", String(busy));
    for (const element of this.shadowRoot.querySelectorAll("button,select,input")) {
      element.disabled = busy && element.id !== "close";
    }
    const f = this.frame;
    this.$("#undo").disabled = busy || !f?.undo;
    this.$("#redo").disabled = busy || !f?.redo;
    this.$("#save").disabled = busy || !f?.canExport;
    this.$("#status").textContent = message;
  }

  receive(data) {
    if (data.type === "error") {
      if (data.fatal) this.reset();
      this.setBusy(false, data.message);
      return;
    }
    if (data.type === "download") {
      const link = document.createElement("a");
      link.href = URL.createObjectURL(data.blob);
      link.download = data.name;
      link.click();
      setTimeout(() => URL.revokeObjectURL(link.href), 30000);
      this.setBusy(false);
      return;
    }

    const $ = this.$;
    this.frame = data;
    this.canvas.width = data.w;
    this.canvas.height = data.h;
    this.canvas.style.setProperty("--ratio", data.width / data.height);
    this.bitmap = new ImageData(new Uint8ClampedArray(data.pixels.buffer), data.w, data.h);
    $("#filename").textContent = data.filename;
    $("#dimensions").textContent = data.width + " × " + data.height;
    $("#engine").textContent = data.canExport ? (data.engine === "CPU" ? "Wasm" : data.engine) : "";
    $("#workspace").hidden = $("#close").hidden = false;
    $("#drop").hidden = true;
    for (const key of ["block", "padding"]) {
      $("#" + key).value = data[key];
      $("#" + key).oninput();
    }
    const regions = $("#regions");
    regions.replaceChildren();
    let faces = 0, manual = 0;
    data.regions.forEach((r, index) => {
      const button = document.createElement("button");
      button.className = r.face ? "face" : "manual";
      const name = r.face ? "顔 " + (++faces) : "手動 " + (++manual);
      button.textContent = name;
      if (r.face) button.setAttribute("aria-pressed", String(!!r.enabled));
      else button.setAttribute("aria-label", name + " を削除");
      button.insertAdjacentHTML("beforeend", r.face ? (r.enabled ? icon("check") : "") : icon("trash"));
      button.onclick = () => this.send({type: "toggle", index});
      button.onmouseenter = () => this.draw(null, index);
      button.onmouseleave = () => this.draw();
      regions.append(button);
    });
    $("#count").textContent = "自動 " + faces + " / 手動 " + manual;
    if (!data.regions.length) {
      regions.textContent = data.failed ? "顔検出に失敗しました" : "顔が見つかりませんでした";
    }
    this.draw();
    this.setBusy(false);
  }

  bindCanvas() {
    const canvas = this.canvas;
    const point = event => {
      const box = canvas.getBoundingClientRect();
      return [(event.clientX - box.left) / box.width * this.frame.width,
              (event.clientY - box.top) / box.height * this.frame.height];
    };
    canvas.onpointerdown = event => {
      if (this.busy || !this.frame || !event.isPrimary || event.button !== 0) return;
      canvas.setPointerCapture(event.pointerId);
      this.start = point(event);
    };
    canvas.onpointermove = event => {
      if (this.start && event.isPrimary) this.draw(point(event));
    };
    canvas.onpointerup = event => {
      if (!this.start || !event.isPrimary) return;
      const end = point(event);
      const corners = [...this.start, ...end];
      this.cancel();
      this.send({type: "add", corners});
    };
    canvas.onlostpointercapture = canvas.onpointercancel = () => this.cancel();
  }

  cancel() {
    if (!this.start) return;
    this.start = null;
    this.draw();
  }

  draw(end, highlight) {
    if (!this.frame) return;
    const {width, height, w, h, regions} = this.frame;
    const ctx = this.ctx;
    ctx.putImageData(this.bitmap, 0, 0);
    ctx.save();
    ctx.scale(w / width, h / height);
    ctx.lineWidth = 2 * width / Math.max(1, this.canvas.getBoundingClientRect().width);
    regions.forEach((r, index) => {
      if (!r.enabled || (!this.$("#guides").checked && highlight !== index)) return;
      ctx.strokeStyle = highlight === index ? "#fff" : r.face ? "#baa8ff" : "#64ead4";
      ctx.strokeRect(r.x, r.y, r.w, r.h);
    });
    if (end && this.start) {
      const [x, y] = this.start;
      ctx.fillStyle = "#65f4d62b";
      ctx.strokeStyle = "#64ead4";
      ctx.fillRect(x, y, end[0] - x, end[1] - y);
      ctx.strokeRect(x, y, end[0] - x, end[1] - y);
    }
    ctx.restore();
  }
}

if (!customElements.get("auto-mosaic")) customElements.define("auto-mosaic", AutoMosaic);
