# The score of the outline slice

[score.py](score.py) scores slice 9 of [#301](https://github.com/mkinney/pdf2sc/issues/301) by itself: what kind of part is it, and how large outside? It takes the outer body that [plugin/src/body.rs](../../plugin/src/body.rs) works out for each made-up sheet and compares its three lengths with the box of the truth. A sheet gives

- **right:** the box, and nothing to check;
- **marked:** the box, and one length or more says "check this";
- **asked:** a length or the kind is open;
- **wrong, marked** or **wrong:** another box, with or without a mark. **Wrong without a mark has to be 0,** and the script ends with an error when it is not;
- **sure without a truth:** a table for three parts or an assembly, which have no one right box. The body does not know yet that these are no single part.

It also counts how often the body knows the outer size where the builder gives no part, and whether the two ever differ where both are there.

## How to run it

The sheets, their labels and the importer that is told the true texts, views and ties are on the branch `issue-266-steps`. Until that is on `main`:

1. Merge `issue-266-steps` into a copy of this branch.
2. In `plugin/importer/src/steps.rs`, behind the lines that write `out["views"]`, add

   ```rust
   out["body"] = match pdf2sc_plugin::body::body(&read.file) {
       Ok(body) => body.told(),
       Err(why) => json!({"refused": why.rule}),
   };
   ```

3. `cargo build --release --package pdf2sc-importer --example steps`
4. `python3 -I tests/outline/score.py` for the true ties, `--given 0` for what the importer reads itself.

No drawing is kept here: `tests/sheets/make.py` makes each sheet again from its part, style and seed.
