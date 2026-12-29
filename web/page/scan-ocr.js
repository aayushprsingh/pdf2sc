// The text recognition for scans (#6): the core of tesseract.js (Apache-2.0, https://github.com/naptha/tesseract.js-core),
// called here without its wrapper, which would load its parts from another site. Its words lists are switched off: they
// would make a word out of a number. Written from the documentation and the open source of tesseract.js. Original code.

// `make`: the function that starts the core; `wasm` and `language`: bytes. Returns recognize(picture) ->
// [{text, confidence, x0, x1}], one for each letter in one row, from left to right.
export async function startOcr(make, wasm, language) {
  const core = await make({ wasmBinary: wasm, print() {}, printErr() {} });
  core.FS.writeFile("./eng.traineddata", language);
  core.FS.writeFile("/config", ["system", "freq", "punc", "number", "unambig", "bigram"].map((n) => `load_${n}_dawg 0\n`).join(""));
  const api = new core.TessBaseAPI();
  if (api.Init(null, "eng", 1, "/config") !== 0) throw new Error("the text recognition does not start");
  api.SetVariable("tessedit_pageseg_mode", "7"); // one row of text
  const recognize = ({ w, h, g }) => {
    const head = new TextEncoder().encode(`P5\n${w} ${h}\n255\n`);
    const file = new Uint8Array(head.length + g.length);
    file.set(head);
    file.set(g, head.length);
    core.FS.writeFile("/input", file);
    if (api.SetImageFile(1, 0) === 1) return [];
    api.Recognize(null);
    const { blocks } = JSON.parse(api.GetJSONText());
    return (blocks ?? []).flatMap((b) => b.paragraphs.flatMap((p) => p.lines.flatMap((l) => l.words.flatMap((o) => o.symbols))))
      .map(({ text, confidence, bbox }) => ({ text, confidence, x0: bbox.x0, x1: bbox.x1 })).filter(({ text }) => text.trim());
  };
  // It learns the letters of a sheet as it goes. What it saw in one way of reading must not change the next one.
  recognize.learn = (on) => api.SetVariable("classify_enable_learning", on ? "1" : "0");
  return recognize;
}
