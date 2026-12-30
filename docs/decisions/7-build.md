## #7 - The plugin builds the part

**Proposed** in the pull request that adds this file.

**The file, version 2** ([format.md](../format.md)).
- **What was missing.** Version 1 has the sizes and their places, but not the lines that they stand at. From the marks alone nobody can tell an L from a plate, or a pocket from a window. So the page now writes the lines and arcs, by their kind, and the projection.
- **The lines, not a finished part.** The page does not say what is a view or an edge. That is the builder's work, and it can be made better without new files.
- **Written unless the person says no.** The lines show the shape of the part, so the box for it stands beside the button that saves, and the text there says it. It is on at the start, because without the lines nothing can be built.
- **`words` apart from `name`.** `THRU` is not what a person calls a size. The builder needs the one, the parameter the other.
- **`belongs_to`.** A depth is a note on the drawing. Which hole it belongs to is said by the reader or the person, and never found by the plugin.
- **One file, one drawing.** The lines, the projection, the unit, the scale and the title block of a file are those of the drawing whose hash it has. A work that is used on another drawing, such as the next revision, brings only its list of sizes, and none stays confirmed: else the old part would be built under the name of the new drawing, and the look after building, which compares with the same lines, could not find it.
- Files of version 1 still open, in the page and in the plugin. They have no lines, so they give parameters and no part.

**What is built, and from what.**
- The rules are those of the [test builder](../../tools/roundtrip/README.md#rules-of-the-builder), written again in Rust, because a plugin runs nothing else. On 135 made-up sheets both gave the same verdict ([numbers](../results.md#the-plugin)).
- **Only confirmed sizes.** One size without confirmation, number or place stops the part, and has its name in the message. The scale of the paper is used to find what belongs together, never for a size. **Changed later:** what the drawing leaves out can be [assumed](201-assumed.md), with a mark.
- **Projection.** When the drawing does not name it, both ways are planned. Only when they differ is it a question. The other projection would be another part.
- **The part stands as the front view shows it** ([#153](https://github.com/mkinney/pdf2sc/issues/153)): left to right is X, up is Z, and front to back is Y. So SolidCraft's front view is the drawing's front view. A flat part and a turned one, which have one view, stand in the same way.
- **Lines of another width** inside of a view are taken for leaders and the like, as in the test builder. A drawing of another program could have edges among them, so they are counted and said before anything is built, and named again in the result. Not counted are only the lines of a size itself: its dimension line, an extension line that ends at its mark, its leader, and the arc that goes on from its round. To lie in line with a mark or an edge is not enough.
- **Stricter than the test builder:** a depth that belongs to no hole, a hole deeper than the part is thick, two depths for one hole, `THRU` with a depth, a radius on a turned part, an angle that contradicts the lengths ([more](168-pdf-to-part.md)), a word beside a hole that the plugin does not know (it knows `THRU`, `TYP`, a counterbore and the fit of the hole), a depth that counts other holes than its own. Each is a refusal.
- **A number is taken only with its unit.** A depth in another unit than the drawing (`9 IN DEEP` on a sheet in mm) is refused and never converted, as any other size is: the note or the unit of the drawing can be the wrong one. So is a depth that can mean two (`1,250 DEEP`), and a drawing without a unit. Another unit among the words beside a size takes its tick away. **Changed later** ([decision 301](301-unit-kinds.md)): a length whose text names the other unit is taken when its number is that text, converted; the reader converts, and the plugin checks it. A depth that names its unit is built in it: `9 IN DEEP` is 228.6 mm, and in a part that is thinner it is refused for that.
- **Every place is a formula of the parameters**, such as `total_width - length_2`. So a changed parameter changes the part, also in SolidCraft's own table. When a size follows from others, the part does not go by it, and the panel says so before.

**Before and after.**
- The panel says what will be built and what not, or why nothing can be, as soon as the file is open. The button builds only that.
- After building: one new body, and all bodies from before are still there. A ticked size that gets another value changes each of them that uses it: that is said before and after ([54](54-older-parts.md)). Each view is drawn again by SolidCraft and compared with the lines of the file; each size is looked for at the place of its mark. If anything differs, the run fails. SolidCraft takes back a run that fails, so the design is as it was.
- One run is one step in the undo history: parameters, sketches and features go together.

**Rights.** Twelve more commands (since #57 also `sketch.dimension` and `sketch.dimension_tolerance`), none of them in a command group: sketches, `solid.extrude`, `solid.revolve`, `solid.box`, `timeline.delete`, `inspect.measure`, `component.list` and `drawing.view.snapshot`. `timeline.delete` is used for one thing only: the cut that the plugin itself made for the look at a section.

**Not possible in SolidCraft 0.68.0, and what we do.**
- **No call for several commands at once.** A plugin has 256 calls for one click. Lines that follow each other are one call of `sketch.line`. If the sizes and the part together need more, the person presses Make parameters first. A part that needs more by itself is refused.
- **No section in `drawing.view.snapshot`.** For a part whose sheet has a section, the plugin cuts half of its own part away, takes the view and deletes the cut again.
- **The view is taken from the top of the design.** In a component that is turned there, the plugin builds nothing and says so.
- **64 KiB between two clicks.** A plan with too many lines does not fit. Then the sizes can still be taken, and the panel says why the part cannot be built.
- **No drawing over the scan.** A plugin can show no picture of the drawing. The comparison is by number, line by line.

**Dropped.**
- Sketches with constraints and dimensions of their own. Places as formulas are fixed by themselves, and nothing can jump when a size is changed. Since #57 one place for each size with a tolerance is held by two dimensions ([why](57-tolerances.md)).
- A part that is built although a line is left over, with a warning. A warning is read once, the part is used for years.
- Asking for the missing sizes in the plugin. The web page has the drawing, the plugin does not.

**Known gaps.**
- A plate in one view with its thickness as a word (`t = 5`), pockets, and cones that are given by an angle are refused.
- Many workshop drawings show no hidden lines. A part that has one at a place that no other view shows is refused, after the look and not before ([more](90-what-follows.md)).
- The sheets are all of our own making, in one style.

**Cost to change.** The file: a reader for version 2. The builder: none for others.
