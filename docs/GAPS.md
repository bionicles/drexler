# What's real?

<!-- Generated from crates/apm-core/src/gaps.rs by `just gaps`. Edit that file, not this one. -->

Everything the simulation shows, how well supported it is, and what would settle it. The app has the same
list under “What's real?”. C-numbers refer to the [claims table](source/radical-abundance-ch10-paraphrase.md#claims-table).

- **Demonstrated** (1): done in a laboratory or in industry.
- **Calculated** (7): follows from established physics, and a test in this repository reproduces it.
- **Simulated** (2): simulated here with a published model that has known limits.
- **Assumed** (20): a design choice of ours: plausible, but nobody has built it.
- **Open** (15): unknown: it needs research before anyone could build it.

## Factory

### Smaller machines run faster

**Calculated.** In the film the hands carry parts at 3.6 metres a second on average. Half the moves peak below 7.3 and half above. The fastest reach 10.3. A room a third as long has a third as far to go, so it can repeat the motion three times as often.

- **Missing:** That is geometry, if arms of every size can move at the same speed. The smaller they are, the harder they get jerked, the more they stick, and the more heat makes them tremble. Nobody has tried it over so many sizes.
- **Closes with:** Time the same move in two sizes of chamber under load.

### Fourteen nested stages

**Assumed.** Each stage has chambers ⅓ as wide as the last. The smallest machines are a few microns across.

- **Missing:** The book does not fix a ratio (it uses ½ and ⅓ as examples), and nobody has built micron-scale robot arms that do this.
- **Closes with:** Build and test a millimetre-wide chamber that takes parts a tenth of a millimetre across.

### Chambers with nothing to do

**Assumed.** Every chamber that the tour passes is at work, because we chose the moment. Free play skips ahead when the chamber in view has nothing to do.

- **Missing:** A car is mostly hollow. If each small chamber only makes what belongs in its own place, most have nothing to do most of the time. Only 29 % of the time are all fourteen on our way in at work. The schedule has room for a solid block, so the factory is no slower for it. But a real one would share out the work better, and need fewer chambers.
- **Closes with:** Test how to reassign work to idle chambers and move the parts there.

### Arm motion

**Assumed.** Four arms share 27 moves. A tray supports each piece until a hand takes it. Pads rise from the bench to meet a wheel arch, a leg or a shell. The film gives the arms 30 seconds per car. Three stages in, a motor piece weighing 36.2 grams can pull at one edge of the hand with 15 megapascals. The stem would also be overloaded. With full shelves we allow 5 minutes per car and a third as long at each smaller stage. The solid stem has a radius of 48 millimetres in the garage. Put a flat seat over the centre of mass where it fits. Allow for off-centre grips elsewhere. The first feeder asks the most of the pads. With the twist they need the equivalent of 4712 newtons of straight pull. We estimate they bear 11758. In the garage, lock the joint before peeling off the pads with 88 newtons. To take the car apart, unlock the joint and lift one edge with 414 newtons while supporting the part.

- **Missing:** A flaw can be at most a millimetre wide and at most a tenth of a pad. We need fitted seats, side supports and keys. At 2,400 points along the film paths we find forearms crossing into the shelf space by up to one percent of the room length. With a slimmer forearm tip, flat seats and wider turns past the ceiling rail, the sampled paths clear the garage and six sizes of feeder. The closest passes leave little room for error.
- **Closes with:** Test a loaded feeder through a whole cycle, including pickup, braking and release.

### Driving the smallest arms

**Assumed.** A steady voltage pulls the teeth back as hard as it pushes them forward. Switch four strips in turn on each of two opposed faces. At seven volts across 20 nanometres we estimate at least 10 kilopascals of thrust. The loaded sled needs 8.21, allowing one percent slip on rollers.

- **Missing:** The spark limit comes from copper across much wider gaps. Bearing losses, bending and the time to work the keys still need tests.
- **Closes with:** Measure the thrust through a full stroke and the voltage at which the teeth spark.

### Keeping the dust out

**Assumed.** The car leaves through a gate no bigger than itself, into a sleeve that seals the gate. The sleeve opens only when the gate has shut. Then a platform moves the car aside, so that it can drive off past the recycler, which takes cars in the same way.

- **Missing:** The front of the sleeve is left out, so that you can see the car. Pumps and filters that clean it are not drawn. A used car brings its own dirt, and nothing here washes it. And machines that rub make dust of their own, inside, where no gate helps.
- **Closes with:** Count particles in a closed chamber while the arms work. Test a wash for returning cars.

### Friction and wear

**Open.** For each car the base of an arm travels up to 42 metres on the floor or 22 on the ceiling. The busiest hand works 9 times per cycle. At a car a day for five years the smallest such hand opens and closes 26.2 billion times. Its bolt rails travel 291 metres.

- **Missing:** Flakes of graphite a few microns wide have travelled 100 kilometres without visible wear. Silicon parts of the same size can wear out over much shorter distances. We know of no measurement of diamond on diamond at these speeds.
- **Closes with:** Slide clean, flat diamond surfaces a few microns wide against each other for several kilometres. Measure the wear.

### Machines that break

**Assumed.** A dead chamber leaves the same hole in every product. Suppose each hydrogen lost to radiation disables a mill. With belts sized for the tallest pieces, the mills weigh 5.2 kilograms. One shelf in a hundred loses its supply in 4.1 days. With a spare for every nine mills it takes 453 days.

- **Missing:** We need to find out how often a missing hydrogen matters, how quickly the machines wear and how to replace them.
- **Closes with:** Age the parts under radiation. Test whether a spare can take over without interrupting the supply.

### Joining all parts at once

