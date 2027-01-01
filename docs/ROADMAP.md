# What would it take?

<!-- Generated from crates/apm-core/src/programme by `just roadmap`. Edit those files, not this one. -->

Nobody can say what this factory would cost. Too much of it is unknown. But one can say what to find out first, what
that costs, and when to stop. This page does. The app has the same plan under “What would it take?”, where you can change
the budget and try out results.

## In short

- **All 24 experiments cost $5.7 million to $20 million** and take about 5 years. None of them needs a factory.
- **What the tests might show.** We estimate that about 11 of the 25 requirements will be met.
  A poor result may point to a different design. For some failures we know no way forward.

| Budget | Experiments | Months | Uncertainty cleared up | Chance to find something that has to change | Chance to find something that we know no way round |
| --- | --- | --- | --- | --- | --- |
| $30,000 | 3 | 2 | 7 % | 97 % | 9 % |
| $100,000 | 5 | 5 | 12 % | over 99 % | 9 % |
| $300,000 | 7 | 12 | 22 % | over 99 % | 19 % |
| $1.0 million | 15 | 12 | 32 % | over 99 % | 26 % |
| $3.0 million | 21 | 26 | 38 % | over 99 % | 79 % |
| $10 million | 23 | 40 | 49 % | over 99 % | 85 % |

“Uncertainty cleared up” estimates how much the tests will tell us about meeting the requirements. We give
more weight to questions that could end the project.

## What to pay for, in this order

We put the tests that tell us most per dollar first. Independent tests can run together. Prices are estimates.
“Bad news” means that the experiment points to a problem. A test can also be inconclusive. The next table
asks a different question. How likely is the design to meet each requirement?

