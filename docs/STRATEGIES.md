# Three of the missing inventions

<!-- Generated from crates/apm-core/src/strategy by `just strategies`. Edit those files, not this one. -->

A latch must hold a car together in a crash. A hand must let go of a part without pulling the joint apart.
And a tool must lay carbon beside other carbon without disturbing it. Here we compare designs for each job.

## 1. A latch

**The test.** When the front brake takes a blow, the wheels load their mounts but do nothing to stiffen the body.
Near a round hole we estimate 1.48 MPa in the frame and 3.38 MPa in the skin
(`crates/apm-core/scripts/weigh_car.py`). The skin sets the limit. To stop a crack a millimetre deep at an edge,
the joint must take at least 3.86 joules per square metre to tear. Stresses at the mounts are still open.

To open the joint, an arm must support the part and lift one edge without overloading the stem or either link.
The table gives the smallest ratios of strength to load across all sizes. A ratio below one fails.
The latch must also fit inside the block.

| Idea | Crack margin | Opening margin | Sizes passed | What could fail |
| --- | --- | --- | --- | --- |
| **Clean faces**. Flat faces with hydrogen on them touch, and hold by the weak attraction between all atoms. | 0.15 | 0.04 | 0 of 17 | One particle of dust keeps a whole joint open. |
| **Pads on stalks**. The face is split into pads on thin stalks, like the foot of a gecko. A crack has to stretch every stalk before its pad lets go. | 0.11 | under 0.005 | 0 of 17 | Long stalks stick to each other, and buckle when the joint is pressed. |
| **Bolts on sliding rails**. Bolts with a head reach through slots into the next block. They hang on rails. A fork on each tooth of a comb catches a ridge on a rail. The comb pulls the rails to a stop. Short pins drop behind the ridges. To open the joint the pins lift and the comb pushes the rails half a pitch, until every head lines up with a hole. | 1.17 | 0.84 | 15 of 17 | Some of the work of tearing a bolt goes into heat. On small frame blocks the plates alone exceed the weight limit. Even with alternate lips set a layer ahead, a rail can stretch enough to leave the last bolt trapped. The arm test assumes the key has already opened the joint. |
| **Faces that grow together**. Remove hydrogen at matching sites on two crystal faces. Press them together to make new bonds. | 1.35 | never | 0 of 17 | It never opens again. The car would be one piece, and recycling would mean the oven. |
| **Faces that grow together in dots**. The hydrogen is taken off a quarter of both faces, in a pattern of dots. To open the joint, an arm tears the dots apart. | 0.69 | 0.01 | 0 of 17 | Torn dots leave open bonds, which grab whatever comes next. And the tear may leave the joint and run into the block. |
| **Glue of long molecules**. Chains of a hundred carbon atoms bridge the joint, one on each square nanometre. A crack has to stretch a whole chain before it breaks. Each chain has a weak link that ultraviolet light cuts, and diamond lets that light through. | 0.54 | 0.15 | 0 of 17 | The chains do too little work as they stretch. Every joint needs new glue each time. Light has to reach all of it, but daylight must not. |
| **Charged plates**. Thin plates in both faces carry opposite charges. Without the charge, they let go. | 0.05 | 0.84 | 0 of 17 | Charge leaks away, and then the car falls apart. |

**Pulling a bolt.** Two simulated slices broke at the neck. Each had 12 layers of a 41-layer head.
In one pull the drive supplied 609 electronvolts, including drag. Subtract the drag measured before contact
and scale by length. That gives 446 nanonewtons per bolt and 5.29 joules per square metre for a face
covered in bolts. Some of the work could be heat. A crack might also run through the hollow block.

The joint in the film has shorter bolts, for its block is thinner, and bare margins. It takes 4.78 joules per square metre.
That bears about 111% of the stress at the crack, if all the work goes into tearing. The table assumes the longer bolts,
all over the face.

**Sliding a bolt.** At 25 and 50 metres a second a short slice gave mean forces of −0.010 and +0.003 nanonewtons.
Even the stationary control gave −0.038. A full head gave 6.058 nanonewtons at 100.09 metres a second over
one repeat after startup. Continuous lips kept it engaged. We still need to measure the force to unlock it
and the drag at working speed. The comb pulls the rails to lock them, and pushes them to open the joint. With one nanonewton of drag per bolt, a pushed rail
buckles at 3.4 spacings. For 300 bolts it needs less than 1.43 femtonewtons per bolt.

**Perhaps the best answer is a mix.** Nobody ever takes the smallest blocks apart: a damaged one goes to the oven as a whole.
So the pieces inside them could grow together for good, where they are pressed, and only blocks that arms handle would need
bolts. That saves the smallest and most numerous latches. On a small block, plates, bolts and rails take 14% of the volume, and the whole
frame may have only 5%. On groups of nine blocks along each edge, they take 2%. We still need a way to join the blocks inside
for good, a way to move rails that long, and spares for whole groups.

