# Three of the missing inventions

<!-- Generated from crates/apm-core/src/strategy by `just strategies`. Edit those files, not this one. -->

This factory needs many things that nobody has. Three of them decide whether it can work at all: a latch that holds blocks
together and lets go when it is told to, a hand that holds a part and leaves it where it belongs, and a way to lay carbon next to
carbon that is already there. For each, this page
lists rival ideas and puts all of them through the same test. In the code, each idea is a few lines behind a trait. If you have a better one, add it, and the test will say how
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

**The table is about joints that are full of bolts.** As the factory is drawn, only one mill in 27 makes slots, so bolts hold a
ninth of a joint at most, and it would bear two fifths of the load. For the strength above, all mills along a face have to
make them. And one bolt that breaks does not show how a crack runs along a whole row.

**Perhaps the best answer is a mix.** Nobody ever takes the smallest blocks apart: a damaged one goes to the oven as a whole.
So the pieces inside them could grow together for good, where they are pressed, and only blocks that arms handle would need
bolts. That would save the smallest and most numerous latches. We have not worked it out.

The other faces of a block need latches, too. While the block is lifted, their heads have to get out of the way. So their
holes have to be longer, and the block has to go up, then to the left, and then away from the last neighbour, by a few
nanometres each. A test checks that these ways are free for all 27 parts, and that a key can reach the rails. We have not
simulated it.

## 2. A hand that lets go

**The test.** A hand has to hold a part of 50 kilograms, more than any other weighs, while a car takes 30 seconds, with a flaw of a
millimetre at the edge of its pads. There, a part tears hardest when it is pushed, for it hangs off the middle: with 1.5
megapascals, by the sums for an elastic arm in all 27 moves (`crates/apm-core/scripts/carry.py`). Then it has to lose the part to the joint where it belongs, although the bolts there are not shut yet: the joint has to be twice as strong as the hand. In
recycling, it is the other way round: there, the hand has to be twice as strong as a joint whose bolts are open.

| Idea | Holds with, at worst | A joint is, at worst | Builds at so many sizes | Takes apart at so many sizes | Doubt |
| --- | --- | --- | --- | --- | --- |
| **Narrow rims**. Shelves, hands and joints hold alike, but each touches more of the part than the one before: a shelf less than a hundredth, a hand two hundredths, a joint a tenth. So a part goes on by itself, without a switch. Pins in its slots keep it from sliding sideways. | 0.0 times what it takes | 2.2 times as strong as the hand | 4 of 17 | 0 of 17 | It only goes one way. A dirty joint would lose its part to the hand. |
| **Strips with charges**. Strips in the hand, 50 nanometres wide, are charged in turn to plus and minus 7.5 volts. Their field pulls at the part across a gap of 10 nanometres, which tiny posts keep open. Without the voltage, little of that is left. | 0.1 times what it takes | 8.3 times as strong as the hand | 0 of 17 | 0 of 17 | Charges that stay behind in the part would go on pulling. It needs wires in every hand, and the smallest blocks are too narrow for two strips. |
| **Bolts, as in the joints**. The hand has the same rails with bolts as a block, and reaches into the slots of the part. A key of its own opens and shuts them. | 2.0 times what it takes | 2.2 times as strong as the hand | 15 of 17 | 15 of 17 | It has to open and shut for every single part, twenty billion times in five years for the smallest hands. No bolt has been opened more than once, and that in a simulation. |
| **A carpet of nanotubes**. Coated nanotubes under tension from a voltage. It holds and lets go in the laboratory, on parts of a few millimetres. | 0.0 times what it takes | 572.0 times as strong as the hand | 0 of 17 | 0 of 17 | Arms would have to move only half as fast, and it is too thick for small hands. |
| **A flat hand**. Clean faces hold each other by the weak attraction between all atoms. | 0.2 times what it takes | 0.3 times as strong as the hand | 0 of 17 | 7 of 17 | It never lets go: the part sticks to the hand more than to its place. |