**Assumed.** Each of nine hatches sends out three pieces in succession. Three beams meet each layer. Each beam has three sliding shoes that hold the pieces from above. The bottom layer lands first. Its shoes lift and the beams draw back to make room for the next layer. A conveyor takes the product through the sleeve. The line moves at 1.1 metres a second. As the gaps close, the fastest car part reaches about two. With ready parts the film delivers a car every 3.8 seconds. Tests sample the clearances between parts, shoes and beams and compare weight and acceleration with the estimated strength of the grips.

- **Missing:** Use bolts where they fit. On the smallest pieces narrow rims touch two percent of each shoe. A curved shell needs a matching seat. Measure how much touches, how the piece twists and whether the beams can withdraw at 24 metres a second. One bad joint stops the line. The pieces must fit together from the sides. The mills cannot supply new blocks at this pace.
- **Closes with:** A model of one beam with its shoes, with real stiffness and grip, then a way to swap out a bad part without stopping.

## Car

### What the car is made of

**Open.** We cut the car into blocks and weigh each material from its density and how much of the block it fills. The weight changes with the design. For supply and energy estimates we use 1300 kilograms of carbon per car.

- **Missing:** Our mills lay solid diamond, and nothing else. The car needs at least two more families of carbon: one like graphite, for wires, energy cells and electronics, and one like rubber, for tyres and seals. Each takes its own tools, its own recipe and its own way to be tested, and none of that is designed. Diamond alone will not do for everything: it does not conduct, a diode made of it shines in ultraviolet, and at the stress that we allow, springs of diamond for a hundred kilometres would weigh over 700 kilograms. The frame has a gap of its own: on a small block, the plates, bolts and rails of its latches take up 14 percent of the volume, and we allow the whole block only 5. If nine blocks along each edge are joined for good, and only such groups have latches, they take 2 percent. Then one bad block costs a group of 729. We have no tested way to join blocks for good, nor to move rails that long. That goes for the drone, the rocket and the humanoid robot, too, which you can build instead. Motors, computers, lamps and energy cells are stand-ins: they have a place, a weight and a colour, but no designed interior. In the picture, their pieces are plain bricks of diamond. The nearest thing to our energy cells in a laboratory is a rope of twisted nanotubes. With a coat of carbon, it held 1.35 megajoules a kilogram, and more only with plastic in it. In a first trial with a load, a fifth of that came out as motion. A window of stacked blocks would be dim, because every joint reflects a little. Cables run there and back to every energy cell and motor, and the front wheels have room to steer, but brakes, springs and the steering itself are not drawn. The softness of a tyre says nothing yet about its grip in the rain. And the car is not crash-tested. Joints between blocks bear far less when they are pulled than when they are pressed, and materials that expand differently when they warm up can peel off each other. The book’s prices depend on a lighter car.
- **Closes with:** Tools and recipes for graphite-like and rubber-like carbon. A real design for each functional block. Structural analysis of the block lattice, with its joints. And a lighter car.

### Taking the first blow

**Open.** The film leaves out the crash brake. We propose 12 tubes sliding through collars at 9 megapascals of pressure. Together they weigh 61 kilograms. For a 1600 kilogram car with passengers and brake, a straight stop from 56 kilometres an hour takes 59 centimetres at a friction coefficient of 0.08. Allow 1.59 metres of travel so even six tubes can absorb the energy in a straight slide. We size the travel for friction of 0.06 and the body for 0.085. A blow to one side turns the car. Of the original 194 kilojoules, 27.1 remain in motion. If the second bank hits a wall 40 centimetres farther back, about 630 joules remain.

- **Missing:** Both estimates hold the distance from each force to the centre line fixed. We need space for the brake and a crash model that follows the turning car, its mounts and its passengers.
- **Closes with:** Drive a tube through a collar at crash speed. Measure the friction and test a blow to one side.

### What a chip is made of

**Open.** Instead of a car, you can have the factory build a chip for artificial intelligence: 24 tiles that compute, eight stacks of memory, wires, and a body of diamond that spreads the heat. It resembles such modules in general, and no particular one.

- **Missing:** Only the body is made of what our mills lay. The tiles, the memory and the wires have a place, a weight and a colour, but no design. Carbon and hydrogen alone may be enough for them. Ribbons of graphene a few atoms wide can switch, and one with a special pattern at its edges conducts like a metal, as a laboratory in Berkeley has shown (Rizzo et al., arXiv:1911.00601). Diamond insulates. Transistors with such ribbons exist, but as far as we found, none is made of carbon alone. Our mills have no tools for ribbons. How fast such a chip would be, and how much heat it would make, nobody can say before one switch of it is designed.
- **Closes with:** One switch of ribbons between two wires of ribbons: first in accurate calculations, then in a laboratory. Then tools that lay ribbons on diamond.

## Microblocks

### Blocks that snap together

**Simulated.** Two diamond nanoblocks, released half a nanometre apart, pull each other in. It worked in 8 of 8 simulated runs, and in the end, all chemical bonds were as before.

- **Missing:** The blocks faced each other from the start. Our model overestimates the pull, by up to three times, and its blocks are six-sided, not cubes. Real faces must be clean, flat and aligned: one stray particle spoils a joint. And only small parts slide into place by themselves. Friction stops that at a few microns, so nearly all of our arms have to place their parts exactly.
- **Closes with:** Measure how firmly two surfaces a few microns across stick together. Make them flat to within an atom and cap their exposed bonds.

### A car that holds together

