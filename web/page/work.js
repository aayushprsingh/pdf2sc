// What the page holds in common (#2): the work, which is the file of #3 itself, the points that a person
// is setting now, and how the page speaks to the person. Original code.

import { write } from "./check.js";
import { circle, distance, onto } from "./geometry.js";
import { regrip } from "./grips.js";
import { endGuide, guide, guideSays } from "./guide.js";
import { KINDS, POINTS } from "./judge.js";

export const $ = (id) => document.getElementById(id);

export const app = {
  work: null, // the file of docs/format.md, always complete
  file: null, // {blob, kind, name, pasted, inside, sum} of the drawing; inside: it came in a saved work, sum: as what
  stage: null,
  saved: "", // the work as it was last saved or opened
  untouched: null, // a new work as the page made it, as long as it is in no file; else null
  step: 1,
  reading: null, // what the page read by itself (proposals.js)
  result: null, // what stands on this page (read.js), also after the readings are put away: the unit and the scale need it
  places: new Map(), // id -> four corners: where the numbers of the last reading stand, also after the proposals are taken away
  said: null, // the scale of the title block that was in use before a scan was read again (proposals.js)
  task: null, // {kind, hints, need, full(points), moved(points), stopped(), stop, from, grips}: what the points are for; grips: they can be moved at once; from: the pressed button
};

export function newWork({ sha256, kind, pages }, number, { width, height, unit }) {
  const round = (n) => Math.round(n * 1000) / 1000;
  return {
    format: "pdf2sc-dimensions",
    version: 2,
    drawing: {
      sha256,
      file_name: null,
      kind,
      page: { number, of: pages, width: round(width), height: round(height), unit },
      turn: 0,
      unit: "mm", // there is always one: firstUnit (unit.js) says which
      unit_from: "default",
      scale: null,
      projection: null,
      lines: null,
      title_block: { part_name: null, drawing_number: null, revision: null, material: null, scale: null },
      views: [],
    },
    dimensions: [],
  };
}

export const isChanged = () => Boolean(app.work) && write(app.work) !== app.saved;
// Marks of the person on this page; what the page read by itself, and nobody touched, is not lost.
export const hasMarks = () => Boolean(app.work && (app.work.dimensions.some((d) => d.confirmed) || (isChanged() && (app.work.dimensions.length || app.work.drawing.scale))));

// Each form says here what is typed in it and not kept yet: a function that gives a text, or "".
export const forms = [];
// These keep their text when a row or a step is left: they ask only before the work itself is put away.
export const stays = [];
export const isTyped = () => [...forms, ...stays].some((typed) => typed());

// Each way out of a form goes through here first: true when nothing gets lost, or the person agrees.
export async function mayLeave() {
  const typed = forms.map((f) => f()).find(Boolean);
  return !typed || ask(`This is not kept yet: ${typed}. Leave it and lose it?`, "Yes, lose it");
}

export function say(message, bad = false) {
  for (const id of ["status", "hint"]) {
    $(id).textContent = message;
    $(id).classList.toggle("bad", bad);
  }
  guideSays(message, bad);
}

// Asks before something is lost. Resolves to true or false; Escape is false. `next`: nothing gets lost, and yes is the way on: then
// it has the color of that (#154). The focus stays on the other one, so that a key that is held down confirms nothing.
export function ask(question, yes, next = false) {
  const box = $("ask");
  if (box.open) return Promise.resolve(false); // one question at a time
  $("ask-text").textContent = question;
  $("ask-yes").textContent = yes;
  $("ask-yes").classList.toggle("main", next);
  $("ask-no").classList.toggle("main", !next);
  box.showModal();
  return new Promise((done) => {
    const end = (answer) => {
      box.close();
      done(answer);
    };
    $("ask-yes").onclick = () => end(true);
    $("ask-no").onclick = () => end(false);
    // The browser tells it a moment later. Then the next question can be open already, and this is no answer to it.
    box.onclose = () => box.open || done(false);
  });
}