| | Experiment | Price | Months from now | Chance of bad news | Spent by then |
| --- | --- | --- | --- | --- | --- |
| 1 | **Compute how joints tear, at every size**. Model blocks from 3 nanometres to a metre across. Compare flat faces, ridges, hooks and latches. Leave some patches unbonded. | $5,000 to $40,000 | 0 to 2 | 9 % | $14,000 |
| 2 | **Compute how acetylene gets on to the tool**. Calculate a path with a pocket that opens as the tool presses. Track where the pocket loses its grip, the work done by the drive and what happens if a second molecule arrives. The path for a free molecule is only a starting point. | $3,000 to $20,000 | 0 to 2 | 73 % | $22,000 |
| 3 | **Design a pocket that fills and a seam that holds**. Follow one molecule from the gas to the tool, atom by atom. Include the usual impurities, the moving lid, and the time for which the pocket stays uncovered. | $20,000 to $80,000 | 0 to 5 | 69 % | $62,000 |
| 4 | **Compute how stiff the tool is**. Use quantum chemistry to calculate how far each tool bends sideways on its drum. Then try stiffer hydrogen tools held by two or three bonds. The ridge that places carbon pairs passed this calculation. | $2,000 to $12,000 | 0 to 1 | 90 % | $67,000 |
| 5 | **Drop keyed parts into place**. Have a fast machine place millimetre-sized silicon blocks with matching grooves a thousand times. Then stack them ten high. | $30,000 to $110,000 | 0 to 6 | 41 % | $120,000 |
| 6 | **Design the controller of the smallest arm**. Design the smallest circuit that can guide an arm. Estimate its size and power use with and without feedback. | $10,000 to $50,000 | 0 to 3 | 59 % | $150,000 |
| 7 | **Slide for a thousand kilometres**. Run twenty graphite and diamond sliders side by side on a turntable in vacuum at up to 10 metres a second. Measure how far each travels before it fails. | $80,000 to $280,000 | 0 to 12 | 34 % | $300,000 |
| 8 | **Send heat through a stack of parts**. Stack thin membranes and heat one side with a laser. Measure the temperature rise. | $30,000 to $100,000 | 0 to 6 | 44 % | $350,000 |
| 9 | **Calculate how fast a tool loses excess energy**. Calculate the excited state with quantum chemistry. Then simulate tools approaching a surface at 80 to 300 kelvin. | $20,000 to $80,000 | 0 to 5 | 23 % | $390,000 |
| 10 | **Age diamond with gamma rays**. Expose powder, flat surfaces and small resonators to millions of years of natural radiation in a day. Count the resulting defects. | $40,000 to $170,000 | 0 to 6 | 3 % | $470,000 |
| 11 | **Tear joints with latches**. Etch ridges, hooks and dovetails into silicon chips, press them together and split them with a blade. | $50,000 to $200,000 | 2 to 11 | 13 % | $570,000 |
| 12 | **Count the joints that dirt spoils**. Close and open wafers hundreds of times in a sealed chamber, first empty, then with something rubbing beside them. | $50,000 to $180,000 | 0 to 8 | 69 % | $670,000 |
| 13 | **Measure how full the best acetylene trap gets**. Count empty pockets after 100 ns at 0.6 bar and 75 °C, and again when they reach the tool. Test stronger pockets with the tool opening them. | $25,000 to $100,000 | 0 to 6 | 68 % | $720,000 |
| 14 | **Load and empty a germanium crystal, again and again**. Put hydrogen on clean germanium in vacuum. Heat the sheet to 550 °C and pump the gas away at one pascal. Count cycles and hours at temperature. Use a scanning tunnelling microscope to find single atoms and pairs left behind, and steps that move on the surface. | $60,000 to $250,000 | 0 to 6 | 41 % | $840,000 |
| 15 | **Test a motor with gaps of 50 nanometres**. Measure thrust over a whole tooth spacing as the voltage switches on and off. Measure the spark limit in vacuum and compare one active face with two opposed drives. | $60,000 to $220,000 | 0 to 11 | 39 % | $960,000 |
| 16 | **Compute one whole layer of diamond, step by step**. Model every reaction from acetylene to a finished layer, including unwanted reactions and tool recovery. Single placements can work beside a finished row, but on small pieces the last two bonds close far too slowly. In slabs without edges they look fast enough. Lay a whole row in such a slab first, without any help. We still need a reliable way to finish the edges. Ask a second group to repeat the work independently. | $300,000 to $1.5 million | 2 to 14 | 75 % | $1.6 million |
| 17 | **Simulate mistakes that happen once in a billion times**. Train a fast model on the layer's reactions, then sample rare events with it at the speed of a real machine. | $80,000 to $300,000 | 14 to 26 | 55 % | $1.8 million |
| 18 | **Place carbon on silicon in a second laboratory**. Make 100 attempts in a row at sites chosen in advance. Ask independent observers to score them. At least 80 must succeed. Then try thousands more with deliberate aiming errors. | $900,000 to $3.0 million | 0 to 17 | 85 % | $3.4 million |
| 19 | **Measure whether gas creeps through a flat contact**. Press a flat lid onto tiny wells. Look for a bulge in the thin membrane above each well as gas leaks in. | $150,000 to $500,000 | 5 to 20 | 12 % | $3.7 million |
| 20 | **Build one working chamber the size of a matchbox**. Run four arms through 100,000 assemblies of 27 silicon parts. Aim for 55 assemblies a second. Test pickup, braking and release under load. | $180,000 to $600,000 | 6 to 23 | 60 % | $4.0 million |
| 21 | **Take single hydrogen atoms off diamond**. Test 100 sites chosen in advance on three samples at 77 kelvin or below. At least 90 have to lose just one atom. The first hurdle is a surface that is flat and clean enough to see atoms on. | $1.5 million to $5.0 million | 17 to 40 | 23 % | $6.8 million |
| 22 | **Put carbon on diamond with a tool**. Choose 100 sites in advance. In each of two laboratories, at least 72 sites must retain a pair of carbon atoms. | $2.0 million to $7.0 million | 40 to 66 | 75 % | $11 million |
| 23 | **Split two flat faces with a blade**. Try silicon first, then polished diamond with hydrogen on its surface. The length of the crack says how strongly the faces hold. | $60,000 to $220,000 | 0 to 9 | under 1 % | $11 million |
| 24 | **Test grips that let go**. Repeatedly pull grippers off silicon and diamond in a vacuum. Compare charged strips with sliding hooks a hundred times the size of our bolts. | $60,000 to $200,000 | 0 to 8 | 70 % | $11 million |

**When to stop.** If nobody else can place carbon on silicon, stop everything that builds on it until it is clear why. If
fewer than 30 of 100 hydrogen atoms come off diamond after two years, leave diamond. If fewer than 20 of 100 places on
diamond take carbon, with two different tools, this design has no basis. Then end it.

**Tests left out of this plan**


## What we don't know

We expect about one answer in ten to fall outside the ranges below. The frame joint and the single motor
are component tests. The [engineering plan](ENGINEERING.md) asks what the whole car needs, including the
skin, the weight of the arms and the motion of each sled.

