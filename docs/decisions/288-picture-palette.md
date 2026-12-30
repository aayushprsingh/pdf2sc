# A smaller picture of a sheet without colour

Accepted: [the owner's decision on issue 288](https://github.com/mkinney/pdf2sc/issues/288#issuecomment-8212240572).

The original-sheet picture uses a palette of 240 grays and 16 reds for its marks
when the sheet has no colour. Each gray may move by at most one level of 255.
Black, white and the full red of the marks stay exact. A sheet with any colour
of its own keeps exact RGB pixels. Sizes are read from the drawing itself.

The tests unpack both encodings and compare the pixels. For red lettering the
limit is eight levels per channel; the thresholded letter shapes must agree.
Packing reuses one row buffer for the whole picture.