The other faces of a block need latches, too. While the block is lifted, their heads have to get out of the way. So their
holes have to be longer, and the block has to go up, then to the left, and then away from the last neighbour, by a few
nanometres each. A test checks that these ways are free for all 27 parts, and that a key can reach the rails. We have not
simulated it.

## 2. A hand that lets go

**The film is too fast.** Three stages in, a motor piece can weigh 36.2 grams. Five separate moves
would need at least 100 milliseconds in a slot of 43. Even with smooth turns the estimated pull at the edge
of the pad reaches 15 MPa on that path. Across all sizes the design must allow for 55.5 MPa
at 30 seconds per car.

**From stock.** The slowest motor needs a car period of at least 265.4 seconds under our assumptions.
Round up to 300 seconds. Each room gets a third of the time of the room it feeds. The first feeder
now asks the most of the pads, 1.12 MPa. The smallest sleds need thrust throughout the stroke.

**The test.** Allow a flaw at each pad edge up to a millimetre wide or a tenth of the pad width, whichever
is smaller. Count the weight of the load and the twist from carrying it off centre. Lock the receiving joint,
then peel off both pads. To take the car apart, unlock the joint and lift its nearer edge.

For carrying, take the smaller margin of the pads and the arm. It must reach one. Both transfers must reach
two, including the turning load on the stem. A zero for pickup means the pads cannot even support the weight.

| Idea | Carry | Release | Pickup | Builds | Takes apart | What could fail |
| --- | --- | --- | --- | --- | --- | --- |
| **Narrow rims**. Only two percent of each pad touches the part. Pins in its slots keep it from sliding sideways. | 0.05 | 23.14 | 0.00 | 7 of 14 | 0 of 14 | The rims have no switch. A speck of dirt can change which surface holds on. |
| **Strips with charges**. Strips in the hand, 50 nanometres wide, are charged in turn to plus and minus 7.5 volts. Their field pulls at the part across a gap of 10 nanometres, which tiny posts keep open. Without the voltage, little of that is left. | 0.08 | 25.54 | 0.00 | 7 of 14 | 0 of 14 | Charges that stay behind in the part would go on pulling. It needs wires in every hand, and the smallest blocks are too narrow for two strips. |
| **Bolts, as in the joints**. The hand has the same rails with bolts as a block, and reaches into the slots of the part. A key of its own opens and shuts them. | 2.07 | 23.14 | 2.12 | 14 of 14 | 14 of 14 | It has to open and shut for every single part, up to 26 billion times in five years for the smallest hands. No simulation has cycled the latch to failure. |
| **A carpet of nanotubes**. Coated nanotubes under tension from a voltage. It holds and lets go in the laboratory, on parts of a few millimetres. | 0.02 | 26.42 | 0.00 | 0 of 14 | 0 of 14 | It is too weak to hold up the heaviest parts, and too thick for small hands. |
| **A flat hand**. Clean faces hold each other by the weak attraction between all atoms. | 0.32 | 3.71 | 0.00 | 11 of 14 | 0 of 14 | Peeling the hand off may pull the part out of place. |

**The bolted hand passes both ways at all 14 arm stages.** In the garage it takes 1,623 newtons
to carry the part. With the twist, the load on the pads is equivalent to a straight pull of 6,271 newtons.
We estimate they bear 112,234. Peeling off the pads takes 88 newtons. Opening the joint takes
414 newtons and can turn the hand with a moment of 291 newton metres. The smaller stages with
beams and sliding shoes need separate tests.

**Loads by stage.** Stage zero is the garage. In the feeders we allow for a solid motor piece filling the largest cell.
The last column gives the stress in the stem during the move.

| Stage | Seconds per room | Mass limit (kg) | Force (N) | Pull with twist (N) | Pad capacity (N) | Stem (MPa) |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | 300.0 | 153.0 | 1623 | 6271 | 112234 | 5.813 |
| 1 | 100.0 | 26.39 | 322.2 | 4712 | 11758 | 18.13 |
| 2 | 33.33 | 0.9774 | 16.63 | 312.1 | 1082 | 9.984 |
| 3 | 11.11 | 0.03620 | 1.137 | 26.41 | 169.1 | 7.274 |
| 4 | 3.704 | 1.341e-3 | 0.1000 | 2.597 | 32.54 | 6.372 |
| 5 | 1.235 | 4.966e-5 | 0.01014 | 0.2761 | 6.263 | 6.072 |
| 6 | 0.4115 | 1.839e-6 | 1.091e-3 | 0.03022 | 1.205 | 5.972 |
| 7 | 0.1372 | 6.812e-8 | 1.198e-4 | 3.340e-3 | 0.2320 | 5.939 |
| 8 | 0.04572 | 2.523e-9 | 1.327e-5 | 3.705e-4 | 0.04464 | 5.927 |
| 9 | 0.01524 | 9.344e-11 | 1.472e-6 | 4.114e-5 | 8.591e-3 | 5.924 |
| 10 | 5.081e-3 | 3.461e-12 | 1.635e-7 | 4.571e-6 | 1.653e-3 | 5.923 |
| 11 | 1.694e-3 | 1.282e-13 | 1.817e-8 | 5.078e-7 | 3.182e-4 | 5.922 |
| 12 | 5.645e-4 | 4.747e-15 | 2.018e-9 | 5.642e-8 | 6.124e-5 | 5.922 |
| 13 | 1.882e-4 | 1.758e-16 | 2.243e-10 | 6.269e-9 | 1.179e-5 | 5.922 |

