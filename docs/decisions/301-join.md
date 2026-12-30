# 301: The new slices are joined into one way, beside the old one

**Status: proposed** on the branch that adds this file. Nothing here is decided by the owner.

The slices of [the split](301-slices.md) were built apart: the reader in five steps, the ties ([314](314-ties-slice.md)), the outline ([301-outline](301-outline.md)), the features and their depth ([317](317-features-slice.md)). This joins them, so that one PDF goes from the page to the part through them ([#301](https://github.com/mkinney/pdf2sc/issues/301)). The code is `plugin/importer/src/join/`.

## One way through

| Slice | What does it here |
|---|---|
| 1 page, 3 texts, 4 statements | the reader, as on `main` |
| 2 letters | not here yet. Its seam is the texts of the reader: when letters are read, they come in as texts |
| 5 views | **as `main` has them**: `build::views` and `page::views_of`. A line is an edge when it belongs to such a view, whatever its pen is |
| 6 places, 7 ties, 8 settle | `pdf2sc-ties`. Its ties are written into the sizes of the reader, so the file of the plugin is made from them |
| 9 outline | `pdf2sc_plugin::body`, on that file |
| 10 features, 10b depth | `pdf2sc-features`, `pdf2sc-depth`, once for each projection that the sheet may have |
| the body for the builder | the features as the steps that the builder writes today, each length a plain number of mm |
| 11 check | **that of `main`**: the part is drawn again in the views of the sheet and compared with their lines and sizes. `join/made.rs` is the one place that slice 11 replaces |
| 12 report | the report of `main`. Each open doubt of each slice is a sentence there, and the design says CHECK |

A projection that nothing names is tried both ways. The check closes the doubt when only one gives the sheet, or both give the same part; else the part keeps the mark.

## The setting

`way = old | new | both`, read from the options of the importer. **`old` is the default, and the form in `plugin.json` does not name the setting**, so a person gets the old way and sees nothing new. SolidCraft hands a plugin only what its form names: to try the other ways in SolidCraft, the form of a test copy names it (`tests/join/in_solidcraft.py`). To put it into the form is a change that a person sees, and waits for a look in the real window.

## Both

The new way runs, and the old one too. Two parts are the same when the same places are inside of both, however the part stands; a mirror image is another part.

| The old way | The new way | What the person gets |
|---|---|---|
| a part | the same part | the part of the old way, as it is |
| a part | another part | the part of the old way, marked: two ways of reading give different parts, with both sizes |
| a part | none | the part of the old way; marked when the outline of the new way says another outer size |
| none | a part | the part of the new way, with its marks and with the reason of the old way |
| none | none | no part, and the reason of the old way |

So nothing that the old way builds is lost, and a part that only one way gives is never without a mark.

## A doubt is handed on

Each slice has its own list of doubts; the join carries them in one list (`join/doubt.rs`) and writes the sentence for those slices that hand on data and no words. What is left out of the part (a countersink, a mouth of a hole without a depth, shapes beside the views) is a mark too, and what the check of `main` takes for granted is said as the old way says it ([201-assumed](201-assumed.md)). A depth that stays open, a length of the outline that no number says and no sure scale measures, and a kind of part that is open stop the way with the question: no part is built around a guess of that kind.

## Limits

No panic: the code has no `unwrap`, and a stop is a value with its slice and its reason. The work of the whole way is bounded: at most 60 000 lines and rounds on a page, a tenth of the ties' own limit of steps, and the limits that each slice has. Inside SolidCraft the limits of the plugin hold as before (30 s, 128 MiB, the fuel of `plugin.json`).

## What it does not do yet

- A turned part whose axis stands upright in its front view: the builder's solid knows a turn around X only.
- The views are those of `main`. Where they take the lines of the sizes into a view (one pen for all), no slice after them can help.
- The part of the new way has plain numbers and no parameters.
- A plate may stand turned by a quarter against the part of the old way: the frame of slice 10 puts x to the right of the front view.

## How it is measured

`tests/join/score.py`, with its [README](../../tests/join/README.md): the three ways side by side on the made-up sheets (right, right and marked, asked, wrong and marked, wrong without a mark), on the drawings of the repository (nothing that the old way builds may be lost in `both`), and on drawings that are not in the repository, of which only counts are written down. The judge of the made-up sheets knows the true bodies and shares no code with the importer.