| Question | Our belief today | The design needs | Chance that it holds | At stake |
| --- | --- | --- | --- | --- |
| Can another laboratory place carbon on silicon, too? | open. One group, several papers, one of them peer-reviewed. The chance is our judgement. | yes | 75 % | Everything. All that is known about placing carbon with a tool comes from one company. If others cannot repeat it, there is nothing to build on. |
| Can a tool take a chosen hydrogen atom off diamond? | open. Done on silicon at 4 K. On diamond, single hydrogens have been removed with the current of a microscope (Bobrov et al., 2003), but nobody has reported how often it hits the chosen one. A British group spent ten months on diamond, got no more than a few poor images, and went on with silicon. | yes | 60 % | Everything. Diamond is then the wrong material to build with. |
| Can a tool put carbon on diamond, where we choose? | open. Only computed so far, as far as we know. The chance holds if hydrogen can be taken off. | yes | 55 % | Everything. Diamond is then the wrong material to build with. |
| How much higher is the energy barrier for the easiest unwanted reaction? | 0.33 eV (from 0.15 to 0.6). The one complete set of tools on paper asks for 0.40 eV and lists several reactions with less. The closest relative of our own step has 0.33 eV. | at least 0.537 eV | 10 % | Everything. More than half of the blocks from the mill have a flaw. At 80 kelvin, 0.12 eV would do. Cooling then takes about eight watts of electricity for each watt of heat. |
| How stiff is the tip of the tool? | 6 N/m (from 4 to 10). In approximate quantum chemistry the carbon tool reaches 11 N/m in its softest direction, even on a larger support. A thin hydrogen tool reaches only 7.3 N/m in molecular dynamics. The softest tool sets the limit. | at least 10.84 N/m | 3 % | A redesign. Heat makes the tip miss its target too often unless the reaction tolerates a larger error. Two bonds could make the tool stiffer. |
| How far can the tip miss its target and still work? | 0.5 Å (from 0.3 to 1). What counts is this together with the stiffness: a tool half as stiff has to be allowed to be off by 1.4 times as much. Computed for a related tool: 0.5 to 1.0 for a lone pair of atoms, 0.3 between two others. | at least 1.26 Å | under 1 % | A redesign. Even the stiffest tool of this kind misses too often in a warm mill. We would need extra bonds, guides or cooling. |
| How often is a tool too excited to react? | 1 × 10⁻⁷ per step (from 1 × 10⁻¹² to 8 × 10⁻⁴). Up to 0.08 % of these tools are in an excited state at room temperature. Nobody has computed how fast they leave it. | at most 1.7 × 10⁻⁸ per step | 39 % | Speed or cost. Tools must shed energy at each atom. That could cut the rate from ten million steps a second to ten thousand. |
| In how many steps for each pair of carbon atoms can a mistake spoil the block? | 13 steps (from 9 to 28). Our recipe has 28 steps for each pair, and 13 of them can spoil the block. The others happen at the crystals, where a taker that fails can try again, or when it is pulled off its germanium. If those counted as well, it would be 28. No tool has done all of them yet. | at most 13 steps | 50 % | A redesign. Each step adds its own mistakes, so more than half of the blocks have a flaw, even with the best steps on paper. Smaller blocks from the mill would help. |
| How high is the barrier with the pocket opening and the tool pressing at one nanonewton? | 0.77 eV (from 0.25 to 1.3). The sampled path for a free molecule gives 0.248 eV under load. If opening costs anywhere from zero to the proposed 1.05 eV grip before the peak, the sum spans 0.25 to 1.30 eV. The joint path is unknown. | at most 0.417 eV | 13 % | A redesign. The mill needs another feedstock, or a detour to prepare it. |
| How often does a pocket come round empty? | 0.008 per turn (from 4.8 × 10⁻⁹ to 0.05). At 75 degrees and 0.6 bar, with 100 ns to fill and every hit sticking, a 0.62 eV pocket misses eight in a thousand. A proposed 1.05 eV pocket misses five in a billion. The upper tail allows for bouncing. | at most 2.2 × 10⁻⁷ per turn | 11 % | A redesign. A missing molecule is a flaw in the block. The roller offers one pocket per tool. |
| How often does a stray molecule get past a roller? | 2 × 10⁻⁸ per pair (from 3 × 10⁻¹⁴ to 0.01). Our sum for the slit beside a roller, for each pair of carbon atoms laid. Counting two 28 nm seals per roller, including the ends, open gaps of half a nanometre pass about thirteen million per pair at mean output. If molecules have to squeeze in, it depends on how hard that is: here, 0.6 to 1.4 eV. That goes with 0.36 nanometres between the hydrogens of both faces, give or take 0.02. Nobody has measured it. | at most 2.2 × 10⁻⁷ per pair | 63 % | A redesign. Every stray molecule leaves a flaw. The walls have to fit the rollers more closely, or the mill needs pumped rooms between the gas and the blocks. |
| How much heat do the mills and their equipment give off per kilogram of carbon? | 80 MJ/kg (from 20 to 160). Chemistry sets a floor of 9. The steps of our recipe add up to 169 if no work is recovered. | at most 177 MJ/kg | 97 % | Speed or cost. At a car a day the hottest mills would exceed the 72 °C operating limit. Slow them down or add mills. |
| How much energy per unit area does it take to tear a latched joint? | 3 J/m² (from 0.2 to 100). The component test covers the frame. Bare faces give 0.09, solid diamond about 24 and a hollow block about 7. The car’s skin sets a higher requirement in the engineering plan. | at least 1.5 J/m² | 66 % | Everything. A sudden stop could crack the car wherever a millimetre of the joint failed to bond. |
| How strongly do two clean, flat diamond faces hold each other? | 0.07 J/m² (from 0.01 to 0.25). 0.09 by theory, 0.14 to 0.27 simulated, 0.004 to 0.06 measured on faces that were not quite flat. | at least 0.004 J/m² | over 99 % | A redesign. Not even everyday loads hold, if a spot of a tenth of a millimetre has not bonded. Every joint then needs latches from the start. |
| How many particles land on a square metre of joint? | 100 per m² (from 0.3 to 3,000). 100 to 1,000 in the best clean rooms. A sealed chamber could do far better, and one with rubbing parts worse. | at most 1 per m² | 9 % | A redesign. Nearly every large joint has a spot that did not bond. Joints have to bear that, or be opened and closed again. |
| How accurately can a millimetre-sized part settle into place? | 3 × 10⁻⁷ m (from 1 × 10⁻⁸ to 2 × 10⁻⁶). 0.4 to 1 micron with silicon keys, placed slowly by hand. | at most 2 × 10⁻⁷ m | 42 % | A redesign. The step between two parts stays open, and the next stage inherits it. |
| How much friction per unit area do sliding diamond surfaces produce? | 100,000 Pa (from 10,000 to 20 million). 15,000 to 30,000 measured with graphite, tens of millions for ordinary hard contacts. | at most 130,000 Pa | 53 % | Speed or cost. At the film speed of one car every 30 seconds, friction alone would give off more heat than the water could carry away. |
| How far can a part slide before it wears out? | 1,000 km (from 1 to 1 million). Graphite has done 100 km without visible wear. Rubbing silicon parts fail far earlier. | at least 78 km | 73 % | Everything. At a car a day, the factory wears out in less than five years. |
| How many heating cycles can a germanium sheet survive? | 1 million rounds (from 1,000 to 10000 million). Count trips through the hot lock and hours at 550 °C separately from transfers on the cold crystal. We have no lifetime measurement for the sheet. | at least 7.465 million rounds | 37 % | Speed or cost. The crystals that take hydrogen out of the mills last less than a year, and have to be replaced or grown afresh. |
| How firmly can a gripper hold a part and still release it? | 100,000 Pa (from 10,000 to 5 million). A carpet of coated nanotubes holds 20,000 Pa and lets go. We estimate 2.8 million Pa for a latched pad with a millimetre flaw at the edge. No flaw may exceed a tenth of the pad width. The target here is for the film speed. | at least 55.48 million Pa | under 1 % | A redesign. Parts are dropped, unless arms move much more slowly or grippers get larger. |
| How much thrust can a small motor deliver per unit area? | 30,000 Pa (from 3,000 to 1 million). The target is for a single motor on the bench. If sharp points concentrate the field thirtyfold, the copper spark limit allows about 9,100 Pa on average per active face. We need to measure that limit at these gaps. The engineering plan counts the whole sled. | at least 110,000 Pa | 27 % | Speed or cost. Every joint needs gears, and more surfaces that rub. |
| How much energy does it take to steer one arm through one movement? | 2 × 10⁻¹¹ J (from 1 × 10⁻¹⁴ to 2 × 10⁻⁹). Today's chips need about a billionth of a joule for a closed loop. A fixed motion with one choice could need a hundred thousand times less. | at most 4.6 × 10⁻¹³ J | 21 % | Speed or cost. The smallest arms cannot be steered one by one. They have to follow fixed motions, as the works behind them do. |
| How often does one of the smallest chambers break? | 0.05 per year (from 0.001 to 3). One radiation scenario gives about 0.014 for each cubic micron of solid diamond, if every hydrogen that it knocks off a face breaks something. Atoms knocked out of place are 200 times rarer. Wear may be worse. | at most 0.38 per year | 79 % | A redesign. Even with one spare in nine and repairs every month, holes in the products add up from stage to stage. |
| How many flaws does radiation leave in a block? | 0.005 per 100 eV (from 3 × 10⁻⁴ to 0.06). Atoms out of place: about 0.0003, nearly all by neutrons from space and by carbon-14, reckoned from measured yields. One measurement with slow electrons suggests about 0.06 lost hydrogens, with large uncertainty. Nobody has measured it on small blocks. | at most 0.167 per 100 eV | over 99 % | Speed or cost. More than 2 % of motor blocks at the design density have to be made afresh after fifteen years. |
| How well does heat cross a stack of small parts? | 0.2 W/(m·K) (from 0.02 to 3). Faces that only touch conduct 0.1 to 40 megawatts for each square metre and degree. Walls of diamond that go all the way through help. | at least 0.36 W/(m·K) | 37 % | Speed or cost. The far end of the mills gets 100 degrees warmer than the water, even at a car a day. |

