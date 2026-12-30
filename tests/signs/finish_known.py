"""The causes of what is wrong today at the surface sign and its look-alikes (#311), from the code of the reader and from the results. finish.py
puts each fault under its causes in known-finish.json. Original code.
"""

from finish_judge import is_misread

WHY = {
    # The PDF door: the reader in Rust.
    "long-text": "areas.rs takes only a text of at most four digits and points for a finish. Ra 3.2, Rz 25, 63 RMS, N7 and 0.8/Ra 1.6 end as 'a note': no size, but not known as a finish.",
    "hand-sign": "at_check and at_surface (marks.rs) look for two straight lines. A sign drawn by hand is many short ones: it is not known, and its number becomes a size with a mark.",
    "mark-on-neighbour": "at_check (marks.rs) looks far above and beside a number. It finds the sign of another text, and the real size 40 gets the mark 'at a surface sign' (Where).",
    "as-countersink": "sign.rs takes two slanted lines that meet at their foot for a countersink, also when one is much longer or when they are a V. 40 becomes a countersink without a mark.",
    "odd-sign": "sign.rs does not know what is drawn before the number: 40 stays 40, with the mark OddSign.",
    "drawn-beside": "guard.rs marks a number when ink that is no known sign stands beside it on its row (Beside). 40 stays 40, with a mark that it does not need: the sign says nothing about it.",
    "font-says-v": "The table of the font calls the sign v, and sign_shape.rs does not know its shape: a letter v comes out.",
    "font-sign": "The letter is no letter of a size (✓, √) or has no name: 40 keeps its value and gets a mark.",
    "by-shape": "The font calls the countersink v. The reader knows it by its shape and asks, on purpose.",
    "text-beside": "The V or the 7 is read as what it is, and 40 gets a mark because a text stands near it.",
    "drawn-letter": "Nothing in Rust reads a letter, a digit or a countersink that is drawn as lines, when it stands alone or a little away from a number.",
    # The picture door: the letter reader of scans.
    "sign-as-letter": "The text recognition of scans has no way to say 'this is no letter': the sign comes out as a letter or a digit (scan-letters.js).",
    "no-countersink": "The letter reader of scans knows no countersink sign: it says nothing, or another sign.",
    "letters": "A letter or a digit of the text itself is misread, lost or marked; the same happens without a sign (the tests 'no sign').",
}


def why(c, grade, shown, extra):
    """The causes of one fault: mostly one."""
    if c["door"] == "picture":
        if is_misread(c, extra):
            return ["sign-as-letter"]
        return ["no-countersink" if c["sign"] == "countersink" else "letters"]
    if c["part"] == "text":
        found = {"long-text": "(a note)" in shown, "hand-sign": "NotJoined" in shown, "mark-on-neighbour": "Where" in shown}
    elif c["called"] == "v":
        found = {"by-shape": "ByShape" in shown, "font-says-v": bool(extra)}
    elif c["called"]:
        found = {"text-beside": c["sign"] in ("V", "7"), "font-sign": c["sign"] not in ("V", "7")}
    else:
        found = {"as-countersink": "⌵40" in shown, "mark-on-neighbour": "Where" in shown, "odd-sign": "OddSign" in shown, "drawn-beside": "Beside" in shown, "drawn-letter": grade == "none"}
    causes = [cause for cause, is_so in found.items() if is_so]
    if not causes:
        raise ValueError(f"{c['name']}: {shown}: a fault without a known cause; look at it and name one in finish_known.py")
    return causes
