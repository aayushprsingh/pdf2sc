// Which size the part gets when its number is not in the middle of its limits (#57): always the one that is written.
// Original code.

import { generalAt, toleranceOf } from "./general.js";
import { plain, unitSign } from "./values.js";

const SAID = /The part is built with|^Two limits stand here/; // the readers' own words at two limits

// The line below a size in the list; "" when the number is in the middle, or when it has no tolerance. `hints`: what the
// reader says there already.
export function asWritten({ value, unit, tolerance: t, role }, hints = []) {
  if (!t || value === null || role || t.upper === -t.lower || hints.some((h) => SAID.test(h))) return "";
  const [upper, lower] = [t.upper, t.lower].map((n) => `${plain(value + n, 9)}${unitSign(unit)}`);
  const its = `${plain(value, 9)}${unitSign(unit)}`;
  if (t.upper === t.lower) return `The part is built with ${its}, as written, not with its limit ${upper}.`;
  if (t.upper === 0) return `The part is built with ${its}, as written: its upper limit. The lower one is ${lower}.`;
  if (t.lower === 0) return `The part is built with ${its}, as written: its lower limit. The upper one is ${upper}.`;
  const where = t.upper < 0 || t.lower > 0 ? "That is outside of its limits" : "That is not the middle of its limits";
  return `The part is built with ${its}, as written. ${where} ${lower} and ${upper}.`;
}

// What stands below a size about its tolerance: the general one of the drawing, and which size the part gets.
export function below(d, drawing, hints) {
  const tolerance = d.tolerance ?? toleranceOf(d, drawing)?.tolerance;
  return [generalAt(d, drawing), asWritten({ ...d, tolerance }, hints)].filter(Boolean);
}
