// Step 2 (#2): choose what to mark, set its points, type what the drawing says; the list of all
// dimensions, where a press on a row shows the place. The form's draft becomes a dimension only by a
// press of the person. Original code.

import { beside, FIELDS as MORE, readBeside, showBeside, showDepth, tidyDepths } from "./beside.js";
import { around, distance } from "./geometry.js";
import { below } from "./as-written.js";
import { showGeneral, startGeneral } from "./general.js";
import { goOn, left } from "./left.js";
import { compare, doubt, flags, told } from "./judge.js";
import { moveMark, placed, showMove } from "./move.js";
import { newOffers, showOffer } from "./offer.js";
import { parseTolerance, parseValue, showCount, showTolerance, showValue } from "./values.js";
import { hintsOf, isRead, MOST, parts, showConfirm, showOthers } from "./proposals.js";
import { showDoubt } from "./read-by.js";
import { pieceOf } from "./scan-page.js";
import { showTitle, startTitle } from "./title-block.js";
import { nextId, showViews, viewOf } from "./views.js";
import { $, app, ask, collect, forms, goToView, HINTS, KINDS, mayLeave, needs, say, stopTask } from "./work.js";

const EXAMPLES = { length: "plate length", diameter: "bolt hole", radius: "corner of the plate", angle: "slope of the side" };
const FIELDS = ["value", "note", "about", "name", "tolerance", "count", "in-view", "role", ...MORE];
let draft = null; // {kind, points, old, first}: the dimension in the form; old is the one that is changed

// What the form holds: when it is not what it was opened with (`first`), something would get lost.
const content = () => JSON.stringify([draft.points, $("doubtful").checked, ...FIELDS.map((id) => [$(id).value, $(id).validity.badInput])]);

function typed() {
  if (!draft || content() === draft.first) return "";
  const text = $(draft.kind === "note" ? "note" : "value").value.trim() || $("name").value.trim();
  const what = draft.old ? `your change of dimension ${app.work.dimensions.indexOf(draft.old) + 1}` : `a new ${KINDS[draft.kind].toLowerCase()}`;
  return text ? `${what} (${text.length > 40 ? `${text.slice(0, 40)}...` : text})` : what;
}

function element(tag, className, text) {
  const e = document.createElement(tag);
  e.className = className;
  e.textContent = text;
  return e;
}

function row(d, i) {
  const button = element("button", "row", "");
  button.type = "button";
  button.dataset.id = d.id;
  const found = told(d, app.work.drawing, app.reading);
  button.classList.toggle("open", Boolean(doubt(d, app.work.drawing, app.reading)));
  button.setAttribute("aria-pressed", String(app.stage.chosen === d.id));
  const value = d.kind !== "note" && d.value === null ? "?" : `${showCount(d)} ${showValue(d)} ${showTolerance(d.tolerance)}`.trim();
  button.append(element("span", "n", String(i + 1)), element("span", "v", value));
  button.append(element("span", "k", beside(d) ? `${KINDS[d.kind]}: ${beside(d)}` : KINDS[d.kind]));
  const piece = pieceOf(d.id);
  if (piece) button.append(piece);
  for (const words of below(d, app.work.drawing, hintsOf(d))) button.append(element("span", "k general", words));
  for (const f of found) {
    const line = element("span", `flag ${f.flag}`, "");
    line.append(element("b", "", f.sign), f.text);
    button.append(line);
  }
  for (const hint of hintsOf(d)) {
    const line = element("span", "flag hint", "");
    line.append(element("b", "", "i"), hint);
    button.append(line);
  }
  button.onclick = async () => {
    if (await mayLeave()) choose(app.stage.chosen === d.id ? null : d.id);
  };
  const li = document.createElement("li");
  li.append(button);
  return li;
}

export function showList() {
  const form = $("dimension");
  if ($("list").contains(form)) $("list-title").before(form);
  const groups = parts(app.work.dimensions, app.work.drawing);
  $("list").replaceChildren(...(groups ? groups.flatMap(([title, list]) => [element("li", "group", `${title} (${list.length})`), ...list.map(([d, i]) => row(d, i))]) : app.work.dimensions.map(row)));
  showConfirm();
  $("list-empty").hidden = app.work.dimensions.length > 0;
  if (draft?.old) rowOf(draft.old.id)?.parentElement.append(form);
}

const rowOf = (id) => $("list").querySelector(`[data-id="${CSS.escape(id)}"]`);