**Open.** A key shaped like a comb slides rows of bolts under the lips of a slot. Two simulated slices broke at the neck at about 65 gigapascals. Subtracting the drag before contact and scaling from 12 layers to 41 gives about 446 billionths of a newton per bolt. If all the work left resists a crack, a face covered in such bolts takes 5.29 joules per square metre to tear. The block in the film is thinner, so its bolts are shorter. Its lower joint has 156 rails with 50 bolts each, which gives 4.78. The weakest of its three kinds of joint gives 3.92. A millimetre crack at the edge requires 3.86. The wheels load their mounts but cannot stiffen the body. Near a round hole the estimated stress reaches 1.48 megapascals in the frame and 3.38 in the skin. The skin sets the limit.

- **Missing:** The bolt estimate includes heat. A crack could cross the hollow block itself. In a calculation of a row, the first loaded patch sees 8.5 gigapascals. That exceeds the frame’s stiffness of 5.83 gigapascals, beyond the range where stretch follows force. Fifteen of 17 sizes of block pass for thickness, pull and peeling. But on the smallest ones that an arm handles, the plates weigh more than the whole frame may. The slot walls need 18 drums per layer. Mills for slots, guides and rails take room from those that make blocks, and every cut needs spares of its own. We still have to test the walls around the slots, turn the blocks into place, seal the lips and open a joint after years on the road.
- **Closes with:** Pull a complete joint until a crack crosses the bolts or the hollow block.

### Works that make the blocks

**Assumed.** Behind the stockroom, three more stages use moving beams to bring the pieces together. Pushers send the finished blocks on. The last chambers are about 150 nanometres long. If the two halves of a beam lock together as stiffly as one bar, we calculate that heat shakes it by less than an atom’s width.

- **Missing:** Tests sample the motion. The sliding joints still need tests for stiffness, friction and wear. We also need to show that a shoe can release a part without pulling it out of place.
- **Closes with:** Molecular dynamics of one beam, with real walls and a real grip.

### Scrap

**Assumed.** A row of needles checks each new layer. If a needle jumps, a flag goes up beside the block. At the end of the belt, clamps lift out flagged blocks and lower spares into their places. Scrap goes to the oven in one lane. Spares arrive in another. Tests check the timing of the lanes and the gates. Two pieces of 116 layers collide in the space drawn for 88. Put the gates of three belts one after another so only one belt needs an extra level at any point. Four loaded levels then fit in three storeys with 6.1 nanometres to spare.

- **Missing:** In the film we reject two blocks in 108, five places apart. A spare takes fourteen places to arrive, so the second failure needs a second gate. The model gives each press a waiting bay for one set of 27 pieces. We need to fit the bay and test a restart. Needles can miss buried defects and could react with bare diamond. The turns, clamps and supply of spares need a working design.
- **Closes with:** Error rates from the first hundred placements on diamond. A tool that checks each pair and takes a wrong one off. Smaller blocks, of which fewer are spoilt.

### A stockroom that is big enough

**Assumed.** The shelves behind the hatches average 3 metres deep. Together they hold blocks for 2 cars. But demand varies across the shape of the car. For two cars the busiest shelf needs 6.4 metres of blocks. At equal depths the first missing batch comes 24.1 seconds into the film cycle. With room for only one order the first miss comes at 10.7 seconds and 45 percent of shelves run short. The mills work at the same rate everywhere. For fresh orders we allow the arms to carry about 18 percent of the new blocks up through the rooms and down to another shelf. That adds 107 seconds to the 300 seconds of assembly for a car made entirely from new blocks, giving 407 seconds in all.

- **Missing:** Size each shelf for its own orders. The film draws equal shelves, shows only their ends in detail and leaves out the transfers. The outside view also leaves out the depth of the stockroom. Another product needs a different order of blocks. We have no machine to sort them.
- **Closes with:** Route new orders through the arms with a time and a place for every transfer.

## Recycling

### Taking blocks apart again

**Open.** A shuttle pulls the car in. A key moves each rail half a step, until the bolt heads line up with the wide holes. That is 3.53 nanometres on the block in the film and 5.55 on a typical one. An arm lifts one edge and carries the block back to its hatch. On that one, the smallest key averages 0.164 metres a second in the film and 0.0164 at the stock pace. With a billionth of a newton of drag per bolt a pushed rail buckles at 3.4 spacings. For 300 bolts the limit per bolt is 1.43 millionths of that force. The comb pulls the rails to lock a joint, which bends nothing. But to open it, it has to push.

- **Missing:** On a short bolt with a thin lip, the mean forces at 25 and 50 metres a second were −0.010 and +0.003 billionths of a newton. Holding still gave −0.038. A full head at 100 metres a second gave 6.06 billionths of a newton over just one repeat after starting. At that force even two bolts could buckle a rail. The head stayed under the lips. These tests give no limit on friction at working speed. Friction after years at rest is unknown. And a block is latched on up to five more faces. There, the holes have to be longer, and the block has to go up, to the left, and away from its last neighbour, a few nanometres each. A test checks that these ways are free, and that a key reaches every one of the 54 joints in a stack of 27 blocks, if they are put together in our order. We show only the lower face in detail. And that only works from the outside inwards: a block in the middle of a stack cannot be taken out, and a key does not get there either. So we have no design yet that surely opens a joint with bolts all over. Either the grooves have to keep the thin rails straight, or a second key has to pull them open from the other end. A stop at the front keeps the rails from sliding out, but nothing holds them shut yet. The shuttle's grip is not designed.
- **Closes with:** Simulate a whole rail in its groove while it is pushed and pulled. Then a block latched on all sides, with a catch that keeps its rails shut.

### Blocks that find their way back

