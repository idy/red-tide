const root = document.documentElement;
const deck = document.getElementById("deck");
const canvas = document.getElementById("canvas");
const boot = document.getElementById("boot");
const meter = boot.querySelector("progress");
const chinese = navigator.language.split("-")[0].toLowerCase() === "zh";

function failure(reason) {
  console.error(reason);
  root.classList.add("failed");
  root.classList.remove("ready");
  boot.hidden = false;
  boot.textContent = chinese ? "启动失败，请刷新页面重试。" : "Couldn’t start Red Tide. Reload to try again.";
}

function measure() {
  if (!window.gizletInput.hosted) {
    const area = getComputedStyle(document.body);
    const availableWidth = document.body.clientWidth - parseFloat(area.paddingInlineStart) - parseFloat(area.paddingInlineEnd);
    const availableHeight = document.body.clientHeight - parseFloat(area.paddingTop) - parseFloat(area.paddingBottom);
    const scale = Math.min(availableWidth / (deck.offsetWidth + 16), availableHeight / (deck.offsetHeight + 20));
    deck.style.setProperty("--scale", scale);
  }
  const bounds = canvas.getBoundingClientRect();
  const { width, height } = bounds;
  if (width <= 0 || height <= 0) return;
  const pixelRatio = window.devicePixelRatio || 1;
  const existing = window.gizletViewport;
  if (existing && existing.width === width && existing.height === height && existing.pixelRatio === pixelRatio) return;
  const viewport = {
    width, height, pixelRatio,
    pixelWidth: Math.max(Math.round(pixelRatio * width), 1),
    pixelHeight: Math.max(Math.round(pixelRatio * height), 1),
    aspectRatio: width / height,
  };
  window.gizletViewport = viewport;
  window.dispatchEvent(new CustomEvent("gizlet:resize", { detail: viewport }));
}

function observePixels() {
  measure();
  const density = matchMedia(`(resolution: ${devicePixelRatio}dppx)`);
  density.addEventListener("change", observePixels, { once: true });
}

function controls(input) {
  const legend = document.getElementById("legend");
  const glyphs = new Map([
    ["Space", "␣"], ["Enter", "↵"], ["Backspace", "⌫"],
    ["ArrowUp", "↑"], ["ArrowDown", "↓"], ["ArrowLeft", "←"], ["ArrowRight", "→"],
  ]);
  const touches = new Map();
  const focus = () => canvas.focus({ preventScroll: true });
  legend.addEventListener("click", () => {
    legend.setAttribute("aria-pressed", deck.classList.toggle("labels"));
    focus();
  });
  for (const button of document.querySelectorAll("[data-control]")) {
    const name = button.dataset.control;
    const keys = input.keysFor(name);
    const cap = document.createElement("kbd");
    cap.setAttribute("aria-hidden", "true");
    cap.textContent = keys.map(key => glyphs.get(key) || key.replace(/^(Key|Digit)/, "")).join(" ");
    button.title = keys.join(" / ");
    button.append(cap);
    button.addEventListener("click", event => {
      if (event.detail === 0) {
        input.press(button, name);
        window.setTimeout(() => input.release(button), 90);
        focus();
      }
    });
  }
  function lift(pointer) {
    const previous = touches.get(pointer);
    if (!previous) return;
    touches.delete(pointer);
    input.release(pointer);
    if (![...touches.values()].includes(previous)) previous.classList.remove("down");
  }
  function hold(event, control) {
    if (control === touches.get(event.pointerId)) return;
    lift(event.pointerId);
    if (control) {
      touches.set(event.pointerId, control);
      control.classList.add("down");
      input.press(event.pointerId, control.dataset.control);
    }
  }
  deck.addEventListener("pointerdown", event => {
    const button = event.target.closest("[data-control]");
    if (event.button !== 0 || !button) return;
    event.preventDefault();
    deck.setPointerCapture(event.pointerId);
    hold(event, button);
    focus();
  });
  deck.addEventListener("pointermove", event => {
    if (!deck.hasPointerCapture(event.pointerId)) return;
    hold(event, document.elementFromPoint(event.clientX, event.clientY)?.closest("[data-control]"));
  });
  for (const type of ["lostpointercapture", "pointerup", "pointercancel"]) {
    deck.addEventListener(type, event => lift(event.pointerId));
  }
  window.addEventListener("blur", () => touches.forEach((button, pointer) => lift(pointer)));
  focus();
}

async function launch() {
  if (chinese) {
    root.lang = "zh-CN";
    document.title = "赤潮突击队";
    canvas.setAttribute("aria-label", document.title);
    document.querySelector("#legend span").textContent = "键位";
    boot.querySelector("span").textContent = "正在载入赤潮突击队…";
  }
  const { guest } = await import("gizlet-input");
  const input = guest({ target: canvas });
  window.gizletInput = input;
  if (input.hosted) root.classList.add("hosted");
  else controls(input);
  observePixels();
  const observer = new ResizeObserver(measure);
  observer.observe(document.body);
  observer.observe(canvas);
  window.addEventListener("resize", measure);
  await input.ready;
  if (!window.gizletViewport) await new Promise(resolve => window.addEventListener("gizlet:resize", resolve, { once: true }));
  const [{ default: loadAssets }, { default: startGame }] = await Promise.all([
    import("./assets.js"), import("./game.js"),
  ]);
  const options = {
    canvas,
    onAbort: failure,
    locateFile: file => new URL(file, import.meta.url).href,
    setStatus(message) {
      const progress = message.match(/(\d+)\/(\d+)/);
      if (progress && Number(progress[2])) meter.value = Number(progress[1]) / Number(progress[2]);
    },
  };
  await Promise.all([loadAssets(options), startGame(options)]);
  if (root.classList.contains("failed")) return;
  root.classList.add("ready");
  boot.hidden = true;
}

canvas.addEventListener("webglcontextlost", failure);
window.addEventListener("unhandledrejection", event => failure(event.reason));
launch().catch(failure);
