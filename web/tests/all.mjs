// Runs all tests of the page side by side, each in a process and a browser of its own (#2).
// Usage: node web/tests/all.mjs <built page> <folder for pictures> [chrome] [1/3]
// With 1/3 it runs the first of three parts, so that three computers share the work; each test is in one of them.
// Original code, no packages.

import { spawn } from "node:child_process";
import { readFile } from "node:fs/promises";
import { availableParallelism } from "node:os";
import { basename, join } from "node:path";
import { KINDS } from "./scan-worse.mjs";

const [dir, out, chrome = "google-chrome", share = "1/1"] = process.argv.slice(2);
const [part, parts] = (/^\d+\/\d+$/.test(share) ? share : "").split("/").map(Number);
if (!(part >= 1 && part <= parts)) throw new Error(`which part? ${share} is not one like 1/3, in whole numbers`);
const here = (name) => new URL(name, import.meta.url);
const jobs = [[here("../../format/test.mjs")], [here("values.mjs"), dir], [here("offers.mjs"), dir], [here("title.mjs"), dir], [here("limited.mjs"), dir], [here("kept.mjs"), dir], [here("made-up.mjs"), dir], [here("layers.mjs"), dir], [here("entries.mjs"), dir], [here("rows.mjs"), dir], [here("named.mjs"), dir], [here("signs.mjs"), dir], [here("symbols.mjs"), dir], [here("modules.mjs"), dir], [here("brackets.mjs"), dir], [here("level.mjs"), dir], [here("times.mjs"), dir], [here("opaque.mjs"), dir], [here("sheets-own.mjs"), dir], [here("arcs.mjs"), dir], [here("tags.mjs"), dir], [here("heads.mjs"), dir], [here("holes.mjs"), dir], [here("flats.mjs"), dir], [here("no-place.mjs"), dir], [here("reading.mjs"), dir, join(out, "drawings")], [here("unused.mjs"), dir, join(out, "unused")]];
// The hostile files first: they take longest.
for (const file of ["hostile.mjs", "smoke.mjs", "pictures.mjs", "camera.mjs", "people.mjs", "marks.mjs", "taps.mjs", "leaving.mjs", "revision.mjs", "reads.mjs", "calm.mjs", "last-size.mjs", "grips.mjs", "legend.mjs", "looks.mjs", "units.mjs", "general.mjs", "fonts.mjs", "scan-ui.mjs", "scan-asks.mjs", "scan-title.mjs", "scan-again.mjs", "scan-inches.mjs", "flat-ui.mjs", "flat-hand.mjs", "said.mjs", "make.mjs", "asked.mjs", "passed-over.mjs"]) {
  const names = [...(await readFile(here(file), "utf8")).matchAll(/^await test\("([^"]+)"/gm)].map((m) => m[1]).reverse();
  if (!names.length) throw new Error(`${file} has no test`);
  jobs.push(...names.map((name) => [here(file), dir, out, chrome, name]));
}
jobs.push([here("only-picture.mjs"), dir]);
jobs.push([here("notes.mjs"), dir]);
jobs.push([here("rules.mjs"), dir], [here("assumed.mjs"), dir]);
jobs.push([here("limits.mjs"), dir]);
jobs.push([here("holds.mjs"), dir]);
jobs.push(...["public", "made"].map((which) => [here("public.mjs"), dir, out, chrome, which]));
jobs.push([here("random.mjs"), dir]);
jobs.push([here("told.mjs"), dir]);
jobs.push([here("count.mjs"), dir]);
jobs.push([here("licences.mjs"), dir]);
jobs.push([here("send.mjs"), dir, out, chrome]);
jobs.push([here("ends.mjs"), dir, out, chrome]);
jobs.push([here("scan-keeps.mjs"), dir]);
// The scans, each kind by itself: these take long too, so they begin early.
jobs.splice(12, 0, ...[...KINDS.keys(), "public"].map((kind) => [here("scans.mjs"), dir, out, chrome, String(kind)]), ...["screenshot", "scan"].map((style) => [here("made-sheets.mjs"), dir, out, chrome, style]), [here("scan-ways.mjs"), dir, out, chrome], [here("scan-fractions.mjs"), dir, out, chrome], [here("scan-book.mjs"), dir, out, chrome], ...[0, 1, 2, 3, 4, 5].map((part) => [here("scan-frames.mjs"), dir, out, chrome, String(part)]), ...[0, 1, 2, 3].map((part) => [here("scan-chains.mjs"), dir, out, chrome, String(part)]), ...["scans-1", "scans-2", "clean"].map((which) => [here("old-us.mjs"), dir, out, chrome, which]));
jobs.push([here("saves.mjs"), dir], [here("broken.mjs"), dir]);
jobs.push([here("lost.mjs"), dir]);
jobs.push([here("again.mjs"), dir]);
jobs.push(...["gone", "bare", "blurred", "wrong", "few", "holes", "proof", "file", "back", "others"].map((group) => [here("flat.mjs"), dir, group]));
jobs.push(...["pieces.mjs", "agree.mjs", "stairs.mjs", "one-side.mjs"].map((name) => [here(name), dir]));
jobs.push([here("two-units.mjs"), dir]);
const total = jobs.length;
jobs.splice(0, total, ...jobs.filter((_, i) => i % parts === part - 1));
console.log(`part ${part} of ${parts}: ${jobs.length} of ${total} tests`);
let failed = 0;
const times = [];
const seconds = (ms) => `${(ms / 1000).toFixed(1)} s`;
const worker = async () => {
  for (let job = jobs.shift(); job; job = jobs.shift()) {
    const [file, ...args] = job;
    // What it is called: its file, and what it runs of it.
    const name = [basename(file.pathname), ...args.slice(1).filter((arg) => arg !== chrome && !arg.startsWith(out))].join(" ");
    const began = performance.now();
    const child = spawn(process.execPath, [file.pathname, ...args], { stdio: ["ignore", "pipe", "pipe"] });
    let text = "";
    for (const stream of [child.stdout, child.stderr]) stream.on("data", (d) => { text += d; });
    const code = await new Promise((done) => child.once("close", done));
    const ms = performance.now() - began;
    times.push({ name, ms });
    // The time right after each test, not only at the end: a run that is stopped at its limit shows it too (#149).
    process.stdout.write(`${code === 0 ? "" : `FAILED: ${name}\n`}${text}time: ${seconds(ms)} ${name}\n`);
    if (code !== 0) failed += 1;
  }
};
await Promise.all(Array.from({ length: Math.max(1, Math.min(4, Math.floor(availableParallelism() / 2))) }, worker));
console.log(`the tests that took longest, of ${seconds(performance.now())} in all:`);
for (const { name, ms } of times.sort((a, b) => b.ms - a.ms).slice(0, 10)) console.log(`${seconds(ms).padStart(9)} ${name}`);
if (failed) {
  console.error(`${failed} failed`);
  process.exit(1);
}