**Assumed.** We sample four stages of the car. Each of 6561 hatches takes back its batches in reverse order. We reject each position once in fifty turns. We also remove the first skin batch at the busiest hatch, number 5749, slot 7. Each position has a matching spare in a second row. A return waits in its own row until every part is ready. The local mills refill this one through three presses and a belt in 61.5 minutes. On the film clock each side takes 140.4 seconds per turn. The two sides alternate every 70.2 seconds. One side finishes 50 cars before a wait at 1.97 hours. The cold rack fills to 67 percent. With five minutes for assembly each side takes 1404 seconds per turn. Together they deliver every 702 seconds. One side finishes 53 cars before a wait at 20.87 hours. At one turn a day we finish 100 without waiting.

- **Missing:** Each side needs its own wall and oven. The model assumes identical cars, one material per sampled cell and a working gate between rows. The film omits this gate. Real damage may cluster.
- **Closes with:** Remove a known part, watch the spare reach the right slot and time the refill.

### Finding the damaged blocks

**Assumed.** Needles scan the four long sides of each returning block. A comb checks the ends. A raised needle sends the block to the oven. We draw a few dozen needles. The sides alone need about 5219. Each passes up to 4.1 billion atoms a second in the film and 406 million at the stock pace.

- **Missing:** A needle may vibrate fast enough, but nobody has built such an array. Surface checks miss internal damage. Motors and computers need tests of their own. We choose one return in fifty to fail. The film speeds up the journey to the oven by up to fifty times.
- **Closes with:** A row of needles over diamond with known flaws, and a way to find flaws inside a block.

### Turning damaged blocks into gas

**Assumed.** In oxygen at 700 °C a carbon atom leaves as carbon monoxide. A second oxygen atom makes carbon dioxide. Water and electricity can turn that gas back into acetylene, with oxygen to spare. Extrapolating the measured height loss in air gives 108 nanometres an hour per face if two faces share the loss. A block 300 nanometres thick takes 83 minutes, and the thinner one in the film takes 53. How much these times spread in oxygen, nobody has measured. The trays hold 0.179 of a car’s blocks. One cold rack holds another order. We stop accepting returns when there is no room. We allow a second batch time for conversion and sorting. The film shows a lock for one block at a time, a lining of two millimetres, ten centimetres of insulation, and one sapphire window, five centimetres square and as thick. Without what leaks through openings and supports, all six sides of such an oven lose 6.84 kilowatts at a skin temperature of 75 °C. Burning 26 kilograms of capped blocks daily gives 9.86 kilowatts from carbon alone. The oven consumes 69.84 kilograms of oxygen and makes 0.97 kilograms of water. To replace the blocks, add 56.73 kilograms of carbon dioxide. Synthesis takes 29.09 kilograms of water and makes 129.15 kilograms of oxygen.

- **Missing:** We count the neighbours left after oxygen opens surface bonds. An atom on a flat face may have as few neighbours as one on an edge. We cannot tell which leaves first. Measure the rate in oxygen and heat loss through the locks, window and hot gas. Remove excess heat or supply any shortfall electrically.
- **Closes with:** Burn diamond grains a few hundred nanometres wide in oxygen. Weigh what remains every few minutes.

### Reuse without wear

**Assumed.** We assume 98% of returning blocks pass inspection. In fifteen years one radiation estimate gives a lost hydrogen per 1127 frame blocks and a displaced atom per 267704. To lose at most two percent of the heavier motor blocks, radiation must leave fewer than 0.1675 damaging events per hundred electronvolts. Assume we capture 90% of the carbon dioxide. After sorting, 60.1% of the burnt carbon reaches the mills. Replacing the rejects takes about 4.0% of the electricity of a new carbon product at a car a day.

- **Missing:** We do not know when a missing hydrogen counts as damage. Wear and dirt can also spoil a block.
- **Closes with:** Ageing diamond faces with gamma rays: millions of years of them in a day. Neutrons, which knock out most of the atoms, take a trial of their own.

## Molecules

### Purifying the feedstock

**Assumed.** The film shows three rows of sorting wheels. We allow 5 stages outside the wall. Start with one percent impurities. Suppose three quarters of the acetylene passes each stage and the ratio of dirt to acetylene is fifty times higher in the rejects. Send rejects back one stage and discard only those from the first. Each delivered molecule costs 1.50 in feed and 9 passes through a stage. About 11 in a billion are impurities. Each tool meets just one pocket. At 75 °C and 0.6 bar, a grip of 0.62 electronvolts leaves eight pockets in a thousand empty. With 1.05 electronvolts that falls to 4.8 in a billion if every hit sticks. The pocket must then hold on until it meets a tool. If it stayed uncovered for that whole way, about one in 2,000 would arrive empty. At this temperature, 170 billionths of a second without a cover are all that we can allow. Then it must open as the tool bonds. The two steps together can cost only 0.417 electronvolts at the cold end of the mill. At one nanonewton the path for a free molecule uses 0.248. Opening can add only 0.169 before the peak.

- **Missing:** Measurements on porous crystals cannot tell us how well a moving wheel separates the gases or how much acetylene it keeps. Nobody has calculated how the lid of a pocket opens as the tool takes hold.
- **Closes with:** Computed binding energies for real pocket designs, for acetylene and for everything that comes with it. Crystals with pores that trap acetylene are today's analogue.

### Gas for every mill

**Calculated.** Hollow ribs carry acetylene across the cooling water. They are two micrometres wide inside, one every twenty. They occupy 0.79% of the wall. At one car a day the gas passes through at about 0.17 metres a second. Allow 0.394 millimetres of pipe for the tallest pieces. A pipe takes the space of eight mills by eight. Reserve two places in 27 for feed and return. Where a pipe crosses a shelf, 64 of its 729 lanes stay empty, leaving 91.22% for solids. At one car a day we estimate a peak pressure loss of 36.23%. Gas entering at one bar reaches the last rollers at about 0.64 bar. We test pocket filling down to 0.6 bar.

