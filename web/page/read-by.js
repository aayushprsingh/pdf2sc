// The box over the form of step 2 that says what a program has read (#6): the piece of the picture of a scan, how sure the
// program was, and what else it could be. Original code.

import { fromScan, MEASURED, ofMeasured } from "./judge.js";
import { doubtOf, pieceOf } from "./scan-page.js";
import { $, app } from "./work.js";

// Our own readers are "the page" for a person (#154); a work can also come from another program.
const who = ({ read_by: { name } }) => (name.startsWith("pdf2sc ") ? "The page" : `The program ${name}`);

// What a program has read, how sure it was, and what else it could be. A press on another reading
// gives it to `take`.
export function showDoubt(old, take) {
  const by = old?.read_by.who === "reader" && !old.confirmed;
  $("doubt").hidden = !by;
  if (!by) return;
  const hints = app.reading?.hints.get(old.id) ?? [];
  const sure = old.confidence >= 0.9 ? "quite sure" : old.confidence >= 0.6 ? "fairly sure" : "not sure";
  $("doubt-piece").replaceChildren(...[pieceOf(old.id, true)].filter(Boolean));
  $("doubt-text").textContent = [fromScan(old) ? doubtOf(old) : old.read_by.name === MEASURED ? ofMeasured(old) : `${who(old)} read ${old.text ?? "no number"} here, and is ${sure} (${Math.round(100 * old.confidence)} %).`, ...hints].join(" ");
  $("doubt-others").hidden = !old.other_readings.length;
  $("doubt-buttons").replaceChildren(...old.other_readings.map((text) => {
    const b = document.createElement("button");
    b.type = "button";
    b.textContent = text;
    b.onclick = () => take(text);
    return b;
  }));
}
