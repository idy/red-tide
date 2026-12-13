import assert from "node:assert/strict";
import { once } from "node:events";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { createRequire } from "node:module";
import { extname, join } from "node:path";

const [pageDir, sdkDir, flag] = process.argv.slice(2);
const mount = "/play/gizlet.io/idy/red-tide/dev/";
const sdkPath = "/sdk/input/";
const contentTypes = new Map([
  [".js", "text/javascript"], [".css", "text/css"], [".html", "text/html"],
  [".wasm", "application/wasm"], [".png", "image/png"],
]);
const player = `<!doctype html>
<meta charset="utf-8">
<title>Red Tide · Player test</title>
<link rel="icon" href="data:,">
<style>body{margin:0}iframe{display:block;border:0;width:100vw;height:100dvh;pointer-events:none}</style>
<iframe title="Red Tide" tabindex="-1" allow="autoplay" sandbox="allow-scripts allow-pointer-lock"></iframe>
<script type="module">
  import { connectFrame } from "/sdk/input/1.js";
  const target = document.querySelector("iframe");
  connectFrame(target, {
    config: { version: 1, keyboard: { a: ["KeyM"] } },
    storage: {
      load() { return Object.fromEntries(Object.entries(localStorage)); },
      save(name, data) {
        if (data === null) localStorage.removeItem(name);
        else localStorage.setItem(name, data);
      },
    },
  });
  target.src = "${mount}index.html";
</script>`;

const server = createServer(async (request, response) => {
  response.setHeader("Cache-Control", "no-store");
  const route = request.url.split("?")[0];
  if (route === "/player") {
    response.writeHead(200, { "Content-Type": "text/html; charset=utf-8" }).end(player);
    return;
  }
  const inFrame = route.startsWith(mount);
  const input = route.startsWith(sdkPath);
  const base = inFrame ? mount : input ? sdkPath : "/";
  const name = route.slice(base.length) || "index.html";
  const filename = input && name === "1.js" ? "index.js" : name;
  if (!/^[a-zA-Z0-9_-]+\.[a-z0-9]+$/.test(filename)) {
    response.writeHead(404).end();
    return;
  }
  try {
    const bytes = await readFile(join(input ? sdkDir : pageDir, filename));
    if (inFrame) {
      response.setHeader("Content-Security-Policy", [
        "sandbox allow-scripts allow-pointer-lock",
        `default-src ${origin} blob: data:`,
        `script-src ${origin} 'unsafe-inline' 'wasm-unsafe-eval' 'unsafe-eval' blob:`,
        `style-src ${origin} 'unsafe-inline'`, "form-action 'none'", "base-uri 'none'",
      ].join("; "));
    }
    response.writeHead(200, {
      "Access-Control-Allow-Origin": "*",
      "Content-Length": bytes.length,
      "Content-Type": contentTypes.get(extname(filename)) ?? "application/octet-stream",
    }).end(bytes);
  } catch {
    response.writeHead(404).end();
  }
});