**Two kinds of hands do for all sizes.** Hands with bolts are strong enough at every size that has room for them, and they alone can
also take a car apart. The two smallest sizes have no room, but there a flaw is small, too, and hands with narrow rims are strong
enough. These need no switch: atoms attract each other wherever clean faces touch, so if each holder touches more of a part than the
one before, the part goes on by itself. Such small parts are never taken apart one by one. A damaged one goes to the oven as a whole.

**The rails of a hand hardly slide.** To open and shut, they go 11 nanometres, for a large part as for a small one. The smallest hands
work the most often. In five years at a car a day, that adds up to some 200 metres, while the feet of arms slide 78 kilometres.

**So the arms can keep the pace of the film.** With 150 kilopascals on the pads on average, and 9 metres a second at most, all 27 moves
fit into 30 seconds, and no part runs into a shelf or into another. The arm bends on the way. Its shoulder goes ahead by as much,
which can be reckoned once for every move and stored. If load, stiffness and mount are known to a hundredth, the hand then still
swings by 0.3 % of its way at worst, or 7 millimetres in the largest chamber. If they are known to a thousandth, it is 0.7.

These are sums, with the same flaw of a millimetre as for the latches. None of these hands has been simulated atom by atom. How
the force of the strips was calculated is in `crates/apm-core/scripts/strips.py`.

## 3. A way to lay carbon

**The test.** Two carbon atoms have to end up next to two others that a tool has laid before, each bonded to its own place
on the diamond, and the tool has to let go. No bond of the diamond below may be lost. First on open ground, and then beside a finished row, for most of a layer is
like that. The first pair of a row is easier or harder, so it is listed as well.

| Idea | Steps per pair | First pair of a row | Next to another pair | Beside a finished row | Chance that the next one goes well, in the hardest of these places | The same without shortcuts | Doubt |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **Every second pair first, beside a covered groove**. The same order. The tool is turned by the right angle, and two atoms of the next groove, which is still empty, keep a hydrogen each while a gap is filled. So the diamond below stays whole. | 5 | 2 of 3, simulated, with fast, approximate quantum mechanics | not tried | 4 of 4, simulated, with fast, approximate quantum mechanics | 83 % | not tried | It takes up to four more steps for each pair, and the drums in the film do not do them yet. |
| **The same, but every second pair first**. The same bare face and the same tool. In each row, every second pair is laid first, and then those in the gaps. So no pair ever has a single neighbour to lean on. This is what the film shows. | 1 | 2 of 3, simulated, with fast, approximate quantum mechanics | not tried | 5 of 8, simulated, with fast, approximate quantum mechanics | 60 % | 5 of 5 laid first, 0 of 5 in the gaps | In the gaps, bonds tear in the diamond below, even when the tool holds the pair at the right angle. And it needs the same good vacuum. |
| **A tool that holds the pair flat**. Two bridges of carbon tie the two germanium atoms of the tool together, so that the pair is the third bridge, and lies in a cage. Pair after pair, on the same bare face. | 1 | not tried | not tried | 2 of 3, simulated, with fast, approximate quantum mechanics | 60 % | not tried | One pair stood up after all, and stayed on the tool. How to make such a tool, and how to load it again, is open. |
| **Pairs on the ridged face, bare**. The face (110) has zigzag rows of carbon with grooves between them. All hydrogen is taken off it once. Then a tool with two germanium atoms lays one pair after another across a groove, which leaves a bare face for the next layer. Only the finished block gets hydrogen again. | 1 | 2 of 3, simulated, with fast, approximate quantum mechanics | 2 of 3, simulated, with fast, approximate quantum mechanics | 1 of 4, simulated, with fast, approximate quantum mechanics | 33 % | not tried | Beside a finished row, half of the pairs lean on their neighbour. And every place of a bare face takes whatever hits it, so the vacuum has to be five times better. |
| **Pairs on the ridged face, covered**. The same face and the same tool, but hydrogen stays on the face, except in the two places where the pair goes. | 3 | 2 of 2, simulated, with fast, approximate quantum mechanics | 0 of 2, simulated, with fast, approximate quantum mechanics | not tried | 25 % | not tried | The second pair of a row bonded to the first one instead of the diamond. |
| **One carbon at a time**. A tool sets down one carbon with two hydrogens. Another takes one of these off, and the next carbon goes there. | 6 | 5 of 5, simulated, with fast, approximate quantum mechanics | 0 of 5, simulated, with fast, approximate quantum mechanics | not tried | 14 % | not tried | The second carbon went to the wrong place every time. |
| **Pairs on the flat face, covered**. Diamond's flat face (111) stays covered with hydrogen. One tool takes hydrogens off where they are in the way, the next lays a pair, and others put hydrogen back. | 5 | 24 of 24, simulated, with a force field | 0 of 41, simulated, with a force field | not tried | 2 % | not tried | Beside a finished row, there is no room for the tool. |

