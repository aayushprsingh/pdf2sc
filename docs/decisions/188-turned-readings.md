# 188: More than one way to read a turned part

**Status:** proposed in the pull request that adds this file.

The builder of turned parts took one arrangement only: the part lies, the view of its end stands in line beside it, and each diameter has its sign. Many sheets show a pin standing, put the circles where there is room, or lose the sign because of the font. These sheets were asked about a flat plate, or about a length without a place.

**The rule** ([turned_reading.rs](../../plugin/src/build/turned_reading.rs)). First the sheet is read as before. Only when that gives no part, each view without rounds is tried as the one from the side, once lying and once standing. For each way the sheet is redrawn as the builder has it, and goes through all of its rules and through the look at the finished part. So a way is kept only when it explains the outline and the sizes, and a wrong number stops it like any other. A way is tried only when

- there are three views or fewer, and what is above the middle of the side view stands below it once more;
- every other view has nothing but whole circles about one middle, but for holes beside it, and its outside is as wide as the side view is high;
- something says that the part is round: a view with circles, or a diameter with its sign.

**What is taken, and told**

| What | When | What the person sees |
|---|---|---|
| A length is a diameter | Both of its marks lie evenly about the middle, at edges of the side view or at a circle of the end. Never when words stand beside it that the builder does not know: `□12` is read as 12 with the word "square", and stays a question | The first line and a row in the report, and the size says "?? check this:" |
| The circles are the end of the part | They stand anywhere on the sheet | The first line and a row in the report |
| The part stands | The drawing shows it so | Nothing in the importer: [up on the drawing is up in the design](7-build.md). The plugin's own builder still has it lying along X, and says so |

**It counts as one guess** in [one drop, one part](188-asked-in-solidcraft.md#one-drop-one-part), as soon as a diameter without its sign or an end that stands anywhere was taken: the name of the design begins with `CHECK: `, and the first line of the report counts the sizes without a sign and names the end. With "Stop and tell me" each of the two is a question. That a part stands is no guess: the drawing shows it.

**The web page asks first,** as [it does with every such doubt](201-asked.md): "Is this one round part?", with the sizes that have no sign and with the circles that are out of line. No part can be saved before the yes. The yes holds for just these sizes and circles, and the sizes keep their mark. After a no the sheet is read only as before, and its first question comes.

**Two ways that make two parts are a question.** A pin that is as long as it is wide, whose circles line up with nothing, can lie or stand, and its two sizes change places. Then the first question stays. The same holds when no way makes a part.

**A view that is a little out of line** is set in line before any of this, by [its own rule](102-one-part-of-a-sheet.md), and has its own row.

**The size of the whole part** is what comes out of the outline and its sizes. No rule looks for the largest number.

**What can go wrong.** A sheet with the side of one round part and the circles of another one, equally wide, is read as one part. The first line of the report says that the circles are out of line, and the page asks.

**Not covered.** A part that is drawn broken, in this file: [301](301-some-views.md) and [301](301-enlarged-and-broken.md) put it together first. A diameter that no text gives: [measuring it](201-assumed.md) goes by the first way only. A standing part with a hole beside its axis is built lying, and the report says so. A dome or another round in the side view.

**Dropped.** A rule for each arrangement: each would need its own checks. To draw the ways as solids and compare pictures: the builder's own look does that already.

**Cost to change.** Small: one file, no file format.
