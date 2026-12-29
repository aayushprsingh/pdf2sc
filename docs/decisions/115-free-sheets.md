## #115 - Free drawings with their 3D models: a list, and which licences count

**Proposed** with the pull request that adds [free-sheets.json](../../tools/roundtrip/free-sheets.json).

- **Twelve drawings from four sources**, each with a STEP file of the same part: three of our own (MIT), two of NIST (public domain), six of an open keyboard (CC0 1.0), one of an open circuit board (CC BY 4.0).
- **A licence counts when its page says so in words**: public domain, CC0, CC BY, or MIT for our own. A work of the US government only when its page or file says that it is in the public domain.
- **What the sheet says counts too.** A drawing that forbids to copy it, or is marked as confidential, is not taken, also when its repository has a free licence.
- **A list, not the files**, as for the [parts library](8-round-trip.md): at a commit or with a sum, so that everybody has the same bytes. The sheets have names of persons in their title blocks, and this repository holds no personal data. The accounts of the authors are in the list, as CC BY asks.
- **The truth is the model**, measured by SolidCraft: its volume, its box and its holes. The command measures it again in each run. What a comparison of these [does not see](../../tools/roundtrip/README.md#free-drawings-with-their-models) stands beside the command.
- **Not in CI.** CI checks the list and how a result is judged. The run itself needs the sources, and a source that is down must not stop a pull request.
- **No lowest number of right parts**, for the reason in [#4](4-drawings-that-are-not-ours.md): a reader would soon be tuned to these twelve. A wrong part without a mark is the one thing that fails.

**A month and its year are no scale.** The first look showed that `12/2026` in a title block was read as the scale 12:2026. A month from 1 to 12, a slash and a year from 1900 to 2099 is a date now, when nothing else stands in the text. `SCALE 1/2000` stays a scale. `1/2000` without the word is taken for a date: a scale so small is one of maps.

**Looked at and not taken**

| Source | Why not |
|---|---|
| [OpenCellular](https://github.com/Telecominfraproject/OpenCellular), 17 pairs, CC BY 4.0 | The sheets that were opened say `CONFIDENTIAL` or forbid to copy them |
| [PrintNC in Solidworks](https://github.com/bhowiebkr/PrintNC_Solidworks), CC BY 4.0 | Drawn after the design of somebody else, whose licence is not named there |
| [CAD-projects](https://github.com/cwoffenden/CAD-projects), three pairs, CC0 | Slanted pictures without sizes |
| [ddr5-rdimm-heatsink](https://github.com/martona/ddr5-rdimm-heatsink), CC0 | Only the threads have a size |
| [NIST test cases](https://www.nist.gov/el/systems-integration-division-73400/mbe-pmi-validation-and-conformance-testing/download-free-cad) CTC and FTC | Slanted views, as [#4](4-drawings-that-are-not-ours.md) says |
| NIST D2MI 827-9999-904, -907 and -908 | More sheets of the same spacer and heat sink as -905 and -906 |
| Zenodo | It refused our program, so nobody looked there |

**Open.** The issue asks for twenty parts by five people; these are twelve by four.

**Cost to change.** Small: a row in the list.