async function exercise(browser, framed) {
  const mode = framed ? "hosted" : "standalone";
  const page = await browser.newPage({
    viewport: framed ? { width: 640, height: 480 } : { width: 560, height: 700 },
    deviceScaleFactor: framed ? 1 : 2,
    locale: framed ? "en-US" : "zh-CN",
  });
  const problems = [];
  page.on("pageerror", error => problems.push(error.message));
  page.on("console", entry => {
    if (entry.type() === "error" || /panicked|failed to (load|compile|link)/i.test(entry.text())) {
      problems.push(entry.text());
    }
  });
  page.on("response", response => {
    if (!response.ok()) problems.push(response.url() + " " + response.status());
  });

  const capture = async stage => {
    if (process.env.RED_TIDE_SCREENSHOTS) {
      await page.screenshot({ path: join(process.env.RED_TIDE_SCREENSHOTS, mode + "-" + stage + ".png"), scale: "css" });
    }
  };
  async function checkDeck() {
    const png = await page.screenshot({ scale: "css" });
    const covered = await page.evaluate(async bytes => {
      const picture = await createImageBitmap(new Blob([new Uint8Array(bytes)], { type: "image/png" }));
      const canvas = new OffscreenCanvas(160, 120);
      const draw = canvas.getContext("2d");
      draw.drawImage(picture, 0, 0, 160, 120);
      picture.close();
      const strip = draw.getImageData(29, 93, 46, 7).data;
      let water = 0;
      for (let offset = 0; offset < strip.length; offset += 4) {
        const [red, green, blue] = strip.subarray(offset, offset + 3);
        if (red < 24 && green > 76 && green < 145 && blue > green + 17) water++;
      }
      return water / (strip.length / 4);
    }, Array.from(png));
    assert(covered < 0.35, "The distant river obscured the train deck at " + page.viewportSize().width);
  }
  async function screen(width, height) {
    const frame = framed ? await (await page.waitForSelector("iframe")).contentFrame() : page.mainFrame();
    await frame.waitForFunction(expected => {
      if (document.documentElement.classList.contains("failed")) throw new Error("Player startup failed");
      const view = window.gizletViewport;
      const canvas = document.querySelector("canvas");
      return document.documentElement.classList.contains("ready") && window.gizletInput.active()
        && canvas.width === expected.width && canvas.height === expected.height
        && view.pixelWidth === expected.width && view.pixelHeight === expected.height;
    }, { width, height }, { timeout: 25000 });
    assert.equal(await frame.evaluate(() => window.gizletInput.hosted), framed);
    assert.equal(await frame.locator("#legend").isVisible(), !framed);
    assert(await frame.evaluate(() => !!document.querySelector("canvas").getContext("webgl2")));
    if (framed) assert.equal(await frame.evaluate(() => window.origin), "null");
    return frame;
  }
  try {
    await page.goto(origin + (framed ? "/player" : "/"));
    let frame = framed ? await screen(640, 480) : await screen(1024, 576);
    await capture("title");
    if (framed) {
      for (const size of [{ width: 1024, height: 768 }, { width: 960, height: 540 }]) {
        await page.setViewportSize(size);
        frame = await screen(size.width, size.height);
        await capture("viewport-" + size.width);
      }
    } else {
      await page.locator("#legend").click();
      assert.match(await page.locator('[data-control="a"] kbd').innerText(), /K/);
      await capture("mapping");
      await page.locator("#legend").click();
      await page.setViewportSize({ width: 954, height: 398 });
      await screen(1024, 576);
      await capture("landscape");
      await page.setViewportSize({ width: 560, height: 700 });
      await screen(1024, 576);
    }
    async function toggleLanguage(expectedChinese) {
      await page.keyboard.press("KeyO");
      await page.waitForFunction(expected => {
        const saved = localStorage.getItem("red-tide");
        return saved?.startsWith("RT1 " + Number(expected) + " ");
      }, expectedChinese, { timeout: 7000 });
    }
    await toggleLanguage(framed);
    const saved = await page.evaluate(() => localStorage.getItem("red-tide"));
    await page.reload();
    frame = framed ? await screen(960, 540) : await screen(1024, 576);
    assert.equal(await frame.evaluate(() => window.gizletInput.storage.getItem("red-tide")), saved);
    await toggleLanguage(!framed);
    await frame.evaluate(async () => {
      const { TARGETS } = await import("gizlet-input");
      const original = window.gizletInput.poll;
      window.received = [];
      window.gizletInput.poll = () => {
        const state = original();
        state.presses.forEach((pressed, index) => { if (pressed) window.received.push(TARGETS[index]); });
        return state;
      };
    });
    async function consumed(control) {
      await frame.waitForFunction(name => window.received.includes(name), control, { timeout: 5000 });
      await frame.evaluate(() => {
        window.received.length = 0;
        return new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve())));
      });
    }
    if (framed) await page.keyboard.press("KeyM");
    else await page.locator('[data-control="a"]').click();
    await consumed("a");
    await page.keyboard.down("ArrowUp");
    await consumed("up");
    await page.keyboard.up("ArrowUp");
    await capture("play");
    if (framed) {
      for (const size of [{ width: 640, height: 480 }, { width: 1024, height: 768 }]) {
        await page.setViewportSize(size);
        frame = await screen(size.width, size.height);
        await capture("play-" + size.width);
        await checkDeck();
      }
    }
    await page.keyboard.press("KeyP");
    await consumed("start");
    await toggleLanguage(framed);
    await capture("pause");
    await page.keyboard.press("KeyP");
    await consumed("start");
    await capture("resume");
    assert.deepEqual(problems, []);
    console.log(mode + " passed (WebGL 2, viewport, input, language, save, reload, start and pause controls)");
  } catch (error) {
    console.error(mode, problems);
    await capture("error");
    throw error;
  } finally {
    await page.close();
  }
}

server.listen(0, "127.0.0.1");
await once(server, "listening");
const origin = "http://127.0.0.1:" + server.address().port;
if (flag === "--serve") {
  console.log(`Standalone ${origin}/\nSandbox ${origin}/player`);
} else {
  let browser;
  try {
    const { chromium } = createRequire(import.meta.url)("playwright");
    browser = await chromium.launch({ args: ["--enable-unsafe-swiftshader"] });
    await exercise(browser, false);
    await exercise(browser, true);
  } finally {
    await browser?.close();
    server.close();
  }
}