Give each arm two tapered links of solid diamond and a narrow tip. The round stem has a radius of 48 mm
in the garage and shrinks with the room. The highest stem stress is 18.1 MPa against 37.5 allowed there.
The paths clear the sampled boxes for the car and six sizes of feeder (`crates/apm-core/scripts/carry.py`).
Real bearings, motors and joints flex. Test the closest passes and the final approach with loaded fixtures.

**Work and wear.** Count every rise in energy, including empty moves. Give no credit for braking or lowering.
In the garage alone, speeding up the moving parts takes about 716 joules per kilogram at film speed and
7.16 at stock speed. Lifting still takes about 28. Across the arm stages we get 158 joules per
kilogram before friction.

Opening and closing moves a rail 11.1 nanometres. The busiest hand takes 9 turns per cycle.
At a car a day for five years the busiest small hand makes 26.2 billion moves. Its rails travel
291 metres. A foot on the floor travels about 77 kilometres.

The pad estimates assume two flat contacts and a crack. No simulation has tested a whole hand atom by atom.
The calculation for charged strips is in `crates/apm-core/scripts/strips.py`.

## 3. A way to lay carbon

**The test.** Two carbon atoms have to end up next to two others that a tool has laid before, each bonded to its own place
on the diamond, and the tool has to let go. No bond of the diamond below may be lost. First on open ground, and then beside a finished row, for most of a layer is
like that. The first pair of a row is easier or harder, so it is listed as well.

| Idea | Steps per pair | First pair of a row | Next to another pair | Beside a finished row | Chance that the next one goes well, in the hardest of these places | The same without shortcuts | Doubt |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **Every second pair first, on a covered face**. The same order, but all of the face keeps its hydrogen, except in the groove that is being filled. So the diamond below stays whole. The tool is turned by the right angle. The new row is covered when it is complete, and not before, for hydrogen on a pair would keep the next one out. This is what the film shows. | 5 | 2 of 3, simulated, with fast, approximate quantum mechanics | not tried | 4 of 4, simulated, with fast, approximate quantum mechanics | 83 % | not tried | It takes four more steps for each pair: two hydrogens have to come off before, and two go on again after. |
| **The same, but every second pair first**. The same bare face and the same tool. In each row, every second pair is laid first, and then those in the gaps. So no pair ever has a single neighbour to lean on. | 1 | 2 of 3, simulated, with fast, approximate quantum mechanics | not tried | 5 of 8, simulated, with fast, approximate quantum mechanics | 60 % | 5 of 5 laid first, 0 of 5 in the gaps | In the gaps, bonds tear in the diamond below, even when the tool holds the pair at the right angle. And it needs the same good vacuum. |
| **A tool that holds the pair flat**. Two bridges of carbon tie the two germanium atoms of the tool together, so that the pair is the third bridge, and lies in a cage. Pair after pair, on the same bare face. | 1 | not tried | not tried | 2 of 3, simulated, with fast, approximate quantum mechanics | 60 % | not tried | One pair stood up after all, and stayed on the tool. How to make such a tool, and how to load it again, is open. |
| **Pairs on the ridged face, bare**. The face (110) has zigzag rows of carbon with grooves between them. All hydrogen is taken off it once. Then a tool with two germanium atoms lays one pair after another across a groove, which leaves a bare face for the next layer. Only the finished block gets hydrogen again. | 1 | 2 of 3, simulated, with fast, approximate quantum mechanics | 2 of 3, simulated, with fast, approximate quantum mechanics | 1 of 4, simulated, with fast, approximate quantum mechanics | 33 % | not tried | Beside a finished row, half of the pairs lean on their neighbour. And every place of a bare face takes whatever hits it, so the vacuum has to be five times better. |
| **Pairs on the ridged face, covered**. The same face and the same tool, but hydrogen stays on the face, except in the two places where the pair goes. | 3 | 2 of 2, simulated, with fast, approximate quantum mechanics | 0 of 2, simulated, with fast, approximate quantum mechanics | not tried | 25 % | not tried | The second pair of a row bonded to the first one instead of the diamond. |
| **One carbon at a time**. A tool sets down one carbon with two hydrogens. Another takes one of these off, and the next carbon goes there. | 6 | 5 of 5, simulated, with fast, approximate quantum mechanics | 0 of 5, simulated, with fast, approximate quantum mechanics | not tried | 14 % | not tried | The second carbon went to the wrong place every time. |
| **Pairs on the flat face, covered**. Diamond's flat face (111) stays covered with hydrogen. One tool takes hydrogens off where they are in the way, the next lays a pair, and others put hydrogen back. | 5 | 24 of 24, simulated, with a force field | 0 of 41, simulated, with a force field | not tried | 2 % | not tried | Beside a finished row, there is no room for the tool. |

