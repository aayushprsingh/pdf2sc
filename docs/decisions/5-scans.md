## #5, #6 - The page reads printed scans, and marks every size from them

For a clean picture that a program painted, such as a screenshot, [#163](163-pictures.md) changes three of these: which way is up, the mark at a size in two units that its line settles, and the scale.

**Decided.**
- **Own code for lines, circles and arrow heads.** The page straightens the sheet, thins the ink and finds the rest in small modules (`web/page/scan*.js`). They give the reader of CAD PDFs the same plain data as a PDF does, so a number finds its line by the same rules ([reading.md](../reading.md)).
- **Tesseract for the letters**, as `tesseract.js-core` 7.0.0 with its English data: three files, checked by SHA-512, that the build brings into the page. Its wrapper `tesseract.js` is not taken: by default it loads these parts from another site.
- **Which way is up needs a proof.** The page reads the rows of letters both ways round. Only one counts: whole words from a list of words of drawings, in the direction in which most letters and digits stand, and only when more than half of the digits of the numbers stand that way too: a drawing on its side can have a level title. Digits that have only one way up (3, 4, 7) and lengths that agree with each other were taken as proofs too, until a sheet of numbers was read lying on its side: they say which way round the rows of one direction stand, not which direction is level. Now they only choose what the question shows first. Without the proof, or when two signs contradict each other, the page asks the person with a picture, before it shows any size. So each sheet without words is asked. A drawing number or a date in a cell of its own is no size ([#81](https://github.com/mkinney/pdf2sc/issues/81)): when numbers stand in both directions, those at the dimension lines have to agree with the words too.
- **Fractions** ([#83](https://github.com/mkinney/pdf2sc/issues/83)). The space in `1 3/8` is often lost, and no shop drawing writes 13/8 for a length. So `1 3/8` stands first and `13/8` beside it; when the scale is known, the length of the line decides. A sheet that names no unit and has mostly fractions is in inches, and the page says why ([decision 30](30-unit.md)). A single stroke is a 1 only in the gap of a line that has an arrow at both ends, and it is told; without the arrows the page says that a number is missing there.
- **A new reading changes nothing that stands.** A sheet that the person turns is read again. Proposals that nobody has confirmed go at once, also those from a saved work. The unit, the scale and each size that the person has confirmed or marked stay, whatever the new reading says and also when it is stopped. It only adds sizes at other places. Where it reads something else, the page says so and asks, and only the person changes it. The unit is filled in by a new reading only when no reading before gave anything and the list and the scale are empty. The page waits with reading while a form is open or a place is being marked.
- **Light on dark is turned around.** Each line is measured against the lightest pixel beside it, so that grey and colored lines count like white ones. A picture with more than 40 percent ink is refused at once.
- **Its confidence is no evidence.** It was 94 to 96 percent sure of sheets that stood on their head. It was 96 to 99 percent sure of `2000` for `20.00`. So points and signs are recognized by their shape, each digit is compared with drawn ones a second time, and a digit that looks like another one is shown both ways.
- **Always marked.** Each size and note from a scan needs a look of its own. It has a sign on the drawing and one line in the list that say so until a person confirms it, also when it fits its line (`doubt` in [judge.js](../../web/page/judge.js)). Its confidence stays below the 80 percent of "Confirm all that fit", so it is never confirmed together with others. The piece of the scan stands beside the number, upright, taken from the picture as it came.
- **The scale is always asked**, also when title block and lengths say the same. It is one press. The unit is filled in with its reason, as for every drawing ([decision 30](30-unit.md)); one that was read from a scan is marked "please check".
- **The title block and the general tolerance are only offered** ([decision 56](56-general-tolerance.md) is about drawings without one). One wrong digit in a general tolerance would be wrong at each size without its own. So a value that is clear on a CAD PDF is a question here, and what the person takes is saved as given by a person, not as read from the drawing. When the page could not read a scan, it says that it cannot tell, and not that there is none.
- **Holes are counted here too** (`4x Ø9`), as on a CAD PDF, but their radii may be 1.5 pixels apart. So a count that was lost, such as `Ø9` at four equal circles, is asked.
- **What was found and not read is told**: ink close to a number, letters without a reading, lines without a number.
- **It can be stopped.** While a scan is read, a button stops it, and all works by hand.
- **Notices.** The WebAssembly file also holds Leptonica, libpng, libtiff, zlib, libjpeg, libwebp, giflib, OpenLibm and the libraries of its compiler. Their notices are in [web/notices](../../web/notices) and go into `licences.txt`. The package of the language data says MIT, its source says Apache-2.0; both are named.
- **Caps.** 18 million pixels (a larger picture is made smaller), 60 000 pieces of ink, 1200 rows of letters, 120 seconds. After that all works by hand.

**What it can do.** Each row has 143 sizes and notes, from the fifteen test drawings, painted and made worse by [scan-worse.mjs](../../web/tests/scan-worse.mjs). "Doubt": the page gives a reason of its own, besides the mark that each size has.

| Scan | Right | of these with a doubt | Wrong, with a doubt | Wrong, only the mark | Without any mark | Missed | Invented, with a doubt |
|---|---|---|---|---|---|---|---|
| 300 dpi, clean | 132 | 61 | 7 | 0 | 0 | 4 | 3 |
| 150 dpi, clean | 131 | 63 | 6 | 0 | 0 | 6 | 2 |
| 300 dpi, turned by 2 degrees | 132 | 69 | 8 | 0 | 0 | 3 | 2 |
| 300 dpi, grey with noise | 130 | 63 | 7 | 0 | 0 | 6 | 2 |
| 300 dpi, two folds | 121 | 56 | 14 | 0 | 0 | 8 | 2 |
| 300 dpi, turned, grey, two folds | 119 | 59 | 16 | 0 | 0 | 8 | 3 |
| 150 dpi, turned, grey | 125 | 75 | 14 | 0 | 0 | 4 | 5 |
| a screenshot, 110 dpi, pale lines | 124 | 84 | 13 | 0 | 0 | 6 | 9 |
| a photo, a little at an angle | 111 | 82 | 18 | 0 | 0 | 14 | 17 |
| 200 dpi, lying on its right side | 132 | 57 | 7 | 0 | 0 | 4 | 3 |
| 200 dpi, on its head | 132 | 57 | 7 | 0 | 0 | 4 | 3 |
| 200 dpi, lying on its left side | 133 | 64 | 6 | 0 | 0 | 4 | 2 |
| a dark screen, 110 dpi, white on black | 117 | 107 | 16 | 0 | 0 | 10 | 5 |
| a dark screen, 110 dpi, grey and colored lines | 113 | 102 | 18 | 0 | 0 | 12 | 5 |
| US Navy, a pivot (16 sizes) | 6 | 5 | 7 | 0 | 0 | 3 | 8 |
| US Navy, a clevis (16 sizes) | 0 | 0 | 5 | 0 | 0 | 11 | 4 |

Each of the drawings was read the right way up. The page had to ask which way is up for one of the two Navy sheets, for one of the fifteen drawings on each of the two dark screens, and for none of the others.

The eleven real pictures of [tests/public](../../tests/README.md) hold 200 sizes and notes. 47 are read right, none of them on three of the sheets (base, clamp, bench block), 36 wrong with a mark, 117 not at all, and none wrong without a mark. The page asks which way is up for five of them; [public.mjs](../../web/tests/public.mjs) then answers "as it lies". One of the five, the hammer handle, is asked only because most digits of its numbers stand on their side.

**What it cannot do.** The two Navy sheets are lettered by hand and printed small, with letters about 1 mm high. The clevis has fractions with a bar in this size: none was read right. Such sheets are still marked by hand, and the page says so. It does not read handwriting and surface signs, and it does not straighten a photo.

**Tolerance frames** (#111). A frame that stands level is read cell by cell. It is only shown, never used for the part. A cell stands without a `?` only when its symbol is clearly one of the 14, or its letters are read surely and have the form of a tolerance or of a datum; all else has a `?`. So has a frame whose lines go on beside its last cell. In doubt the sizes win, for a lost size is worse than a missed frame: where extension lines touch the part, a chain of sizes closes a white box round each number too. So without a known symbol a row is no frame when nothing stands in its first cell, when that cell reads as letters or a number, or when a side is a dimension line with an arrow. The price: a frame whose unknown sign looks like a letter (⌵ as V) is not shown, and its tolerance can stand in the list as a size, with a mark. A frame that stands askew or on its side is not read.

**The libraries that were tried**, on the first fourteen drawings:

| | Licence, last release | Adds to the page | At 300 dpi | At 150 dpi | Each sheet, 300 dpi |
|---|---|---|---|---|---|
| Own code: lines | - | 0.05 MB | 75 of 75 | 75 of 75 | 0.4 s, all three |
| Own code: circles | - | | 24 of 25, 59 found | 22 of 25, 62 found | |
| OpenCV.js (`@techstark/opencv-js` 5.0.0-release.1): lines | Apache-2.0, June 2026 | 13.3 MB | 73 of 75 | 62 of 75 | 0.9 s, both |
| OpenCV.js: circles | | | 24 of 25, 284 found | 24 of 25, 118 found | |
| Tesseract alone, given the whole sheet | Apache-2.0, December 2025 | 5.9 MB | 80 of 114 numbers, 9 wrong, 25 not found | 79, 10 wrong, 25 not found | 0.4 s |

A line counts when it passes through both ends of a dimension. Own code was made with these drawings in sight, OpenCV was set up in a short time, so the difference in quality says little. The size decided: OpenCV would more than double the page, and arrows, slashes and broken lines would still need code of ours.

**Dropped.**
- `line-segment-detector`: AGPL, not opened.
- `onnxruntime-web` (MIT, November 2026): 150 MB unpacked with all its variants, and it needs a trained model with a licence that allows it. Worth another look for hand lettering.
- Loading the text recognition only when a scan comes: after loading, the page has no right to make a request, and that stays. The price is 5.9 MB more for each first visit.
- A version of Tesseract for browsers without WebAssembly SIMD. There the page says that it could not read the scan.

**Known gaps.** The scans were made by us from our own clean drawings: no real scanner, no real camera, one font. The two Navy sheets are the only real ones, and there it is weak. A count that touches a line (`4X`) is told as "something stands close to this number", not read. [#31](https://github.com/mkinney/pdf2sc/issues/31) wants a scale that nobody sets; here it is still one press, but for [a clean picture](163-pictures.md).

**Cost to change.** `readScan(grey, page, recognize)` in `web/page/scan.js` gives plain data. Another way to find the lines or the letters can take its place.
