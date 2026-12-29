// The one line of step 2 that says what is left (#31), by the doubts of judge.js. Original code.

import { doubt } from "./judge.js";
import { isPlace, isRead, mayConfirm, otherPlaces, plural } from "./proposals.js";
import { $, app, say } from "./work.js";

const SAVE = "Next: save.";

export function left({ dimensions, drawing }) {
  const n = dimensions.length;
  if (app.reading?.result.none === "again") return "You have turned the drawing: the page reads it again in a moment.";
  if (!n) return app.result?.sizes?.length ? "No size is marked yet." : "No size was read. Mark the sizes by hand.";
  if (!isRead()) return "";
  const count = (is) => dimensions.filter(is).length;
  const unsure = (d) => Boolean(doubt(d, drawing, app.reading));
  const [look, fit, done] = [count(unsure), count((d) => mayConfirm(d, drawing)), count((d) => d.confirmed)];
  const notes = count((d) => d.kind === "note" && !d.confirmed && !unsure(d));
  const places = otherPlaces().filter(isPlace).length;
  const also = places && `Look at ${plural(places, "place")} below the list, too.`;
  const line = (...list) => [...list, also].filter(Boolean).join(" ");
  if (done === n && !look) return line(n === 1 ? "The one size is confirmed." : `All ${n} are confirmed.`, !also && SAVE);
  if (fit === n) return line(n === 1 ? "1 size read, and it fits. Confirm it with one press." : `All ${n} sizes are read, and they fit. Confirm them with one press.`);
  const kinds = dimensions.some((d) => d.kind === "note") ? ["size or note", "sizes and notes"] : ["size"];
  // Each size of a scan needs a look, so the line says how.
  if (look === n && !done && app.reading?.result.scan && !app.reading.moved && dimensions.every((d) => d.read_by.who === "reader")) return line(`${plural(n, ...kinds)} read. Compare ${n === 1 ? "it with its" : "each one with its"} picture.`);
  return line(done ? `${done} of ${n} confirmed.` : `${plural(n, ...kinds)} ${app.reading?.moved || !dimensions.some((d) => d.read_by.who === "reader") ? "in your list" : app.reading?.result.scan ? "read from this scan" : "read"}.`, look && `Look at ${look}.`,
    fit && `${look || done ? "The other " : ""}${fit} ${fit === 1 ? "fits: confirm it" : "fit: confirm them"} with one press.`,
    notes && `Then compare ${plural(notes, "note")} with the drawing.`);
}

// After the last size there is no next one: the page says so, and the button that goes on is in sight (#154). false: something
// is left to look at.
export function goOn(before) {
  const text = left(app.work);
  if (!text.endsWith(SAVE)) return false;
  say(`${before} ${text}`);
  $("to-3").focus({ preventScroll: true });
  $("to-3").scrollIntoView({ block: "nearest" });
  return true;
}