The chance is Laplace's rule: one more success than we saw, out of two more tries. So eight of eight would count for 90 %, and
not for more. It says nothing about how good the method is. A few tries on a computer are a hint which idea deserves the next
month of work, and nothing more.

**The table compares ideas, and flatters them all.** These trials take shortcuts: in the quantum ones, hydrogen is four times
as heavy as it is, friction calms all atoms, and tools move at up to 200 metres a second. The order of the film has also been
tried with light hydrogen, no friction near the pair, and a tool half as fast. There, 5 of 5 pairs that are laid first are
right, but none of 5 in the gaps: they stand up, or bonds tear below them.

**The angle, and two hydrogens.** In those trials, the tool held the pair turned by some 30 degrees against its place in the
crystal. At the right angle, 5 of 5 pairs find their places in the gaps, but one or two bonds open in the diamond below every
time. If two atoms of the next groove keep their hydrogen meanwhile, the diamond stays whole: 4 of 4. What accurate methods say about
the hills on the way is in the [list of gaps](GAPS.md).

**What is hard about it.** On bare ridges, the tool lets go whenever it goes straight up. But on its way, the pair stands up:
its lower atom holds on to both places at once, and mostly it still does so when the tool is gone. Then nothing keeps it from
lying down, and it gains 3.3 electronvolts beside a finished row. But if it leans on a neighbour first, it is stuck. Of ten
pairs that were laid next to the last one and followed to the end, five lie in their places. Three lean on the pair before
them, one is bonded to places that belong to others, and one still stands upright.

**Force does not help.** Pulled sideways, a pair holds on to one place only, and the tool does not let go of it. Pressed down
harder, it does not lie down either. That is a hint and not a result: of six pulls and four presses, only one pull was
followed to its end.

**A warmer mill is not enough.** From where most of them lean, a pair gains 1.3 electronvolts by lying down in its place, but
at least 1.15 are needed to get there. At room temperature, a pair would need weeks, and at 180 °C more than half a second,
while the next drum comes after 9 milliseconds. Only above about 260 °C would it be fast enough. In trials at 180 °C,
beside a finished row, one of three pairs lies down in its place, and two lean on their neighbour. That is no better than at
room temperature.

**Every second pair first.** A pair can only lean on a pair that is already there. So every second pair is laid first, and then
one into each gap between two others. With shortcuts, that works in four of four trials of each step, beside a finished row.
The last row of a tile goes into a trench between two finished ones, and there it works in one of one for each step. Where
the block ends, the last pair of a row has a neighbour on one side only, but no open ridge on the other. There, it works in
two of two. The mill in the film lays its pairs in this order. A tile has six pairs in a row, for an odd number would always
leave one of them with a single neighbour. Nine tools sit side by side on a drum, and a layer takes 36 drums.

**A tool that keeps the pair flat.** Two bridges of carbon can tie the two germanium atoms together, so that the pair is the
third bridge and lies in a cage. By our sums, it would rather lie than stand on this tool, by 0.4 electronvolts, while on the
present one it would rather stand, by 1.1. Beside a finished row, two of three pairs lie down in their places, and the tool
lets go. The third stands up after all, and stays on the tool. How to make such a tool, and how to load it again, is open.

**The trials on covered ridges are provisional.** They use a small piece of diamond, closed with hydrogen at its rim. Some of
these hydrogens are squeezed together in pairs, close to where the carbon lands. The trials on bare ridges do not have this
flaw.

Freitas and Merkle published a whole set of tools in 2008, with 65 reactions calculated one by one. We have not put it
through this test. It would be the obvious next one.
