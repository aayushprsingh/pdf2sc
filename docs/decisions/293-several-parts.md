# 293: A sheet that shows several parts

**Status:** proposed on the branch that adds this file, for [#293](https://github.com/mkinney/pdf2sc/issues/293).

The lines of parts that are put together can close to one solid. A shaft with two collars has the outline of a turned part with two shoulders, its sizes add up, and what they make looks like the drawing. So the look at the finished part, which finds other faults, cannot find this one. Only the signs around the views say that it is no single part.

## The signs

| Sign | What counts | What does not |
|---|---|---|
| Numbers in circles | two different numbers or more, each with a line that ends at an edge, an arrow or a dot, and most of the circled numbers on the sheet do that | a number beside a size or with its line to one (an inspection plan), a short line into an empty place, numbers that notes begin with |
| A list of parts | a head such as `ITEM` or `POS` with `QTY`, a name or a material beside it, and two numbered rows or more, below or above | a list with one row, and tables of holes, revisions, sizes to inspect or variants |
| `AS LISTED` | the whole text, also after `MATERIAL`, and `SEE PARTS LIST`, `PER BOM` | `AS NOTED`, `SEE NOTE 1` |
| The title | `PUMP ASSEMBLY` in the title block, `EXPLODED VIEW` anywhere | `NEXT ASSEMBLY`, `USED ON`, `BRACKET FOR PUMP ASSEMBLY`: where a single part goes |
| Parts by name | `ITEM 1` and `ITEM 2` as texts of their own outside of tables and the title block | `PART 1 OF 2`, and `DETAIL 1` without how many: that is a view |

## What is chosen

- **Two kinds of sign give no part.** So do two parts by name that say how many of each are needed, as in `ITEM 1 - 1 REQD`. The first line of the report says that the sheet shows several parts and what to do. The signs stand below it. This reason goes before all others, also before a missing unit: in the right unit there would be no single part either.
- **One sign gives the part, and a question.** The first line begins with `Built as one part, but` and names the sign, the name of the design begins with `CHECK:`, and each size says `?? check this:`. All of them, because each can be one of another part.
- **"Stop and tell me" stops at one sign too:** the person wants no guess.
- **"Review first" shows the sizes as before.** It makes no part.
- **The way out when the signs are wrong** is the web page: a person looks at the sizes there and saves them, and the saved file is built without this question. There the person can also type which views belong to one part ([102](102-one-part-of-a-sheet.md)).
- **It is in the Rust reader,** [assembly.rs](../../reader/src/sizes/assembly.rs), so that the web page can use it when it reads with Rust ([163](163-rust-first.md)).

## Why not one sign alone

Numbers in circles are also those of an inspection plan, a list can come from a drawing frame that was filled in for the machine around the part, and `AS LISTED` can point to a list of materials for variants. A sheet with such a sign and one part would be lost, and the person could not say otherwise in SolidCraft.

## What it does not find

Parts beside each other or put together without any of these signs, signs that are drawn as lines or stand in a picture, and a line from a circle that ends inside of a view without an arrow or a dot.

## Dropped

- **To look for several closed outlines.** Views of one part are several closed outlines too.
- **Only to mark, never to refuse.** A wrong solid with many marks still looks finished.