To estimate the chance of success we add one success and one failure to the trials in the hardest place.
That gives four successes in four trials a score of five in six. These scores help choose what to try next.
They tell us little about a real mill.

**The shortcuts matter.** In the fast quantum calculations, hydrogen has four times its normal mass.
Friction slows every atom and the tool moves at up to 200 metres a second. We also tried bare diamond
with ordinary hydrogen, no friction near the pair and half the tool speed. All five pairs laid first sat
correctly. All five in the gaps stood up or tore bonds below them.

**The angle and the next groove.** We turned the tool about 30 degrees to line up the pair.
On bare diamond five of five pairs landed, but a bond underneath broke each time. A smaller sample
survived one trial. The table counts four trials with two hydrogens in the next groove. All four kept
the carbon bonds intact. In the last gap of a row a hydrogen moved at the rim in both trials.
With the rim held still and only the working groove bare, both trials succeeded.
See the [trial records](../crates/apm-md/data/trials) and the [list of gaps](GAPS.md).

**A row is covered last.** So all of the face keeps its hydrogen, except in the groove that is being filled. But the pairs of the new row
have to stay bare until it is complete. If those on both sides of a gap have hydrogen already, it reaches into the gap: in a learned force
field, without heat, the next pair then has to be pushed against 3 electronvolts, and still finds no place. Between bare ones, it goes in
and has all four of its bonds.

**What is hard about it.** On bare ridges, the tool lets go whenever it goes straight up. But on its way, the pair stands up:
its lower atom holds on to both places at once, and mostly it still does so when the tool is gone. Then nothing keeps it from
lying down, and it gains 3.3 electronvolts beside a finished row. But if it leans on a neighbour first, it is stuck. Of ten
pairs that were laid next to the last one and followed to the end, five lie in their places. Three lean on the pair before
them, one is bonded to places that belong to others, and one still stands upright.

**Force does not help.** Pulled sideways, a pair holds on to one place only, and the tool does not let go of it. Pressed down
harder, it does not lie down either. That is a hint and not a result: of six pulls and four presses, only one pull was
followed to its end.

**Can heat help a misplaced pair lie down?** A leaning pair would give up 1.3 electronvolts by lying down,
but needs at least 1.15 to start. At one car a day the next drum arrives in 0.85 milliseconds.
Even at 260 °C, only half the pairs would get over a barrier of 1.07 electronvolts in that time.
In three trials at 180 °C beside a finished row, one pair lay down and two leaned on their neighbour.

**Every second pair first.** A pair can only lean on a pair that is already there. So every second pair is laid first, and then
one into each gap between two others. On bare diamond beside a finished row, four of four first pairs
succeed with shortcuts. Only one of four in the gaps leaves the diamond intact.
The last row of a tile goes into a trench between two finished ones, and there it works in one of one for each step. Where
the block ends, the last pair of a row has a neighbour on one side only, but no open ridge on the other. There, it works in
two of two. The mill in the film lays its pairs in this order. A tile has six pairs in a row, for an odd number would always
leave one of them with a single neighbour. Nine tools sit side by side on a drum, and a layer takes 36
such drums, and 162 wheels that clear the grooves and cover the rows.

**A tool that keeps the pair flat.** Two bridges of carbon can tie the two germanium atoms together, so that the pair is the
third bridge and lies in a cage. By our sums, it would rather lie than stand on this tool, by 0.4 electronvolts, while on the
present one it would rather stand, by 1.1. Beside a finished row, two of three pairs lie down in their places, and the tool
lets go. The third stands up after all, and stays on the tool. How to make such a tool, and how to load it again, is open.

**The trials on covered ridges are provisional.** They use a small piece of diamond, closed with hydrogen at its rim. Some of
these hydrogens are squeezed together in pairs, close to where the carbon lands. The trials on bare ridges do not have this
flaw.

Freitas and Merkle published a whole set of tools in 2008, with 65 reactions calculated one by one. We have not put it
through this test. It would be the obvious next one.
