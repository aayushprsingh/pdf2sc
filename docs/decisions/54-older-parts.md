# 54: A second part uses the sizes of an older one

**Status:** proposed on the branch that adds this file, for [#54](https://github.com/mkinney/pdf2sc/issues/54).

The plugin finds its parameters again by the mark in their comment. So a second part from the same drawing, or from its changed file, uses the parameters of the first one. A tick that gives one of them another value changes the first part too, and until now nothing said so.

## What is chosen

- **It is said, not prevented.** To change the old part is often what the person wants: the drawing got a new size, and the part follows.
- **Before:** above the table stands which part of the design changes too, with each size as it is and as it will be. When no size gets another value but both parts will share them, it says that a later change changes both.
- **After:** all bodies are measured before and after the sizes are changed, and the result names those whose volume, surface, middle or outside is another one. A part from the same drawing that measures the same is named too, with the advice to look: holes that move apart evenly change none of these numbers.
- **The way to a part of its own is a new design.** The text says it.
- **Quiet otherwise:** nothing is said in a design without bodies, or about parts from other drawings whose sizes are not touched.

## How it knows

SolidCraft does not tell a plugin which body uses a parameter. The name that the plugin gives to a body ends with its drawing, and so does the comment of each parameter. When a body has another name, the text before says only that each part that uses these sizes changes, and the measures afterwards name it. No new right is needed: `inspect.measure` was in use before. A design with more than 500 bodies is not measured, because the reply could be too long for SolidCraft, and the result says so.

## Dropped

- **Parameters of its own for each part.** Two sets with the same mark could not be told apart when the file is opened again, and a change of the drawing would have to be made twice.
- **A question before each build.** The text stands there already, and one Undo takes all of it back.

## Not tried

The clicks in SolidCraft itself. [again.py](../../plugin/ci/again.py) does them in CI.
