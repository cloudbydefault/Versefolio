#!/usr/bin/env node
/**
 * Writes src-tauri/gen/build_provenance.json after Vite build.
 * Consumed by Rust (include_str) and packaging verification scripts.
 */
import { createHash } from "node:crypto";
import { execSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..");
const DIST_ASSETS = join(ROOT, "dist", "assets");
const OUT_DIR = join(ROOT, "src-tauri", "gen");
const OUT_FILE = join(OUT_DIR, "build_provenance.json");

const UI_MARKER = "prayer-journal-v4";

function gitCommit() {
  try {
    return execSync("git rev-parse HEAD", { cwd: ROOT, encoding: "utf8" }).trim();
  } catch {
    return "unknown";
  }
}

function sha256File(path) {
  const data = readFileSync(path);
  return createHash("sha256").update(data).digest("hex");
}

function mainJsFile() {
  if (!existsSync(DIST_ASSETS)) {
    throw new Error(`Missing ${DIST_ASSETS} — run vite build first`);
  }
  const mains = readdirSync(DIST_ASSETS).filter((n) => /^main-.*\.js$/.test(n));
  if (mains.length !== 1) {
    throw new Error(`Expected exactly one dist/assets/main-*.js, found: ${mains.join(", ") || "(none)"}`);
  }
  return mains[0];
}

const pkg = JSON.parse(readFileSync(join(ROOT, "package.json"), "utf8"));
const mainFile = mainJsFile();
const mainPath = join(DIST_ASSETS, mainFile);
const mainSha = sha256File(mainPath);

let appCssSha = "";
const appCss = readdirSync(DIST_ASSETS).find((n) => /^app-.*\.css$/.test(n));
if (appCss) {
  appCssSha = sha256File(join(DIST_ASSETS, appCss));
}

const payload = {
  app_version: pkg.version,
  git_commit: gitCommit(),
  build_timestamp_utc: new Date().toISOString(),
  frontend_main_file: mainFile,
  frontend_main_sha256: mainSha,
  frontend_app_css_sha256: appCssSha || null,
  frontend_ui_marker: UI_MARKER,
};

mkdirSync(OUT_DIR, { recursive: true });
writeFileSync(OUT_FILE, `${JSON.stringify(payload, null, 2)}\n`, "utf8");
console.log(`Wrote ${OUT_FILE} (main ${mainFile} sha256=${mainSha.slice(0, 12)}…)`);