// The dimension in the form as it would be saved, or {error, field}. `blank`: without its value.
function read(blank = false) {
  const { kind, points, old } = draft;
  const { unit } = app.work.drawing;
  const d = {
    id: old?.id ?? nextId("d", app.work.dimensions),
    key: old?.key ?? newKey(),
    kind,
    about: null,
    name: $("name").value.trim() || null,
    text: null,
    ...readBeside(kind),
    value: null,
    unit: kind === "angle" ? "degree" : unit,
    tolerance: null,
    count: $("count").valueAsNumber,
    points,
    view: old?.view ?? null,
    read_by: old?.read_by ?? { who: "person", name: null },
    confidence: old?.confidence ?? null,
    doubtful: $("doubtful").checked,
    other_readings: old?.other_readings ?? [],
    corrected_from: null,
    confirmed: true,
  };
  if (!Number.isInteger(d.count) || d.count < 1 || d.count > 10_000) return { error: "How many times must be a whole number, 1 or more.", field: "count" };
  if (kind === "note") {
    Object.assign(d, { about: $("about").value, unit: null, name: old?.name ?? null, text: $("note").value.trim() });
    return d.text ? { d } : { error: "Type what the note says.", field: "note" };
  }
  if (blank) {
    if (points.length || d.name) return { d };
    return { error: "Type what this size is, such as: thickness of the plate.", field: "name" };
  }
  d.text = $("value").value.trim();
  const { value, error } = parseValue(d.text, kind, unit);
  if (error) return { error, field: "value" };
  const { tolerance, error: wrong } = parseTolerance($("tolerance").value, d.unit);
  if (wrong) return { error: wrong, field: "tolerance" };
  return { d: { ...d, value, tolerance, ...($("role").value && { role: $("role").value }) } };
}

// An id is used again after its dimension is deleted, and on another page. This key never is.
export const newKey = () => [...crypto.getRandomValues(new Uint8Array(8))].map((n) => n.toString(16).padStart(2, "0")).join("");

function live() {
  const { kind, points, old } = draft;
  const typed = kind === "note" ? {} : parseValue($("value").value, kind, app.work.drawing.unit);
  const d = { kind, points, text: $("value").value.trim(), value: typed.value ?? null, unit: null, read_by: old?.read_by };
  const { text = "", good = false, bad = false } = compare(d, app.work.drawing) ?? {};
  $("measured").textContent = showOffer(d) ? "" : text;
  $("measured").classList.toggle("good", good);
  $("measured").classList.toggle("bad", bad);
  $("form-error").textContent = "";
}

// Another reading can also be of another kind: R12 for Ø12, Ø.250 for .250. A number that the person has typed goes only after
// a question, and what is typed in the other fields stays.
async function takeReading(text, kind) {
  const typed = $("value").value.trim();
  const read = [draft.old?.text ?? "", text, ...(draft.old?.other_readings ?? [])];
  if (typed && !read.includes(typed) && !(await ask(`Take ${text} instead of what you have typed (${typed})?`, `Take ${text}`))) return undefined;
  const other = /^[Ø⌀]/.test(text) ? "diameter" : /^R/.test(text) ? "radius" : kind;
  const { points, old } = draft;
  if (other !== kind) {
    const { width, height } = app.work.drawing.page;
    const now = kind === "length" && points.length ? around(...points, ([x, y]) => x >= 0 && y >= 0 && x <= width && y <= height) : points;
    if (!now) return say("The marks of this size cannot be used for a circle. Mark it again.", true);
    app.stage.set({ points: now, kind: other });
    app.task = { ...app.task, kind: other };
    const fields = FIELDS.filter((id) => id !== "value").map((id) => [id, $(id).value]);
    const [unsure, open] = [$("doubtful").checked, $("more").open];
    openForm(other, now, old);
    for (const [id, value] of fields) $(id).value = value;
    [$("doubtful").checked, $("more").open] = [unsure, open];
    draft.first = "";
  }
  // The 10 of "10 x 60" is then the other side of a slot, and no longer how many times.
  if (old?.count > 1 && text === String(old.count) && $("count").value === text) {
    $("count").value = 1;
    $("more").open = true;
  }
  $("value").value = text;
  return live();
}

// Sets the points of a size that was read and belongs to no line yet.
function markPlace() {
  const { kind } = draft;
  collect({
    ...pointTask(kind, $("place")),
    full(points) {
      draft.points = points;
      $("place").hidden = true;
      showMove(true);
      live();
    },
  });
  goToView();
}

// A text that was not taken as a size: the person marks it, and its words stand in the field.
let prefill = "";
export async function startOther(text) {
  const kind = /[Ø⌀]|DIA/i.test(text) ? "diameter" : /^\s*(?:\d+\s*[xX×]\s*)?R\s*[\d.,]/.test(text) ? "radius" : text.includes("°") ? "angle" : "length";
  await startTool(document.querySelector(`[data-tool="${kind}"]`));
  prefill = text.slice(0, 80);
}