- **Missing:** Even the densest block has room by volume for one pipe. A second needs another route. A molecule travels about a quarter of a pipe width between collisions. Test the flow law at this scale, including the branches. We still need to lay out each lane.
- **Closes with:** A drawing of the pipes between the mills. Measured flow of acetylene through channels 200 nanometres wide, which can be etched today.

### Handling acetylene

**Assumed.** Gas enters at one bar. The last rollers have less pressure. The drawing shows extra molecules so their motion can be seen.

- **Missing:** Acetylene can explode without air. In long pipes a reaction sustained itself at diameters of about 25 centimetres at one bar and four centimetres at two bar. Two observations cannot tell us a safe width at a third pressure. Ignition, branching, confinement and the materials of the pipes all matter. No operating pressure here has been shown safe.
- **Closes with:** A safety test of the whole line, with thin pipes outside that are shut off from each other.

### Molecular machine parts

**Assumed.** Wheels, drums and rollers cut out of single crystals of diamond. Where two atoms of the surface would put their hydrogens into the same place, they pair up instead, as on real diamond. Then the outer half nanometre relaxes, in the force field of our simulations. Every carbon atom has four bonds, and no two hydrogens are closer to each other than 0.16 nanometres. A test checks that the sorting wheels turn without touching their axles.

- **Missing:** Walls, floors and belts show the pattern of an ideal crystal, and are not relaxed. A force field only finds the nearest shape that holds, and there may be better ones. Each tool hangs on a stem that bends as the tool swings, so that it stands upright on the block. A test checks that tools stay clear of their drum and of each other, but we draw the stem as a straight rod that gets more than twice as long and short again. No rod does that. What bends it instead is not designed. Drums turn in bearings at both ends, plain holes with a third of a nanometre of room around the shaft. You see only the rear ones: the front ones are cut away, like the wall they stand on. When nine tools of a drum let go of their pairs at the same moment, and each pulls with some 5 billionths of a newton, the drum bends by 0.05 nanometres in the middle. That is a third of the way from one atom to the next, and too much. If its rows pulled one after another, it would be about 0.01. We have not drawn that yet.
- **Closes with:** Checking each part with quantum chemistry, at its corners first. A mechanism that turns the tools without stretching.

## Bonding

### Adding atoms with a tool

**Simulated.** A tool lays two carbon atoms into the gap between two pairs, in a groove of diamond that has been cleared, beside a finished row. The film shows our calculation of it in the mill, where it belongs. On the flat face of diamond, one tool can pull a hydrogen off, and another can leave two carbon atoms in its place: each step works in 24 of 24 simulated runs at room temperature. But beside a finished row, none of 41 pairs bonds there as it should. That is why the factory builds on the ridged face.

- **Missing:** The runs on the flat face use a force field, which only approximates quantum mechanics. It makes it 0.8 to 1.0 eV too hard for a hydrogen to pass from one atom to another. With that put right, both steps still work in 24 of 24 runs. The tools are aligned perfectly, and a carbon atom, with its bond made as long and as soft as that of germanium, stands in for it. They move at 50 m/s, far faster than real ones. That leaves unwanted reactions, which take time, no chance to show up. With 24 runs, a failure rate of up to about 12 % could go unseen.
- **Closes with:** Quantum-chemistry checks of each step, then experiments on diamond.

### An empty space for bare diamond

**Open.** Hydrogen protects finished blocks. The arm rooms need clean, dry gas. In the mills a groove stays bare while a row grows. At one car a day about 6 stray molecules a second per mill would spoil one block in a hundred. We allow 0.05 per second. Each roller needs two seals 28 nanometres long. A half nanometre open gap passes 39 billion molecules a second per seal. At 0.34 nanometres a molecule needs an estimated 2.05 electronvolts to enter. Half that barrier would admit 0.32 molecules a second per mill. Even without other leaks we need at least 1.08 electronvolts.

- **Missing:** Steps, pocket edges and travel along the face could let gas through. A cover must stay over every loaded pocket until the tool itself seals it.
- **Closes with:** Measure whether gas creeps between two flat faces in contact. Then check a bare face after a day inside a sealed channel.

### Growing a whole block

**Open.** A belt about 0.3 millimetres long carries blocks past machines that each do one job on every tile. Wheels clear a groove of hydrogen, drums lay carbon pairs and more wheels cover the new row. Each layer has 198 tool positions. Some are idle at the edges. The film shows 88 layers. The tallest piece needs 116 layers, a belt 0.394 millimetres long and room for 526176 pairs. At two drums the film shows a calculation of one tool placing two pairs in succession on the same piece of diamond. The calculation tracks 165 atoms and solves only the groups in contact. At one car a day the next drum arrives in 0.85 milliseconds. To close a bond in time at 75 °C as often as we need, the barrier must be below 0.59 electronvolts.