const tidy = (p) => p.map((n) => Math.round(n * 100) / 100);

// Starts to collect points for `task`. With points it starts complete: they can only be moved.
export function collect(task, points = []) {
  app.task = task;
  const tool = Boolean(task) && points.length < (task.need ?? 0);
  app.stage.set({ tool, points: [...points], kind: task?.kind ?? null, moving: Boolean(task?.grips), grip: null });
  $("view").classList.toggle("set", tool);
  showStop(tool);
  if (tool) hint();
  else endGuide();
}

// The Cancel button beside the button that started the points.
function showStop(on) {
  for (const b of document.querySelectorAll("[data-stop]")) b.hidden = !on || b.dataset.stop !== app.task.stop;
}

// Gives the drawing the keys. It is in sight wherever the page is, and the page does not move away from the button
// that was pressed; only with large letters on a small screen it scrolls away, and has to be brought back (app.js).
export function goToView() {
  $("view").focus({ preventScroll: true });
  if (document.documentElement.classList.contains("tight")) document.querySelector(".stage").scrollIntoView({ block: "start" });
}

export function stopTask() {
  const { task } = app;
  collect(null);
  task?.stopped?.();
}

function hint() {
  const n = app.stage.points.length;
  const { kind, hints, need, stop, from } = app.task;
  guide(kind, n, hints[n], from ?? document.querySelector(`[data-stop="${stop}"]`));
  say(`${hints[n]} (${n + 1} of ${need})`);
}

// An angle is pressed side, corner, side; the file has its corner first (docs/format.md).
const asInFile = (kind, points) => (kind === "angle" ? [points[1], points[0], points[2]] : points);

export const onPoints = {
  tap(at) {
    const { stage, task } = app;
    const p = tidy(at);
    // Also on the page of the work: a drawing that is opened with it can be up to one point larger (app.js).
    if (!stage.onPage(p) || distance(p, onto(p, app.work.drawing.page)) > 0) return say("That is beside the drawing. Press on the drawing.", true);
    if (stage.points.some((q) => distance(p, q) < 0.05)) return say("This is the same place as before. Press another one.", true);
    const points = [...stage.points, p];
    if (["diameter", "radius"].includes(task.kind) && points.length === 3 && !circle(...points)) {
      return say("These three places are nearly on a line. Press a third one farther round the circle.", true);
    }
    if (points.length < task.need) {
      stage.set({ points });
      return hint();
    }
    const all = asInFile(task.kind, points);
    stage.set({ points: all, tool: false });
    endGuide();
    $("view").classList.remove("set");
    showStop(false);
    say(task.grips ? "Drag a square to move an end." : "Marked.");
    return task.full(all);
  },
  // `from`: the points as they were when the drag began. All stay on the page of the work, and a circle stays a circle.
  move(i, at, from = app.stage.points) {
    const { page } = app.work.drawing;
    const all = regrip(from, app.stage.kind, i, onto(at, page));
    const points = all.map((p) => onto(p, page));
    if (all.some((p, k) => distance(p, points[k]) > 0.02)) return;
    if (points.some((p, k) => points.slice(0, k).some((q) => distance(p, q) < 0.05))) return;
    if (["diameter", "radius"].includes(app.task?.kind) && points.length === 3 && !circle(...points)) return;
    app.stage.set({ points });
    app.task?.moved?.(points);
  },
  back() {
    if (!app.stage.tool || !app.stage.points.length) return;
    app.stage.set({ points: app.stage.points.slice(0, -1) });
    hint();
  },
};

export const needs = (kind) => POINTS[kind];
export const HINTS = {
  length: ["Press one end of the length.", "Press its other end."],
  diameter: ["Press a place on the circle.", "Press a second place on the circle.", "Press a third one. Far apart is best."],
  radius: ["Press one end of the curve.", "Press its middle.", "Press its other end."],
  angle: ["Press one side of the angle, far from its corner.", "Press the corner.", "Press the other side."],
  note: ["Press where the note stands."],
};
export { KINDS };