function openForm(kind, points, old = null) {
  draft = { kind, points, old };
  newOffers();
  const note = kind === "note";
  const absent = !points.length;
  const number = old ? app.work.dimensions.indexOf(old) + 1 : app.work.dimensions.length + 1;
  $("form-title").textContent = absent && !old ? "A size that is not on the drawing" : `${!old ? "" : old.confirmed ? "Change " : note || old.value !== null ? "Is this right? " : ""}${number}. ${KINDS[kind]}`;
  for (const id of ["about-field", "note-field"]) $(id).hidden = !note;
  for (const id of ["name-field", "tolerance-field", "role-field"]) $(id).hidden = note;
  $("value-field").hidden = note;
  $("value-label").textContent = absent ? "Its value, if you know it" : "What does the drawing say?";
  $("value").placeholder = { length: "such as 120 or 3 7/16", diameter: "such as 9 or Ø9", radius: "such as 5 or R5", angle: "such as 45 or 45° 30'" }[kind] ?? "";
  $("value").value = (!note && (old ? old.text : prefill)) || "";
  prefill = "";
  showDoubt(old, (text) => takeReading(text, kind));
  $("place").hidden = !old || note || points.length > 0;
  showMove(!absent);
  $("note").value = (note && old?.text) || "";
  $("about").value = old?.about ?? "thread";
  $("name").value = old?.name ?? "";
  showBeside(kind, old);
  $("name-example").textContent = `(${absent && !old ? "plate thickness" : EXAMPLES[kind]})`;
  $("tolerance").value = showTolerance(old?.tolerance);
  $("count").value = old?.count ?? 1;
  $("role").value = old?.role ?? "";
  // The doubt of a program stands above; here only the person says it.
  $("doubtful").checked = Boolean(old?.doubtful && (old.confirmed || old.read_by.who === "person"));
  $("more").open = Boolean(old && (old.tolerance || old.count > 1 || old.view || old.role));
  showViews(old?.view);
  $("add").textContent = !old ? "Add" : old.confirmed ? "Save the change" : "Yes, this is right";
  $("unreadable").hidden = note || Boolean(old && old.value === null);
  $("unreadable").textContent = absent ? "I do not know it" : "I cannot read it";
  $("delete").hidden = !old;
  $("dimension").hidden = false;
  draft.first = content();
  live();
  if (old) rowOf(old.id)?.parentElement.append($("dimension"));
  else {
    $("list-title").before($("dimension"));
    $(note ? "note" : absent ? "name" : "value").focus();
  }
  $("dimension").scrollIntoView({ block: "nearest" });
}

function closeForm() {
  draft = null;
  prefill = "";
  $("dimension").hidden = true;
  for (const b of document.querySelectorAll("[data-tool]")) b.setAttribute("aria-pressed", "false");
}

const pointTask = (kind, from) => ({
  kind,
  from,
  need: needs(kind),
  hints: HINTS[kind],
  full: (points) => openForm(kind, points),
  moved(points) {
    if (!draft) return;
    draft.points = points;
    live();
  },
  stopped: closeForm,
  stop: "mark",
});

async function startTool(button) {
  const { tool } = button.dataset;
  const on = button.getAttribute("aria-pressed") === "true";
  if (!(await mayLeave())) return undefined;
  $("by-tool").open = true;
  choose(null);
  if (on) return say("Choose what you want to mark.");
  if (app.work.dimensions.length >= MOST) return say(`A work holds at most ${MOST} dimensions. Delete one that you do not need, then mark this one.`, true);
  button.setAttribute("aria-pressed", "true");
  if (tool === "absent") {
    collect({ kind: null, need: 0, hints: [], full() {}, stopped: closeForm });
    say("Say which size is missing. Then you will not forget to find it out.");
    return openForm("length", []);
  }
  collect(pointTask(tool, button));
  return goToView();
}

// Chooses a dimension (or none): its row and its place are shown, and the form has its values.
export function choose(id) {
  stopTask();
  closeForm();
  const d = app.work.dimensions.find((x) => x.id === id);
  app.stage.set({ chosen: d?.id ?? null, spot: app.reading?.places.get(id) ?? null });
  showList();
  if (!d) return;
  collect(d.points.length ? pointTask(d.kind) : null, d.points);
  openForm(d.kind, d.points, d);
  const place = app.reading?.places.get(id);
  app.stage.reveal(d.points.length ? d.points : place ?? []);
  say(d.points.length ? placed(d) : place ? "This number was read here, but belongs to no line yet." : "This size has no place on the drawing.");
  rowOf(id).scrollIntoView({ block: "nearest" });
}

