#!/usr/bin/env node
// Record local release metadata without touching the hosted updater channel.
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const readJson = (path) => JSON.parse(readFileSync(path, "utf8"));
const { version } = readJson("package.json");
const release = join("release", version);
const manifest = readJson("release/updater-manifest.production.json");
const provenance = readJson("src-tauri/gen/build_provenance.json");
const artifact = `Versefolio_${version}_aarch64.app.tar.gz`;
const platform = manifest.platforms["darwin-aarch64"];
if (manifest.version !== version || provenance.app_version !== version ||
    platform.url !== `https://github.com/cloudbydefault/Versefolio/releases/download/v${version}/${artifact}`) {
  throw new Error("Production updater metadata does not match the packaged release");
}
const signature = readFileSync(join(release, `${artifact}.sig`), "utf8").trim();
if (!signature) throw new Error("Missing production updater signature");
const writeJson = (path, data) => writeFileSync(path, `${JSON.stringify(data, null, 2)}\n`);
const status = execFileSync("git", [
  "status", "--porcelain", "--untracked-files=normal", "--", ".", ":(exclude)src-tauri/gen/build_provenance.json",
], { encoding: "utf8" });
writeJson(join(release, "build-provenance.json"), { ...provenance, source_dirty: Boolean(status.trim()) });
platform.signature = signature;
manifest.pub_date = provenance.build_timestamp_utc;
writeJson(join(release, "updater-manifest.json"), manifest);
