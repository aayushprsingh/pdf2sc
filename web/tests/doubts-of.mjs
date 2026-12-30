// What the page says about a size (read.js, read-beside.js, read-words.js), as the codes of the doubts in reader/src/sizes/doubt.rs.
// sizes.mjs takes it, so that no doubt of the page is lost in the library. Original code, no packages.

const NEAR = ["Near", "NearBoth", "Crowd"];
// Each: what the page says, and the doubts of the library that say it too. null: it is only told, and asks nothing.
const SAYS = [
  [/^Another dimension line is as near/, ["AsNear"]],
  [/^The number fits this line, but it also stands/, ["OnlyFits"]],
  [/^Another number stands at this line too/, ["Pushed"]],
  [/^On the same line stands another place that is just as long/, ["Twin"]],
  [/^The line leads to a circle, but no Ø or R/, ["NoSign"]],
  [/^No circle shows that the letter n/, ["LetterN"]],
  [/^Two circles lie one inside the other here/, ["OtherCircle"]],
  [/^Not joined to a line/, ["NotJoined"]],
  [/^The number does not fit the length/, ["DoesNotFit"]],
  [/^Something is drawn before this number/, ["OddSign"]],
  [/^A line of the drawing runs through the bar/, ["CrossedBar"]],
  [/^Close to it stands? /, ["MaybeLimits"]],
  [/^Two limits stand here/, ["TwoLimits"]],
  [/^(?:On one side of this number a bracket|Two brackets are drawn|In brackets: only for reference)/, ["Bracket"]],
  [/^It stands in square brackets/, ["SquareBrackets"]],
  [/which is not the same size in another unit\.$/, ["NotTheSame"]],
  [/^The two are the same only when the inches are rounded/, ["Rough"]],
  [/^Beside it stands .* It can be a count/, ["MaybeCount"]],
  [/^The tolerances of the two units are not the same/, ["OtherSays"]],
  [/^So the first number is in/, ["OtherUnit"]],
  [/^This says (?:mm|inch), but the drawing is set to/, ["OtherUnit"]],
  [/^It stands .*, where a number is seldom a size/, ["Where"]],
  [/^It stands among many lines/, ["Where"]],
  [/finds \d+ circles? of this size/, ["Circles"]],
  [/^A tolerance frame stands at it/, ["Frame"]],
  [/^A comment, a stamp or a form field/, ["Comment"]],
  [/^The file hides a text here/, ["Hidden"]],
  [/^A letter of this text cannot be read/, ["Strange"]],
  [/^So many texts stand around it/, ["Crowd"]],
  [/stands a little away from the number, and is taken as its/, ["Taken"]],
  [/stands near it too, so .* is not its only limit/, ["TwoSides"]],
  [/stands near it\. Is this size there \d+ times too/, ["TimesToo", "Crowd", "MoreTexts"]],
  [/^Near it stands /, NEAR],
  [/ stands near it(?:\.|,| too)/, NEAR],
  [/ stands beside it, and as near to another size/, NEAR],
  [/^Beside it stands .* does not know what that means/, NEAR],
  [/^And \d+ more texts stand near it/, ["MoreTexts", "Crowd"]],
  [/^In its text also stands/, ["Left"]],
  [/^Other words stand beside it/, ["Among"]],
  [/^Not read: /, ["Unread"]],
  [/^Typical \(TYP\)/, ["Word(Typical)"]],
  [/^Only a limit \(MAX\)/, ["Word(AtMost)"]],
  [/^Only a limit \(MIN\)/, ["Word(AtLeast)"]],
  [/^Basic size: the exact one/, ["Word(Basic)"]],
  [/^Equally spaced/, ["Word(Spaced)"]],
  [/^Of a bolt circle/, ["Word(BoltCircle)"]],
  [/^A square/, ["Word(Square)"]],
  [/^Of a ball/, ["Word(Ball)"]],
  [/^A fit stands beside it/, ["Fit"]],
  [/^The signs of a diameter and of a radius/, ["TwoSigns"]],
  [/^It is read as a diameter, because of the word/, ["ByWord"]],
  [/^A whole number at this word/, ["DrillNumber"]],
  [/^A chamfer \(/, ["Chamfer"]],
  [/^It can be a chamfer, or/, ["MaybeChamfer"]],
  [/^A hole for this screw to go through/, ["Clearance"]],
  [/^It is read as \d+ times/, ["TimesOrBy"]],
  [/^How many times is not clear.*pitch of this thread/, ["MaybePitch"]],
  [/^How many times is not/, ["Count"]],
  [/^Other words stand behind its count/, ["BehindCount"]],
  [/^It is read as a thread, but/, ["Range"]],
  [/^A length, a depth or a drill stands behind/, ["Measured"]],
  [/^The tolerance .* is not read/, ["Tolerance"]],
  [/^More than one tolerance/, ["MoreTolerances"]],
  [/^Only one limit is written/, ["OneLimit"], /^Only one limit is written/],
  [/^The page does not know whether .* belongs to the hole or to its depth/, ["HoleOrDepth"]],
  [/can mean two numbers|not written as|is no number|cannot have 0 below|more than 0|too large|is one or more|without the 0|can be a fraction|no angle|Minutes and seconds|last part of an angle|Type the angle/i, ["NoValue"]],
  [/^In brackets or marked REF: only for reference/, null],
  [/^Beside it stands the same size in /, null],
  [/^The file has the letter n before this number/, null, /^The file has the letter n/],
  [/^Basic size \(in a box\)/, null],
  [/^Of a counter/, null],
  [/^TYP: it counts for all places/, null, /^TYP: it counts for all places/],
  [/^It fits the scale /, null, /^It fits the scale /],
  [/^A depth \(↧\) with a dimension line of its own/, null, /^A depth \(↧\) with/],
];

// The doubts of the page that the library does not have for the same size; also what is not known here, so that a new sentence of the page is
// looked at. `told`: what the library says without asking.
export function lost(hints, codes, told = []) {
  const out = [];
  for (const hint of hints) {
    const says = SAYS.find(([test]) => test.test(hint));
    if (!says) {
      out.push(`says nothing like: ${hint}`);
      continue;
    }
    const [, list, own] = says;
    const has = list?.some((code) => codes.includes(code)) || Boolean(own && told.some((t) => own.test(t)));
    if ((list || own) && !has) out.push(`does not say ${list?.[0] ?? hint.slice(0, 20)}`);
  }
  return [...new Set(out)];
}