function keep(d) {
  const { old } = draft;
  const list = app.work.dimensions;
  d.view = viewOf($("in-view").value);
  if (old) {
    const first = old.corrected_from ?? { text: old.text, value: old.value };
    // Also a change of only the tolerance or the count is a correction: text and value are then the same.
    const rest = (x) => `${x.count} ${showTolerance(x.tolerance)} ${x.words} ${x.belongs_to} ${x.role ?? ""}`;
    if (d.text !== first.text || d.value !== first.value || rest(d) !== rest(old) || (old.corrected_from?.text === old.text && old.corrected_from?.value === old.value)) d.corrected_from = first;
    list[list.indexOf(old)] = d;
  } else list.push(d);
  tidyDepths(list);
  const number = list.indexOf(d) + 1;
  choose(null);
  const open = flags(d, app.work.drawing).filter((f) => f.flag !== "corrected");
  const did = !old ? "Added" : old.confirmed || d.corrected_from ? "Changed" : "Confirmed";
  const said = [`${did} ${number}: ${KINDS[d.kind]} ${showValue(d)}.`, ...open.slice(0, 1).map((f) => `${f.text}.`)].join(" ");
  if (old && !old.confirmed && openNext(said, () => $("add"))) return undefined;
  say(open.length ? said : `${said} ${(old && left(app.work)) || "Choose the next one."}`);
  const next = old ? rowOf(d.id) : document.querySelector(`[data-tool="${d.points.length ? d.kind : "absent"}"]`);
  return next?.focus({ preventScroll: true });
}

// One by one: the next proposal opens by itself, those that need a look first. false: none is left. After "Confirm all" the
// focus is on its row: a key that is still held down there must not confirm the one that is not sure.
export function openNext(before, focus = (id) => rowOf(id)) {
  const list = app.work.dimensions;
  const rest = parts(list, app.work.drawing)?.flatMap(([, part]) => part.map(([x]) => x)).find((x) => !x.confirmed);
  if (!rest) return goOn(before);
  choose(rest.id);
  say(`${before} Next: ${list.indexOf(rest) + 1}.`);
  focus(rest.id).focus({ preventScroll: true });
  return true;
}

async function submit(blank) {
  // Who types Ø12 at a length says that it is a diameter (#126).
  const said = $("value").value.trim();
  if (!blank && draft.kind === "length" && /^[Ø⌀]\s*[\d.,]/.test(said)) {
    await takeReading(said, draft.kind);
    if (draft?.kind !== "diameter") return undefined;
  }
  const { d, error, field } = read(blank);
  if (d) return keep(d);
  $("form-error").textContent = error;
  if (["tolerance", "count"].includes(field)) $("more").open = true;
  return $(field).focus();
}

// "I cannot read it" keeps the size without a number: a number that is typed there would get lost.
async function giveUp() {
  const lost = [$("value"), $("tolerance")].map((e) => e.value.trim()).filter(Boolean).join(" ");
  if (lost && (content() !== draft.first || $("tolerance").value.trim()) && !(await ask(`This keeps the size without a value. Lose what you have typed (${lost})?`, "Yes, lose it"))) return;
  submit(true);
}

async function remove() {
  const { old } = draft;
  const number = app.work.dimensions.indexOf(old) + 1;
  if (!(await ask(`Delete dimension ${number} (${KINDS[old.kind]} ${showValue(old)})?`, "Delete it"))) return;
  app.work.dimensions.splice(number - 1, 1);
  tidyDepths(app.work.dimensions);
  choose(null);
  say(`Dimension ${number} is deleted. The numbers after it have moved up.`);
  $("title-2").focus({ preventScroll: true });
}

export function showStep2() {
  choose(null);
  // The tools are closed when the page has read sizes: then only what it missed is marked by hand.
  $("by-tool").open = !isRead();
  $("title-2").textContent = `2. ${isRead() ? "Check the sizes" : "Mark the dimensions"}`;
  showOthers();
  showGeneral();
  showTitle();
}

export async function stopMark() {
  if (!(await mayLeave())) return;
  choose(null);
  say("Choose what you want to mark.");
}

export function startMark() {
  forms.push(typed);
  for (const b of document.querySelectorAll("[data-tool]")) b.onclick = () => startTool(b);
  for (const id of ["value", "note"]) $(id).oninput = live;
  $("about").onchange = () => showDepth(draft.kind);
  $("dimension").onsubmit = (e) => {
    e.preventDefault();
    submit(false);
  };
  $("unreadable").onclick = giveUp;
  $("delete").onclick = remove;
  $("place").onclick = markPlace;
  $("move").onclick = (e) => moveMark(!app.stage.moving, e.detail === 0);
  $("cancel").onclick = stopMark;
  $("stop-mark").onclick = stopMark;
  startTitle();
  startGeneral(() => { showList(); showGeneral(); });
}
