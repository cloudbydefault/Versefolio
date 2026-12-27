#!/usr/bin/env node
/**
 * Browser-based atlas screenshots for docs/ATLAS_RENDERING_VALIDATION.md.
 * Requires: npm run build && npx playwright install chromium (first run).
 */
import { spawn, spawnSync } from "node:child_process";
import { existsSync, readdirSync, rmSync } from "node:fs";
import { access, mkdir, writeFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
// Keep browser binaries in node_modules (avoids stale global Playwright cache paths).
process.env.PLAYWRIGHT_BROWSERS_PATH ??= "0";
const outDir = path.join(root, "docs/atlas-validation");
const presets = [
  { id: "world", label: "biblical-world" },
  { id: "israel", label: "israel-judah" },
  { id: "galilee", label: "galilee" },
  { id: "egypt", label: "egypt-sinai" },
  { id: "mesopotamia", label: "mesopotamia" },
  { id: "dothan", label: "dothan-selected", selectPlace: "dothan" },
];

async function waitForPreview(port) {
  for (let i = 0; i < 40; i++) {
    try {
      const res = await fetch(`http://127.0.0.1:${port}/`);
      if (res.ok) return;
    } catch {
      /* retry */
    }
    await new Promise((r) => setTimeout(r, 250));
  }
  throw new Error("preview server did not start");
}

function purgeBrokenBrowserInstalls() {
  if (resolveChromiumLaunchOptions().executablePath) return;
  const browsers = path.join(root, "node_modules/playwright-core/.local-browsers");
  if (!existsSync(browsers)) return;
  for (const name of readdirSync(browsers)) {
    if (!name.startsWith("chromium")) continue;
    try {
      rmSync(path.join(browsers, name), { recursive: true, force: true });
      console.warn(`Removed incomplete Playwright browser bundle: ${name}`);
    } catch {
      /* ignore */
    }
  }
}

function ensureChromium() {
  purgeBrokenBrowserInstalls();
  if (resolveChromiumLaunchOptions().executablePath) return;
  const install = spawnSync(
    "npx",
    ["playwright", "install", "chromium"],
    { cwd: root, stdio: "inherit", env: process.env },
  );
  if (install.status !== 0) {
    console.error("playwright install chromium failed");
    process.exit(1);
  }
}

/** Prefer headless shell; fall back to full Chromium zip (common after partial installs). */
function resolveChromiumLaunchOptions() {
  const browsers = path.join(root, "node_modules/playwright-core/.local-browsers");
  if (!existsSync(browsers)) return {};
  for (const name of readdirSync(browsers)) {
    if (!name.startsWith("chromium_headless_shell-")) continue;
    const shell = path.join(browsers, name, "chrome-mac", "headless_shell");
    if (existsSync(shell)) return { executablePath: shell };
  }
  for (const name of readdirSync(browsers)) {
    if (!name.startsWith("chromium-")) continue;
    const exe = path.join(
      browsers,
      name,
      "chrome-mac",
      "Chromium.app",
      "Contents",
      "MacOS",
      "Chromium",
    );
    if (existsSync(exe)) return { executablePath: exe, headless: true };
  }
  return {};
}

async function main() {
  const distHarness = path.join(root, "dist/atlas-snapshot.html");
  try {
    await access(distHarness);
  } catch {
    console.error("Missing dist/atlas-snapshot.html — run: npm run build");
    process.exit(1);
  }

  let chromium;
  try {
    ({ chromium } = await import("playwright"));
  } catch {
    console.error("Playwright is required. Run: npm install -D playwright");
    process.exit(1);
  }

  if (process.env.SKIP_PLAYWRIGHT_INSTALL !== "1") {
    ensureChromium();
  }

  await mkdir(outDir, { recursive: true });
  const port = 4173;
  const preview = spawn("npm", ["run", "preview", "--", "--port", String(port), "--host", "127.0.0.1"], {
    cwd: root,
    stdio: "ignore",
    env: { ...process.env, BROWSER: "none" },
  });

  try {
    await waitForPreview(port);
    const browser = await chromium.launch(resolveChromiumLaunchOptions());
    const page = await browser.newPage({ viewport: { width: 1080, height: 720 } });
    await page.goto(`http://127.0.0.1:${port}/atlas-snapshot.html`, { waitUntil: "load", timeout: 60_000 });
    await page.locator(".biblical-atlas__svg").waitFor({ timeout: 120_000 });
    await page.waitForFunction(() => window.__ATLAS_SNAPSHOT__ != null, { timeout: 90_000 });

    const manifest = [];
    for (const preset of presets) {
      await page.evaluate((pid) => {
        window.__ATLAS_SNAPSHOT__?.applyPreset(pid);
      }, preset.id);
      if (preset.selectPlace) {
        await page.evaluate((q) => {
          window.__ATLAS_SNAPSHOT__?.selectPlaceByQuery(q);
        }, preset.selectPlace);
      }
      await page.waitForTimeout(400);
      const file = path.join(outDir, `${preset.label}.png`);
      await page.locator(".biblical-atlas__svg").screenshot({ path: file });
      manifest.push({ preset: preset.label, file: path.relative(root, file) });
    }
    await browser.close();
    await writeFile(
      path.join(outDir, "manifest.json"),
      JSON.stringify({ generatedAt: new Date().toISOString(), shots: manifest }, null, 2),
    );
    console.log(`Wrote ${manifest.length} atlas screenshots to ${path.relative(root, outDir)}`);
  } finally {
    preview.kill("SIGTERM");
  }
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});