- **Missing:** Only two of the 36 pairs in one tile of one layer were placed this way. Three pairs were there at the start. We moved the roller, the feet of the takers and the top of the tool. The model follows the atoms without heat. Its energies can be off by an electronvolt on bare diamond. The first pair made all its bonds while the tool pressed. For the second, we helped two neighbours move aside to let the last two bonds close. In small cut-outs, an accurate method finds barriers of 0.50 electronvolts for the first of these two bonds and 0.18 to 0.20 for the second. In cuts from a deeper piece, it finds 0.61 and then 1.06 in one gap, and 1.23 and then 0.51 in the next, along the ways that we have tried. The highest points between the calculated pictures could lie higher still. At 75 °C, heat would need about 1.7 hours for the one gap and 2.5 years for the other. Pushing with one nanonewton all the way would cut the first to three minutes. But the tool is there for 11 millionths of a second. The edges of these pieces may be to blame: in a slab without edges, a fast method finds 0.004 and 0.03 electronvolts, and 0.41 for the first in a piece with edges. But the fast method puts such barriers too low, so the accurate one has to decide. If they stay, we need a landing that closes both bonds under the tool, or another order in which to fill the row. Hydrogen on the two neighbours moved to the new pair. In the end, every bond is as it should be, and none of the diamond is lost. An accurate method has checked four pictures of a landing like the first one. They lead 0.22 electronvolts up before the first bond, and 4.9 down after the third. How exactly the tool has to aim is open: 0.03 nanometres too far along the row did no harm in one trial. In five trials with heat on bare diamond, each pair landed but a bond broke underneath. A smaller sample survived one such trial. Two hydrogens in the next groove protected the carbon bonds in four trials. In two of these a hydrogen moved at the rim. With only the working groove bare and the rim held still, both trials succeeded. We used fast, approximate quantum calculations with heavy hydrogen and fast tools. We cannot infer a failure rate from so few trials. A row has to stay bare until it is complete, for hydrogen on a pair reaches into the gap beside it and keeps the next one out. In one calculation without heat, takers moved only by their handles cleared a whole groove: ten hydrogens, each on its own taker. The first pair laid into that empty groove missed one of its bonds. With three pairs in place, two more were laid between them, and ten hydrogens covered the row, each on the carbon it was meant for. Both pairs needed help with their last two bonds. So a run without help, from a bare groove to a covered row and on into the next row, does not exist yet. The ends of the blocks lean, four layers out and four back. Those slopes are natural faces of diamond, and one hydrogen for each atom closes them. At the tips, some atoms take two. At the bottom of each notch, two rows of atoms face each other so closely that they bond to each other, by the learned force field, 0.16 to 0.17 nanometres apart. Each of these places was calculated by itself, but not yet a whole end. How the walls of slots inside a block are closed is open. At the end of the belt, the film also makes every block up to 0.07 nanometres thicker or thinner, so that it fits its place in the product exactly. A real block can only be a whole number of layers thick, so the sizes of products would have to follow that.
- **Closes with:** The two rounds with heat, many times. Then the smallest piece of a block that repeats: a whole row with its clearing and covering, the next row, and an end that turns out and back. Then a scanning probe.

### The very first layer

**Open.** An uncut piece with 88 layers has 798336 carbon atoms. We count 14784 hydrogens on the sides and 7020 on the slopes. The slopes include 2376 on tips that take two. Bonds across the notches need none. The top takes 9072 and the torn underside needs as many. That leaves 39948 on the block and 379194 hydrogen molecules to pump away.

- **Missing:** The count assumes a solid piece. We still need to reach the underside with hydrogen. The proposed rail has bare ridges 1.4 nanometres apart. Rows growing out from them meet after four layers. We checked that each pair has support in the drawing. Twice a small simulated piece came off three ridges without taking rail atoms with it. At a growing edge an open bond can grab the next support too soon. Leaving hydrogen on the edge until the next pair stands on its own avoids this in a calculation without heat. Removing that hydrogen lets the row join the pair over a rise of 0.24 electronvolts and a drop of 1.4. The wrong bond costs about as little. A tip holding one atom 0.06 nanometres aside blocked it in that model.
- **Closes with:** Grow an edge with heat. Release the piece, cover the underside and use the same rail again. Show how to make the first rail.

### Getting tools ready again

**Open.** Rollers press acetylene on to the empty tools, takers on two wheels fetch its two hydrogens, and a chain of small crystals of germanium takes these away. In our calculation, one tool goes through its round twice without a break, and every step begins where the last one ended. The roller presses with 3.7 billionths of a newton at most in one round, and 2.3 in the other. Then both carbon atoms sit on the germanium, and the two atoms of germanium bond to each other, so that four atoms make a ring. In the pictures that we have checked, both takers go downhill, but they miss the moment in which the first hydrogen changes hands. After the round, the tool has the bonds with which it began, and its atoms are 0.01 nanometres from where they were, on average. In the ring, we estimate that the tool holds its molecule by 1.44 electronvolts. Until the first taker comes, after 0.17 thousandths of a second, 1.16 would do.

- **Missing:** The two rounds are without heat, and by a learned force field. The pocket of the roller is a smooth wall with a rim there, not made of atoms, and only the last six atoms of each taker are. An accurate method has checked six pictures of each taker's way. The pictures miss part of both handovers, so we cannot say yet how long these take. With heat, in fast, approximate quantum mechanics, a taker fetched the hydrogen in 6 of 6 trials, and by the learned force field in 10 of 10, each aimed a little differently. If both takers come at the same moment, 1 of 3 fails. Then the takers have to be freed. A germanium atom bonds to one from the side, so that it lets go of its hydrogen on a crystal of germanium, over a hill of 0.05 to 0.19 electronvolts, by two accurate methods. Such methods put hills too low, by 0.16 or 0.31 on average. Up to 0.447 would do at the cold end of the mill, if a taker that has failed meets two more crystals. Then the germanium is pulled off again. That takes 4.8 electronvolts and some 5 nanonewtons, six times for every pair of carbon atoms, and is most of the energy that the whole factory needs. Other takers fetch the hydrogen that covers the blocks from full crystals. By the learned force field, that has no hill. Wires of germanium 2 nanometres thick that were enclosed in silica melted even later than large pieces (Journal of Materials Chemistry 17, 2007, doi.org/10.1039/b616216a). But the lattice of diamond hardly fits that of germanium. Inside a crystal, atoms wander about 3 nanometres within a few hours of heat (Applied Physics Letters 93, 2008, doi.org/10.1063/1.3002294). Whether the open face keeps its shape, and for how many rounds, nobody has measured. Nose to nose, used takers could not get rid of their hydrogen, and on silver, gold, copper and palladium, they tear out atoms or stay stuck. The film shows the takers, their germanium and the crystals, with every atom, but the machine around them is only our sketch: how a wheel moves the germanium, and how a chain of links that small runs without wear.
- **Closes with:** The round with heat, with a pocket, a taker and a crystal that are made of atoms all the way, and accurate heights for every hill. Then one tool on a scanning probe that is loaded a thousand times.

