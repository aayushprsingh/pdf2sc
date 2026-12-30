# Picture packing, issue 288

Measured against main at `9ba365ba`, using only repository-made sheets. This
changes the original-sheet picture, not reading, sizes, building or the report.
The palette choice is in [decision 288](decisions/288-picture-palette.md).

`cargo test --release --locked -p pdf2sc-importer --lib time_picture_packing -- --ignored --nocapture`
runs the former RGB encoder (including its row allocations) and the new encoder
on the same painted pixels and banner. Painting is outside these times. Each
cell lists three wall times in milliseconds, then their median. PNG byte sizes
were identical across all three runs of each encoder.

| Made-up sheet | Before, ms; median | After, ms; median | PNG bytes before → after |
|---|---|---|---|
| `tests/full/full-14-0-0.pdf` | 238.156, 233.623, 237.809; **237.809** | 127.360, 124.601, 127.274; **127.274** | 454,919 → 225,685 |
| `tests/full/full-6-2-0.pdf` | 212.742, 220.393, 223.924; **220.393** | 113.352, 117.024, 114.558; **114.558** | 296,412 → 142,891 |
| `tests/drawings/15-shop-sheet.pdf` | 62.454, 62.366, 59.935; **62.366** | 33.669, 32.428, 32.692; **32.692** | 118,752 → 59,576 |
| `tests/drawings/09-lying.pdf` | 33.497, 34.248, 34.256; **34.248** | 18.072, 18.106, 18.133; **18.106** | 78,798 → 39,836 |
| `tests/pictures/plate.png` through the scan painter | 29.862, 29.814, 29.880; **29.862** | 16.264, 16.270, 16.270; **16.270** | 55,934 → 27,957 |
| Made-up banner used as a sheet with its own colour | 8.818, 8.651, 8.773; **8.773** | 8.714, 8.812, 8.778; **8.778** | 40,072 → 40,072 |

The full sheets pack about 47–48% faster here and use about half the PNG bytes.
These are packing times, not a claim that the whole importer is three times as
fast. Issue 288's overall one-third-time goal remains open.

Before repairing the encoder, the new gray-palette test failed because the PNG
was RGB. Afterward, the five picture tests pass: decoded gray error at most
1/255, all 256 gray levels, exact coloured pixels, quarter-turn and skew, a scan,
and both banners. Red lettering differs by at most 8/255 per channel, and its
half-coverage letter shapes are identical. Black, white and full red are exact.

The existing ten native sanity tests pass before and after. The native output
comparison uses seven sheets, each with seven form settings: both full sheets,
the shop and lying sheets, and generated `plate/tidy`, `plate/colour`, and
`plate/scan`, seed 0. Of 49 outputs, 42 designs and reports are identical outside
canvas pixels, and seven scan-PDF refusals are identical. Six read-page records
are identical. Only 35 gray canvas encodings change; all part definitions and
parameters stay exact. The native volume assertions pass. This does not replace
measuring the host's built volumes or the whole made-up-sheet score.

Both old and new importer packages built with the repository's checksum-pinned
wasm-tools 1.243.0. SolidCraft CLI 0.77.0 started, but its packaged run stopped at
`plugin precompile`: `could not write plugin compile cache`. No alternative cache
or execution route was tried. Packaged times, PNG sizes, host volumes and the
packaged made-up-sheet score are omitted. SolidCraft's real window, with other
plugins installed, was unavailable; the pictures were not inspected there.
