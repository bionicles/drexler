# Two inventions that are missing

<!-- Generated from crates/apm-core/src/strategy by `just strategies`. Edit those files, not this one. -->

This factory needs two things that nobody has: a latch that holds blocks together and lets go when it is told to, and a way
to lay carbon next to carbon that is already there. For each, this page lists rival ideas and puts all of them through the
same test. In the code, each idea is a few lines behind a trait. If you have a better one, add it, and the test will say how
it compares.

## 1. A latch

**The test.** The joint has to stop a crack one millimetre wide when the car brakes hard, at 4 megapascals. When
told to open, it must need less force than the arm has that takes the block away. And it has to do both at every size of
block in the factory, from more than a metre down to 30 nanometres.

| Idea | Stops the crack with, at worst | Opens with, at worst | Sizes passed | Doubt |
| --- | --- | --- | --- | --- |
| **Clean faces**. Flat faces with hydrogen on them touch, and hold by the weak attraction between all atoms. | 0.14 times what it takes | 0.22 times what it takes | 0 of 17 | One particle of dust keeps a whole joint open. |
| **Pads on stalks**. The face is split into pads on thin stalks, like the foot of a gecko. A crack has to stretch every stalk before its pad lets go. | 0.10 times what it takes | 0.41 times what it takes | 8 of 17 | Long stalks stick to each other, and buckle when the joint is pressed. |
| **Bolts on sliding rails**. Bolts with a head reach through slots into the next block. They hang on rails. When a key pushes the rails by five and a half nanometres, every head stands under a wide hole, and all let go at once. | 1.18 times what it takes | 1.77 times what it takes | 15 of 17 | They reach 6 nanometres deep into each block, too deep for the smallest ones. Every face needs millions of them, all without a flaw. The rails have to move after years at rest. And a crack may run through the hollow block beside the joint. |
| **Faces that grow together**. The hydrogen is taken off both faces just before they meet. Then they bond like one crystal. | 1.27 times what it takes | never | 0 of 17 | It never opens again. The car would be one piece, and recycling would mean the oven. |
| **Faces that grow together in dots**. The hydrogen is taken off a quarter of both faces, in a pattern of dots. To open the joint, an arm tears the dots apart. | 0.65 times what it takes | 0.02 times what it takes | 0 of 17 | Torn dots leave open bonds, which grab whatever comes next. And the tear may leave the joint and run into the block. |
| **Glue of long molecules**. Chains of a hundred carbon atoms bridge the joint, one on each square nanometre. A crack has to stretch a whole chain before it breaks. Each chain has a weak link that ultraviolet light cuts, and diamond lets that light through. | 0.51 times what it takes | 1.77 times what it takes | 0 of 17 | Chains would have to be four times longer, and the layer of glue ten nanometres thick. Every joint needs new glue each time. Light has to reach all of it, but daylight must not. |
| **Charged plates**. Thin plates in both faces carry opposite charges. Without the charge, they let go. | 0.06 times what it takes | 1.77 times what it takes | 0 of 17 | Charge leaks away, and then the car falls apart. |

The bolts were simulated atom by atom (`cargo run --release -p apm-md --example bolt`), as slices of 12 layers. A whole bolt of
41 layers would bear 471 nanonewtons before its neck breaks. To slide, it takes 0.26 nanonewtons for every metre a
second, so a slow one meets next to nothing. Each takes up 55 square nanometres of the joint.

**Perhaps the best answer is a mix.** Nobody ever takes the smallest blocks apart: a damaged one goes to the oven as a whole.
So the pieces inside them could grow together for good, where they are pressed, and only blocks that arms handle would need
bolts. That would save the smallest and most numerous latches. We have not worked it out.

The other faces of a block need latches, too. While the block is lifted, their heads have to get out of the way. So their
holes have to be longer, and the block has to go up, then to the left, and then away from the last neighbour, by a few
nanometres each. A test checks that these ways are free for all 27 parts, and that a key can reach the rails. We have not
simulated it.

## 2. A way to lay carbon

**The test.** Two carbon atoms have to end up next to two others that a tool has laid before, each bonded to its own place
on the diamond, and the tool has to let go. First on open ground, and then beside a finished row, for most of a layer is
like that. The first pair of a row is easier or harder, so it is listed as well.