### Getting hydrogen out

**Open.** Both faces of a germanium strip carry surplus hydrogen. Each strip is two nanometres thick and 200 wide. It travels cold for 2 seconds through one centimetre. Shut the door to the mill. Heat the strip to 550 °C and pump both edges through gaps eight nanometres high. Hold for another 50 milliseconds, cool and pump out the lock before reopening it. The measured barrier to leaving in pairs is 1.65 electronvolts (Lee and others, 2003, doi.org/10.1063/1.1531662). Count single atoms too. With one electronvolt of binding, 1.41% of sites stay occupied at 200 pascals. At 1 pascal the whole cycle leaves 0.089%. With 1.2 electronvolts even the hot strip would keep 0.358%, above the 0.20% allowance. That would defeat the design. At one car a day, escaping gas adds about 0.0023 molecules per mill per second. Each strip makes 7.46 million trips a year and spends at most 224 hours at full heat. Each site on a cold crystal handles about 19.6 million transfers a year.

- **Missing:** The locks, guides and transfer between crystal and strip need a working design. A failed contact can try twice more. The estimate assumes independent attempts. Nobody has measured how long an exposed strip keeps its shape.
- **Closes with:** Measure how much hydrogen returns to the mill after repeated trips through the lock.

### Carbon placed by a tool, in a laboratory

**Demonstrated.** The tool copies a real idea. In 2026 a laboratory reported moving pairs of carbon atoms, one pair at a time, with a molecular tool that holds them by a germanium atom. On sites made ready for it, each step worked 84 to 97 % of the time (Cowie et al., arXiv:2605.27250). The same laboratory pulled single hydrogen atoms off silicon, and hit the intended one 41 of 52 times (arXiv:2512.24431).

- **Missing:** That was on silicon, not diamond, at 4 kelvin. On bare silicon it worked about half the time (107 of 197, arXiv:2606.13876). It is a preprint from one company, not yet confirmed by others. As far as we know, nobody has yet placed carbon on diamond with a tool.
- **Closes with:** Repeat the experiment in a second laboratory. Then try it on diamond.

### Doing it ten million times a second

**Open.** The book suggests ten million steps a second for each tool. With one wall of mills, a car a day needs about 1008. That includes gas pipes, empty places, scrap and waits.

- **Missing:** Even this lower rate is beyond what a scanning probe has shown for repeated placement on diamond.
- **Closes with:** Stiff, parallel molecular mechanisms in place of single scanning-probe tips.

### The first step on the way there

**Open.** One proposal for a first factory aims at 100 milligrams a day for 325 kilowatts, using blocks of up to 1,000 atoms (Merkle, 2026, arXiv:2612.32718). Per kilogram that is about 1.76 million times our estimate of purchased electricity for new carbon blocks.

- **Missing:** Both are designs on paper. The energy comparison depends on how reliably the tools can work and how many can work together.
- **Closes with:** The first five milestones of our roadmap. None of them needs a factory.

### Almost never making a mistake

**Open.** For half the largest pieces to pass, allow one mistake in about 759112 pairs. Share that risk among unwanted reactions, bad aim, idle tools, empty pockets, impurities and stray gas. Each gets one chance in 4.55 million per pair. Spread over 13 steps, that is one in 59 million per step. At 75 °C an unwanted reaction needs an extra 0.537 electronvolts. A tool allowed to miss by 0.126 nanometres needs a stiffness of 10.84 newtons per metre.

- **Missing:** That is a target. How likely a whole round is to work, and so a whole block, is not known. The thin hydrogen tools fall short. A smaller target, errors that happen together or a tool torn off its mounting could spoil many more pieces.
- **Closes with:** Quantum chemistry of every step and its side reactions, then error rates measured over long sequences.

## Energy

### Energy per kilogram

**Assumed.** We estimate that each kilogram of carbon laid gives off 169.2 megajoules. The reaction supplies 9.3. We count 6.037 taker releases per carbon pair including the sides. The drive takes 143.1, the hydrogen equipment 13.1 and sorting 3.7. The hydrogen bill includes 3.8 to free the gas and 7.06 to heat the strips. Purchased work for these steps is 5.33 times the book’s comparison with coal at 30 megajoules per kilogram. If springs return half the drive work, 98 megajoules of heat remain.

- **Missing:** We add rises in energy only while the drive moves the same atoms. We allow 4.8 electronvolts per pull. The cost of closing the last bonds and the heat of surface reactions need measurement. We need forces along the whole path to check the work. We allow one electronvolt per hydrogen molecule leaving germanium and charge for all the heat put into the strips. The barrier to release sets the speed. Measure the heat separately. Scrap, making acetylene, water pumps, fans and construction cost extra.
- **Closes with:** A complete, step-by-step reaction sequence with computed energies.

### A twin of the line

**Assumed.** Assume 5.5 mistakes from heat per billion pairs at room temperature. The gate replay gives 1.05 new cars a day if every bond closes in time. At one a day the tools act 1008 times a second while moving. The estimated reject rate is 3.34%. Including rejects, make or buy 2174.5 kilograms of acetylene per day. The sorter sends 2544.9 kilograms back between stages, counting repeated passes. It discards 722.9 and delivers 1451.7. The pieces keep 5.62 kilograms of hydrogen and release 106.77.