Results: None yet.

## What comes after

Only if all of the above goes well. These prices are little more than guesses.

| Stage | Success means | Price |
| --- | --- | --- |
| Use the same tool again and again | One tool is emptied, made ready and used 100 times, with at most one failure | $2.0 million to $8.0 million |
| Build a small block with every atom right | At least 100 atoms in at least three layers, made three times, once by a second laboratory | $8.0 million to $30 million |
| Many tools, and faster | Ten tools that each place one unit a second for a day, with at most one mistake in 1,000 | $15 million to $60 million |
| A part that moves | A bearing of at least 1,000 atoms that turns 1,000 times, with about the friction that was computed | $20 million to $80 million |
| A first machine that builds with atoms | A mechanism made of such blocks places atoms to plan, and makes one of its own parts | $120 million to $500 million |

## What others have tried

| Programme | Years | Money | What came of it |
| --- | --- | --- | --- |
| [Zyvex, with NIST: prototype assemblers](https://www.imm.org/Reports/rep058.pdf) | 2001 to about 2006 | $25 million, half of it public | Small manipulators that laboratories bought. No assembler: the company turned to what it could sell. |
| [DARPA Tip-Based Nanofabrication](https://www.globalsecurity.org/military/library/budget/fy2013/dod/rdte-darpa.pdf) | 2008 to 2011 | $33 million | Many tips at once, but for patterns of tens of nanometres, not single bonds. It got one round of money. |
| [Bobrov, Mayne, Hoffman and Dujardin](https://doi.org/10.1016/S0039-6028(02)02623-7) | 2003 | not known | Took single hydrogen atoms off diamond, with the current of a scanning tunnelling microscope. That it can be done is their result. Whether it works at a chosen atom, nearly every time, is still open. |
| [Digital Matter, University of Nottingham](https://www.theseedsofscience.pub/p/diamondoid-bacteria-nanobots-deadly) | 2008 to 2014 | £1.7 million | The one funded project that we know of to build with single atoms on diamond. After ten months it had no more than a few poor images, and went on with silicon. Much good probe physics came of that. |
| [DARPA Atoms to Product](https://www.usaspending.gov/award/CONT_AWD_FA865015C7542_9700_-NONE-_-NONE-) | 2015 to about 2019 | at least $31 million | Small robots and printers that put small parts together: the other half of this vision. No second round that we know of. |
| [US Department of Energy, five projects](https://www.usaspending.gov/award/ASST_NON_DEEE0008322_089) | 2018 to 2024 | $6.7 million | Better microscopes, two-dimensional materials, molecular catalysts. The one project on placing atoms published a calculation, as far as we found. |
| [CBN Nano Technologies, Ottawa](https://arxiv.org/abs/2605.27250) | about 2017 to today | 219 million Canadian dollars planned | The best results so far, and those that we build on: pairs of carbon atoms placed on silicon, at 4 kelvin. Talk to them first. |

## How the ranking works

1. For each question we hold a belief: how likely every plausible answer is. It comes from published numbers and from our
   own simulations.
2. For each experiment we work out how much less uncertain we shall be, on average, about whether the design can live with
   the answer. That is its expected information, in bits. A question on which everything hangs counts five times as much as
   one on which only speed hangs.
3. We buy whatever gives the most bits for each dollar, together with all that has to come before it, until the money is
   spent.
4. When a result comes in, Bayes' rule updates the belief, and the plan is made anew. Results go into `FINDINGS` in
   `crates/apm-core/src/programme.rs`.

What this cannot do: it treats questions as independent, though some hang together, so all chances of bad news in the two
tables above are rough. It looks one step ahead, not at all
possible orders. It knows nothing about people, laboratories or luck. And it can't rank a question that nobody has thought
of yet.