| Idea | Steps per pair | First pair of a row | Next to another pair | Beside a finished row | Chance that the next one goes well, in the hardest place tried | Doubt |
| --- | --- | --- | --- | --- | --- | --- |
| **The same, but every second pair first**. The same bare face and the same tool. In each row, every second pair is laid first, and then those in the gaps. So no pair ever has a single neighbour to lean on. This is what the film shows. | 1 | 2 of 3, simulated, with fast, approximate quantum mechanics | not tried | 8 of 8, simulated, with fast, approximate quantum mechanics | 90 % | A few trials only, and at the edges of a block, only where rows end. It needs the same good vacuum. |
| **A tool that holds the pair flat**. Two bridges of carbon tie the two germanium atoms of the tool together, so that the pair is the third bridge, and lies in a cage. Pair after pair, on the same bare face. | 1 | not tried | not tried | 2 of 3, simulated, with fast, approximate quantum mechanics | 60 % | One pair stood up after all, and stayed on the tool. How to make such a tool, and how to load it again, is open. |
| **Pairs on the ridged face, bare**. The face (110) has zigzag rows of carbon with grooves between them. All hydrogen is taken off it once. Then a tool with two germanium atoms lays one pair after another across a groove, which leaves a bare face for the next layer. Only the finished block gets hydrogen again. | 1 | 2 of 3, simulated, with fast, approximate quantum mechanics | 2 of 3, simulated, with fast, approximate quantum mechanics | 1 of 4, simulated, with fast, approximate quantum mechanics | 33 % | Beside a finished row, half of the pairs lean on their neighbour. And every place of a bare face takes whatever hits it, so the vacuum has to be five times better. |
| **Pairs on the ridged face, covered**. The same face and the same tool, but hydrogen stays on the face, except in the two places where the pair goes. | 3 | 2 of 2, simulated, with fast, approximate quantum mechanics | 0 of 2, simulated, with fast, approximate quantum mechanics | not tried | 25 % | The second pair of a row bonded to the first one instead of the diamond. |
| **One carbon at a time**. A tool sets down one carbon with two hydrogens. Another takes one of these off, and the next carbon goes there. | 6 | 5 of 5, simulated, with fast, approximate quantum mechanics | 0 of 5, simulated, with fast, approximate quantum mechanics | not tried | 14 % | The second carbon went to the wrong place every time. |
| **Pairs on the flat face, covered**. Diamond's flat face (111) stays covered with hydrogen. One tool takes hydrogens off where they are in the way, the next lays a pair, and others put hydrogen back. | 5 | 24 of 24, simulated, with a force field | 0 of 41, simulated, with a force field | not tried | 2 % | Beside a finished row, there is no room for the tool. |

The chance is Laplace's rule: one more success than we saw, out of two more tries. So eight of eight count for 90 %, and not
for more. It says nothing about how good the method is. A few tries on a computer are a hint which idea deserves the next
month of work, and nothing more.

**What is hard about it.** We began with pair after pair on bare ridges. The tool let go in all eleven trials in which it went straight up. But on
its way, the pair stands up: its lower atom holds on to both places at once, and mostly it still does so when the tool is
gone. Then nothing keeps it from lying down, and it gains 3.3 electronvolts beside a finished row. Five of the ten
that we finished did lie down in their places. For two of them, that was in the final settling without heat, and the one beside a finished row took
half a trillionth of a second more than the trial had lasted, in both of two repeats. One was still upright at the end. Three
leaned on the pair before them and got stuck there, and one bonded to places that belong to others. The eleventh,
beside a finished row, we stopped when the tool was gone. Its pair stood half on a wrong place, so it would hardly have made
the count better.

We also tried to lay the pair down by force. Pulled sideways, it held on to one place only, and in the one such trial that we
finished, the tool did not let go of it. Pressed down harder, no pair lay down either. We stopped the other five pulls and all
four of these before the tool was gone, so they are a hint and not a result.

**A warmer mill is not enough.** From where most of them lean, a pair gains 1.3 electronvolts by lying down in its place, but
at least 1.15 are needed to get there. Our first look at that way went in steps so coarse that it missed the top and showed
0.87. At room temperature, a pair would need weeks, and at 180 °C more than half a second, while the next drum comes after
9 milliseconds. Only above about 260 °C would it be fast enough. We also tried three pairs at 180 °C, beside a finished
row. Two leaned on their neighbour. The third still stood upright when the tool was gone, and lay down in its place within a
fifth of a trillionth of a second. That is no better than at room temperature.

**Another order works better.** A pair can only lean on the pair before it. So we laid every second pair first, and then one
into the gap between two others, all beside a finished row. In all four trials of each step, the pair ended up flat in its
places, and the tool let go. The first ones still stood upright when it left, and lay down within a trillionth of a
second. That makes eight of eight, where the first order got one of four. The last row of a tile goes into a trench between
two finished ones. There, we tried one pair of each kind, and both lay down flat, too. Where the block ends, the last pair of
a row still has a neighbour on one side only, but no open ridge on the other. Two of two ended in their places there, one of
them only in the final settling without heat. It is still few, but the mill in the film now works like that. A tile had nine pairs in a row before, and an odd number always leaves one pair with a single
neighbour. Now it has six, with nine tools side by side on a drum instead of six. The block is as wide as before, and a
layer takes 36 drums, not 54.

**A tool that keeps the pair flat.** Two bridges of carbon can tie the two germanium atoms together, so that the pair is the
third bridge and lies in a cage. By our sums, it would rather lie than stand on this tool, by 0.4 electronvolts, while on the
present one it would rather stand, by 1.1. Beside a finished row, two of three pairs lay down in their places, and the tool
let go. The third stood up after all, and stayed on the tool. How to make such a tool, and how to load it again, is open.

**The trials on covered ridges are provisional.** They use a small piece of diamond, closed with hydrogen at its rim. In that
first set, pairs of these hydrogens were squeezed into one place, some of them close to where the carbon lands. For bare
ridges, all trials have been repeated without that mistake.

Freitas and Merkle published a whole set of tools in 2008, with 65 reactions calculated one by one. We have not put it
through this test. It would be the obvious next one.