- **Missing:** The tested paths miss the deadline for closing the bonds. We cannot rely on any output. The wall treats the car as capped diamond. The plan counts other materials by their assumed compositions. Their recipes are open.
- **Closes with:** Measure the error rates. Forecast a day on a small line before switching it on, then check the gauges against the forecast.

### What a car would cost

**Assumed.** The book compares the price of a car to a good dinner. At the assumed prices, 1300 kilograms of new carbon blocks take about 5256 dollars of electricity and 2144 dollars of acetylene, including gas discarded during sorting. Returning half the drive work would cut the electricity bill to about 2905 dollars.

- **Missing:** That leaves out scrap, cooling equipment, construction and labour. The colder proposal in the engineering plan adds electricity for refrigeration.
- **Closes with:** The same experiments that settle the energy, and a lighter design.

### Getting rid of the heat

**Calculated.** At one car a day the wall carries 2.36 megawatts including scrap. Water flows at 2 metres a second for 3 millimetres. It enters at 45 °C and leaves at 48.4 °C. Without waiting bays, making up the stops at this reject rate would bring the hottest tip to 74.15 °C. With one waiting set at each press the hottest tip reaches 70.56 °C at the outlet of the slowest channel. We set the speed so even a long run without stops stays below the limit. Supply and return channels are each 75 millimetres deep. The estimated variation in flow is 3.8%. If the water stops, the hottest mill reaches 75 °C in about 11.4 milliseconds. Limit normal running to 72 °C. A hexane cell with a sealed space 30 nanometres deep then lifts its lid 0.47 nanometres. Before 75 °C it can lift a one nanometre catch against ten piconewtons.

- **Missing:** We treat each column as one thermal mass and spread the work evenly. Test local heating during stops and starts. Measure losses at the junctions. The drive must take its load off the catch. Test how far the lid shakes and how quickly the drive stops.
- **Closes with:** Measure heat from the whole reaction sequence. Stop the water on a cooled test plate and measure the response.

### How many new cars can the wall supply?

**Calculated.** A new car every 30 seconds would give off 7.30 gigawatts before scrap. Cold hydrogen carriers alone would need 52.8 back walls. Even a 420 kilogram car needs 17. Leave a quarter of the wall for blocks and ignore pipes. At most 41 heavy cars a day could pass. The pumps impose a tighter limit. For 1300 kilograms of capped blocks daily they must draw about 1478 cubic metres a second at room temperature. Even if they catch three molecules in four, the openings need 7.36 square metres. With a separate pump face and room for pipes and scrap, a stack of plates can supply at most 1.61 new cars a day.

- **Missing:** No layout here supplies a fresh car every thirty seconds. We need to measure how well the pumps capture hydrogen and how much gets back through the locks.
- **Closes with:** Run a stack of cooled plates with the feed, return and vacuum lines in place. Measure the steady output of good blocks.

### Using the heat

**Calculated.** At one car a day including rejects, the water at the wall could warm about 1429 homes or distil up to 626 cubic metres of water a day. The filters need 3 to 7 megajoules per kilogram of carbon dioxide. The wall supplies about 28. A third option is an engine cooling the water from 48.4 °C to 45 °C against air at 20 °C. At half the ideal efficiency it would give about 99 kilowatts.

- **Missing:** These are alternative uses of the same heat. The filters need a heat pump to raise the temperature.
- **Closes with:** The full reaction sequence, and tools that are pulled by the bonds that they make.

### A power station

**Calculated.** For 1300 kilograms a day allow about 97 kilowatts for reuse, 2.40 megawatts for new carbon blocks with bought acetylene or 4.83 megawatts with carbon from the air. These are averages before scrap, cooling fans and water pumps. The oven needs heat even when no blocks arrive.

- **Missing:** Sun and wind vary. Shelves can bridge a short interruption. To run only a quarter of the time at the same output takes at least four times as many mill walls. Storage, start-up and standby power need a design.
- **Closes with:** A year of weather for one place, and a simulation of mills, shelves and batteries that go with it.

### Carbon from the air

**Calculated.** Before mill rejects the filters must catch 7.11 tonnes of carbon dioxide per car, including the gas lost in sorting. A heat pump uses the warm water to heat the filters to 100 °C. A car made of 1300 kilograms of capped diamond holds the carbon of 4.74 tonnes of carbon dioxide. Making acetylene alone takes at least 100 billion joules of work. With half the ideal efficiency for both the heat pump and synthesis, a car takes 115.8 megawatt hours of electricity in all. To hold more carbon than that electricity releases, emissions must stay below 41 grams of carbon dioxide per kilowatt hour. Synthesis gives off another 1.09 megawatts at a car a day. For cooling we draw one pair of fans. Allow 6 pairs for mill equipment and 3 more for synthesis.

- **Missing:** The same sorter handles bought and synthesized gas. Measure conversion, impurities and recovery. The calculation gives no credit for waste gas.
- **Closes with:** A pilot plant that makes a kilogram of clean acetylene from air, water and electricity.

## Beyond

### Building the first one

**Open.** A finished factory. A factory is itself one of the products you can choose.

- **Missing:** The path from today's chemistry and scanning probes to the first mill. Others have tried parts of it. Our roadmap lists what they spent and found.
- **Closes with:** Demonstrate placement in two labs with 72 successes in 100 each. Half yield over 50 independent pairs needs 98.63% per pair rounded up. One way to show that before funding a block build is a fixed test of 218 fresh placements with no failures. That gives a one-sided 95% lower bound.
