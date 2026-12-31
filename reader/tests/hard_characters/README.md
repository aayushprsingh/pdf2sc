# Hard characters

One made-up character with one fault that real scans have, one test each ([#309](https://github.com/mkinney/pdf2sc/issues/309)). `joined::d8` is an 8 that touches the digit beside it. So a repair of the letter reader shows at once which character with which fault it wins, and which it loses.

    cargo test -p pdf2sc-reader --test hard_characters                                      each case against the list
    cargo test -p pdf2sc-reader --test hard_characters -- --ignored --nocapture rates       each fault with many seeds: the table below
    cargo test -p pdf2sc-reader --test hard_characters -- --ignored pictures                paints them into target/hard-characters
    cargo test -p pdf2sc-reader --test hard_characters -- --ignored steady                  is there an answer that hangs on a hair?
    cargo test -p pdf2sc-reader --test hard_characters -- --ignored --nocapture list        what the list has to say today

All is made up: the fonts are those of [tests/charts](../../../tests/charts/FONTS.md), the numbers come by lot from a seed. No picture and no form comes from a drawing of a person.

## The list of known faults

[known.json](known.json) has what fails today: for each fault why, and for each character what the reader says instead. It works as that of [tests/sheets](../../../tests/sheets/README.md): a case that is in the list and is right now turns the test red until its row is taken out, in the same pull request. A case that is not in the list and fails is red too, and so is another answer than the listed one.

"Right" is the right character, with a doubt or without. O and 0, l and 1, a point and a comma count as the same, as only the row can tell them apart.

`judge.rs` asks the net of `scan/net.rs` for one character alone. It does not try how a row is found or cut. A reader with another door has to change only `asked` in that file.

## Are they like the real ones?

The faults were found on 54 private scans and pictures. Of each fault all characters were counted that have it, not only those that failed. Only counts are named here.

| fault | real ones | on pages | real ones read | made-up ones read | the crate `slices/02-letters`: real | made-up |
|---|---|---|---|---|---|---|
| `Joined`: touches its neighbour | 262 | 19 | 11 % | 16 % | 5 % | 4 % |
| `Line`: a line touches it | 19 | 9 | 11 % | 10 % | 11 % | 14 % |
| `Crossed`: a line or an arrow goes through it | 24 | 11 | 17 % | 27 % | 29 % | 16 % |
| `Hand`: lettered by hand | 246 | 2 | 23 % | 23 % | 34 % | 31 % |
| `Fraction`: a small fraction with a slanted bar | 58 | 7 | 29 % | 17 % | 31 % | 3 % |
| `Filled`: its holes are full | 12 | 4 | 33 % | 36 % | 50 % | 18 % |
| `Small`: fewer than 14 pixels | 166 | 4 | 77 % | 76 % | 70 % | 39 % |
| `Broken`: a gap in its strokes | 27 | 7 | 81 % | 85 % | 41 % | 11 % |
| `OldType`: an old typeface | 465 | 4 | 89 % | 91 % | 77 % | 88 % |
| `Point`: a decimal point | 363 | 30 | 91 % | 96 % | 89 % | 96 % |
| `Blurred`: soft and pale | 305 | 23 | 97 % | 97 % | 94 % | 83 % |

- **The net of the picture reader was used to set the ranges** (how thick, how ragged), so that its two columns agree is no proof by itself. When it fails it mostly says nothing, with the real ones as with these.
- **The crate `slices/02-letters` was not used for that.** For seven faults its two columns are within 13 points of each other. For `Fraction`, `Filled`, `Broken` and `Small` the made-up ones are 28 to 32 points harder for it than the real ones: there a gain on these tests says less.
- `Hand` comes from two pages only. The real ones of `Filled`, `Line`, `Crossed` and `Broken` are few: a rate of them can be off by 20 points.
- The counts are of characters that stand alone in their picture. A real character can still be lost by its row when the net would read it.
