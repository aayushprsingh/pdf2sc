# 301: A slot with round ends

**Status:** proposed in the pull request that adds this file.

A slot is given by its width and its length over all, by its width and its middles, or by the radius of an end. The builder wanted a radius for each end, and a length that goes to the outermost point of an end belonged to no view, because no line stands there.

**The rule** ([slots.rs](../../plugin/src/build/slots.rs)). Two equal half circles that open towards each other, with the two straight sides between them, are one slot. Then, without a word to the person,

- a length across it from side to side says the radius of both ends: half of it;
- a radius at one end, without a count, is that of the other end too. For two slots it is a question as before, until a count says how many ends it is for;
- a width that counts for as many slots as the view shows equal ones is that of each;
- a length may end where the slot does.

Nothing else can be meant: with another radius the ends would not run smoothly into the sides, and the lines show that they do. When width and radius are both given they have to agree, and so do length and middles, else it is a question. `FULL R` says only what the lines show. Without a width or a number beside it, it is a question.

**What can go wrong.** An end that is meant to be a little flatter than a half circle, by about one degree, is made a half circle. The finished part is compared with all lines of the drawing as before.

**Dropped.** Slots that are bent or lie aslant, and slots in the outline of a turned part.

**Cost to change.** Small: one file, no file format.
