# What's real?

<!-- Generated from crates/apm-core/src/gaps.rs by `just gaps`. Edit that file, not this one. -->

Everything the simulation shows, how well supported it is, and what would settle it. The app has the same
list under “What's real?”. C-numbers refer to the [claims table](source/radical-abundance-ch10-paraphrase.md#claims-table).

- **Demonstrated** (1): done in a laboratory or in industry.
- **Calculated** (9): follows from established physics, and a test in this repository reproduces it.
- **Simulated** (2): simulated here with a published model that has known limits.
- **Assumed** (19): a design choice of ours: plausible, but nobody has built it.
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

**Assumed.** We leave out blocks between struts. In one sample with a cut through a node, 22 of 27 pieces at stage six have separate lengths. The tray needs up to four seats.

- **Missing:** We need to hold each length and withdraw the tray after the next press closes.
- **Closes with:** Hand a loaded tray from hatch to press and measure the movement of each loose end.

### Arm motion

**Assumed.** Four arms share 27 moves. A tray supports each piece until a hand takes it. Pads rise from the bench to meet a wheel arch, a leg or a shell. The film gives the arms 30 seconds per car. Three stages in, a motor piece weighing 36.2 grams can pull at one edge of the hand with 15 megapascals. The pads cannot hold it at that speed. With full shelves we allow 5 minutes per car and a third as long at each smaller stage. The solid stem has a radius of 48 millimetres in the garage. Put a flat seat over the centre of mass where it fits. Allow for off-centre grips elsewhere. The first feeder asks the most of the pads. With the twist they need the equivalent of 4712 newtons of straight pull. We estimate they bear 6082. In the garage, peel each pair off the supported piece with 620 newtons. Pickup from the shelf takes 41 newtons at the edge.

- **Missing:** A flaw can be at most a millimetre wide and at most a tenth of a pad. We need fitted seats and side supports. At 2,400 points along the film paths we find forearms crossing into the shelf space by up to one percent of the room length. With a slimmer forearm tip, flat seats and wider turns past the ceiling rail, the sampled paths clear the garage and six sizes of feeder. The closest passes leave little room for error.
- **Closes with:** Test a loaded feeder through a whole cycle, including pickup, braking and release.

### Driving the smallest arms

**Assumed.** A steady voltage pulls the teeth back as hard as it pushes them forward. Switch four strips in turn on each of two opposed faces. At seven volts across 20 nanometres we estimate at least 10 kilopascals of thrust. The loaded sled needs 8.21, allowing one percent slip on rollers.

- **Missing:** The spark limit comes from copper across much wider gaps. Bearing losses, bending and the time to seat each tray still need tests.
- **Closes with:** Measure the thrust through a full stroke and the voltage at which the teeth spark.

### Keeping the dust out

**Assumed.** The car leaves through a gate no bigger than itself, into a sleeve that seals the gate. The sleeve opens only when the gate has shut. Then a platform moves the car aside, so that it can drive off past the recycler, which takes cars in the same way.

- **Missing:** The front of the sleeve is left out, so that you can see the car. Pumps and filters that clean it are not drawn. A used car brings its own dirt, and nothing here washes it. And machines that rub make dust of their own, inside, where no gate helps.
- **Closes with:** Count particles in a closed chamber while the arms work. Test a wash for returning cars.

### Friction and wear

**Open.** At one car a day the busiest hand makes 26.2 billion transfers in five years.

- **Missing:** Flakes of graphite a few microns wide have travelled 100 kilometres without visible wear. Silicon parts of the same size can wear out over much shorter distances. We know of no measurement of diamond on diamond at these speeds.
- **Closes with:** Slide clean, flat diamond surfaces a few microns wide against each other for several kilometres. Measure the wear.

### Machines that break

**Assumed.** A dead chamber leaves the same hole in every product. Suppose each hydrogen lost to radiation disables a mill. With belts sized for the tallest pieces, the mills weigh 5.2 kilograms. One shelf in a hundred loses its supply in 4.1 days. With a spare for every nine mills it takes 453 days.

- **Missing:** We need to find out how often a missing hydrogen matters, how quickly the machines wear and how to replace them.
- **Closes with:** Age the parts under radiation. Test whether a spare can take over without interrupting the supply.

### Joining all parts at once

**Assumed.** Each of nine hatches sends out three pieces in succession. Three beams meet each layer. Each beam has three sliding shoes that hold the pieces from above. The bottom layer lands first. Its shoes lift and the beams draw back to make room for the next layer. A conveyor takes the product through the sleeve. The line moves at 1.1 metres a second. As the gaps close, the fastest car part reaches about two. With ready parts the film delivers a car every 3.8 seconds. Tests sample the clearances between parts, shoes and beams and compare weight and acceleration with the estimated strength of the grips.

- **Missing:** The shoes need a supported tray wherever several loose lengths arrive together.
- **Closes with:** A model of one beam with its shoes, with real stiffness and grip, then a way to swap out a bad part without stopping.

## Car

### What the car is made of

**Open.** We cut the car into blocks and weigh each material from its density and how much of the block it fills. The weight changes with the design. For supply and energy estimates we use 1424 kilograms of carbon per car.

- **Missing:** The mills are designed for diamond. Nobody has a recipe for building wires, tyres, motors, batteries or computers atom by atom. Ordinary ones would do on paper: a 550 kilogram car could run on a 20 kilowatt motor and an 8 kilowatt-hour battery.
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

**Calculated.** The frame uses 5 mm struts and the skin uses crossed strips at 1 mm spacing. With a millimetre cut and a factor of 1.5 on seven loads, we need 6.86 joules per square metre at a one micrometre flaw. Pairing two sites in three gives at most 7.18.

- **Missing:** A nine millimetre slit takes the strip stress to 3.76 gigapascals against 1.38 available. A replaceable shield must stop the damage short of the load path.
- **Closes with:** Strike a guarded window rim at five joules and load the damaged panel.

### The last press

**Open.** Takers clear both faces in vacuum. A full first press removes 479376 hydrogens. At the last press attraction reaches about 5.2 nanometres. Even with a push, stretching the ends by 55 nanometres spends the spare bond energy.

- **Missing:** A metre of diamond changes length by that much in about 0.05 degrees. We need to measure what a twisted seam holds and keep water out until it closes.
- **Closes with:** Map the gaps, press two trusses at different angles and split the seam from an edge.

### Works that make the blocks

**Assumed.** Behind the stockroom, three more stages use moving beams to bring the pieces together. Pushers send the finished blocks on. The last chambers are about 150 nanometres long. If the two halves of a beam lock together as stiffly as one bar, we calculate that heat shakes it by less than an atom’s width.

- **Missing:** The press needs tests for stiffness and grip. We also need to show that a shoe can release a part without pulling it out of place.
- **Closes with:** Molecular dynamics of one beam, with real walls and a real grip.

### Scrap

**Assumed.** A row of needles checks each new layer. If a needle jumps, a flag goes up beside the block. At the end of the belt, clamps lift out flagged blocks and lower spares into their places. Scrap goes to the oven in one lane. Spares arrive in another. Tests check the timing of the lanes and the gates. Two pieces of 116 layers collide in the space drawn for 88. Put the gates of three belts one after another so only one belt needs an extra level at any point. Four loaded levels then fit in three storeys with 6.1 nanometres to spare.

- **Missing:** The film rejects two blocks in 108, five places apart. The model allows another two percent loss across the presses, since a late defect costs the whole piece.
- **Closes with:** Error rates from the first hundred placements on diamond. A tool that checks each pair and takes a wrong one off. Smaller blocks, of which fewer are spoilt.

### A stockroom that is big enough

**Assumed.** The shelves behind the hatches average 3 metres deep. Together they hold blocks for 2 cars. But demand varies across the shape of the car. For two cars the busiest shelf needs 6.4 metres of blocks. At equal depths the first missing batch comes 24.1 seconds into the film cycle. With room for only one order the first miss comes at 10.7 seconds and 45 percent of shelves run short. The mills work at the same rate everywhere. For fresh orders we allow the arms to carry about 18 percent of the new blocks up through the rooms and down to another shelf. That adds 107 seconds to the 300 seconds of assembly for a car made entirely from new blocks, giving 407 seconds in all.

- **Missing:** Size each shelf for its own orders. The film draws equal shelves, shows only their ends in detail and leaves out the transfers. The outside view also leaves out the depth of the stockroom. Another product needs a different order of blocks. We have no machine to sort them.
- **Closes with:** Route new orders through the arms with a time and a place for every transfer.

## Recycling

### Taking parts off the body

**Calculated.** Undo 302 fasteners from the outside or the cabin. At the proposed speed that takes at least 6 drivers in the film and 1 at the stock clock.

- **Missing:** One brake screw can put 42 kilonewtons into the frame. We need to spread that over about 450 nodes and leave room for a driver.
- **Closes with:** Remove and refit a wheel, a battery and a brake bank on a loaded frame.

### Whole bodies and parts on the shelf

**Assumed.** We keep a sound shell intact. It weighs 463 kilograms. Each part needs its own matching spare. The oven takes crushed rejects.

- **Missing:** A surface check misses buried cracks. Losing one shell costs the whole shell.
- **Closes with:** Hide a damaged strut, test the body and measure how long a spare takes to arrive.

### Turning crushed parts into gas

**Assumed.** In oxygen at 700 °C a carbon atom leaves as carbon monoxide. A second oxygen atom makes carbon dioxide. Water and electricity can turn that gas back into acetylene, with oxygen to spare. Extrapolating the measured height loss in air gives 108 nanometres an hour per face if two faces share the loss. A grain 300 nanometres across takes 83 minutes. How much these times spread in oxygen, nobody has measured. At one quarter solid packing the trays hold 0.384 of a car by mass. One cold rack holds another order. We stop accepting returns when there is no room. We allow a second batch time for conversion and sorting. The film shows a lock for one block at a time, a lining of two millimetres, ten centimetres of insulation, and one sapphire window, five centimetres square and as thick. Without what leaks through openings and supports, all six sides of such an oven lose 6.84 kilowatts at a skin temperature of 75 °C. Burning 42 kilograms of grown pieces daily gives 16.13 kilowatts from carbon alone. The oven consumes 113.23 kilograms of oxygen and makes 0.53 kilograms of water. To replace the blocks, add 93.05 kilograms of carbon dioxide. Synthesis takes 47.61 kilograms of water and makes 211.43 kilograms of oxygen.

- **Missing:** We count the neighbours left after oxygen opens surface bonds. An atom on a flat face may have as few neighbours as one on an edge. We cannot tell which leaves first. Measure the rate in oxygen and heat loss through the locks, window and hot gas. Remove excess heat or supply any shortfall electrically.
- **Closes with:** Burn diamond grains a few hundred nanometres wide in oxygen. Weigh what remains every few minutes.

### Reuse without wear

**Assumed.** We assume that 97% of the mass comes back in usable parts and bodies. In fifteen years one radiation estimate gives a lost hydrogen per 1127 frame blocks and a displaced atom per 267704. To lose at most two percent of the heavier motor blocks, radiation must leave fewer than 0.1675 damaging events per hundred electronvolts. Assume we capture 90% of the carbon dioxide. After sorting, 60.0% of the burnt carbon reaches the mills. Replacing the rejects takes about 5.9% of the electricity of a new carbon product at a car a day.

- **Missing:** We do not know when a missing hydrogen counts as damage. Wear and dirt can also spoil a block.
- **Closes with:** Ageing diamond faces with gamma rays: millions of years of them in a day. Neutrons, which knock out most of the atoms, take a trial of their own.

## Molecules

### Purifying the feedstock

**Assumed.** Outside the mill we assume 10 stages. Each passes three quarters of the acetylene and cuts the odds of dirt fiftyfold against its rejects. Returning rejects one stage gives 1.50 molecules in and 19.0 passes per molecule delivered. One percent dirt falls to 0.009 parts per trillion.

- **Missing:** A loaded head is still in the gas. Water or oxygen may damage it. Even gas that slips in after sorting can harm every batch. We assume that rejected strips can be repaired and their carbon recovered.
- **Closes with:** Measure each impurity through the whole dose, including gas left after heating.

### Loading the printing strip

**Open.** Each head catches its own molecule. Assume 3% of hits stick in 25 milliseconds at 10 pascals. Allow 0.2% of heads with hydrogen left and 0.1% with a wrong load. If one fault in a million passes inspection, 97.33% of strips pass and about 3.0 heads per billion arrive faulty, including dirt.

- **Missing:** Every one of these shares is assumed, none is measured. In 96 short simulated encounters no ring formed. Sixty molecules left and 36 were still undecided. A molecule that splits on the germanium binds more firmly than the ring we want, so heat cannot sort them. Equal masses can hide different bonds. A bare head can damage a taker.
- **Closes with:** Test the check blind on known faults. Print a row with checked heads and inspect the row and the takers.

### Printing on a drum

**Calculated.** A short strip carries nine heads in a row. The drum supports each one from behind. Two guides serve four mills. At 30 millimetres a second, 56.3% of their capacity is needed on a full beat. A continuous strip two nanometres thick would stretch about a third around the drum.

- **Missing:** The thin head misses its row about once in a hundred thousand attempts in the vibration estimate. A wider base looks stiff enough. A tilt of twelve degrees across the whole strip would put the outer heads nearly a nanometre out of line. Each head needs its own seat that can tilt and lock. The stops, moving guides and passage past the takers need testing.
- **Closes with:** Seat strips repeatedly within a tenth of a bond length. Measure drag, side motion and the damage from a jam.

### Handling acetylene

**Assumed.** Admit acetylene only to the cool, closed lock. Pump it away before opening the way to the mill. The diamond groove binds by only 0.039 electronvolts. A gas room on the drum leaks over 5,000 times too much through the turning door. A chain with long traps takes about 21 walls.

- **Missing:** A dilute lock still needs isolation from the supply. A jam could open a way to the mill.
- **Closes with:** Test isolation on loss of power and assess ignition along the whole supply.

### Molecular machine parts

**Assumed.** Wheels, drums and strips cut out of single crystals of diamond. Where two atoms of the surface would put their hydrogens into the same place, they pair up instead, as on real diamond. Then the outer half nanometre relaxes, in the force field of our simulations. Every carbon atom has four bonds, and no two hydrogens are closer to each other than 0.16 nanometres. The strip backing and its stops still need an atomic design.

- **Missing:** Walls, floors and belts show the pattern of an ideal crystal, and are not relaxed. A force field only finds the nearest shape that holds, and there may be better ones. The head needs a moving support. With nine heads pulling at three nanonewtons each, a solid core supported at its ends bends by about 0.44 nanometres in a beam estimate. A support every three heads brings that down to 0.006. The supports have to stay out of the way of the strip.
- **Closes with:** Check the shape of the supports through a turn. Measure the displacement at each tip under load.

## Bonding

### Adding atoms with a tool

**Simulated.** A tool lays two carbon atoms into the gap between two pairs, in a groove of diamond that has been cleared, beside a finished row. The film shows our calculation of it in the mill, where it belongs. On the flat face of diamond, one tool can pull a hydrogen off, and another can leave two carbon atoms in its place: each step works in 24 of 24 selected runs at room temperature, in a simplified model without the real atoms of the tool. But beside a finished row, none of 41 pairs bonds there as it should. That is why the factory builds on the ridged face.

- **Missing:** The runs on the flat face use a force field, which only approximates quantum mechanics. It makes it 0.8 to 1.0 eV too hard for a hydrogen to pass from one atom to another. With that put right, both steps still work in 24 of 24 runs. The tools are aligned perfectly, and a carbon atom, with its bond made as long and as soft as that of germanium, stands in for it. They move at 50 m/s, far faster than real ones. That leaves unwanted reactions, which take time, no chance to show up. With 24 runs, a failure rate of up to about 12 % could go unseen.
- **Closes with:** Quantum-chemistry checks of each step, then experiments on diamond.

### An empty space for bare diamond

**Open.** A row stays bare until it is complete. Allow 0.05 stray molecules per second per mill. With 18 volume changes for each gas and a 1.436 electronvolt hold, the busiest guide delivers about 0.013 per second to each mill.

- **Missing:** The hold is an estimate for an isolated head. Gas on the backing, leaks around doors and a strip stalled in a warm mill can use up the margin.
- **Closes with:** Pass loaded strips over clean diamond. Count molecules left behind after normal trips and stops.

### Growing a whole block

**Open.** A belt about 0.3 millimetres long carries blocks past machines that each do one job on every tile. Wheels clear a groove of hydrogen, drums lay carbon pairs and more wheels cover the new row. Each layer has 198 tool positions. Some are idle at the edges. The film shows 88 layers. The tallest piece needs 116 layers, a belt 0.394 millimetres long and room for 526176 pairs. Three drums show successive landings calculated with one tool on the same repeating piece of diamond (close_row.xyz). Ten takers clear a groove. The tool places pairs at sites 0 and 2, then fills site 1. Three new bonds form on the last press. The fourth closes on the first lift, in the same sampled step as the last contact with germanium breaks. No spring guides a carbon. The calculation tracks 275 numbered atoms and solves only the groups in contact. At one car a day the next drum arrives in 8.18 milliseconds. To close a bond in time at 75 °C as often as we need, the barrier must be below 0.66 electronvolts.

- **Missing:** That calculation leaves out heat. When the atoms shake as they do at 75 °C, a tool put the pair into the gap correctly in 1 of 15 trials. In the others the pair took hold of a neighbour too early, or stayed tied to the germanium. Beside only one neighbour, 1 of 12 pairs landed in its place, and its open side then took hold of the next bare site. With hydrogen on that site, none of 12 did. These trials use a learned force field, and the tool moves millions of times too fast. So they show what can go wrong, not how often it would. Even without heat the aim is critical. Of eight small changes, by 0.01 nanometres or one degree, four leave a bond open. Of eight ways down into the gap, one works. The tool must turn back early to stay below three nanonewtons. Then the three landings take 2.40, 2.66 and 2.73, each calculated by itself. Six pictures of the last landing were checked with a more accurate method, r²SCAN. They show a rise of 0.26 electronvolts before contact. Energies still change by up to 0.9 electronvolts with the size of the piece, so this number may move. Two of five places remain bare. No calculation has yet laid and covered a whole row, gone on to the next, or finished an end or an underside. A row has to stay bare until it is complete, for hydrogen on a pair reaches into the gap beside it and keeps the next one out. But a face that is bare all over does not hold: bonds below it open by themselves. The ends of the blocks lean, four layers out and four back. Those slopes are natural faces of diamond, and one hydrogen for each atom closes them. At the tips, some atoms take two. At the bottom of each notch, two rows of atoms face each other so closely that they bond to each other, by the learned force field, 0.16 to 0.17 nanometres apart. Each of these places was calculated by itself, but not yet a whole end. At the end of the belt, the film also makes every block up to 0.07 nanometres thicker or thinner, so that it fits its place in the product exactly. A real block can only be a whole number of layers thick, so the sizes of products would have to follow that.
- **Closes with:** Find a way to lay a pair with heat that ends right every time. Perhaps in rows without gaps, with every next place covered until it is needed. Then a whole row with its clearing and covering, the next row, and an end that turns out and back. Then a scanning probe.

### The very first layer

**Open.** An uncut piece with 88 layers has 798336 carbon atoms. We count 14784 hydrogens on the sides and 7020 on the slopes. The slopes include 2376 on tips that take two. Bonds across the notches need none. The top takes 9072 and the torn underside needs as many. That leaves 39948 on the block and 379194 hydrogen molecules to pump away.

- **Missing:** The count assumes a solid piece. We still need to reach the underside with hydrogen. The proposed rail has bare ridges 1.4 nanometres apart. Rows growing out from them meet after four layers. We checked that each pair has support in the drawing. Twice a small simulated piece came off three ridges without taking rail atoms with it. At a growing edge an open bond can grab the next support too soon. Leaving hydrogen on the edge until the next pair stands on its own avoids this in a calculation without heat. Removing that hydrogen lets the row join the pair over a rise of 0.24 electronvolts and a drop of 1.4. The wrong bond costs about as little. A tip holding one atom 0.06 nanometres aside blocked it in that model.
- **Closes with:** Grow an edge with heat. Release the piece, cover the underside and use the same rail again. Show how to make the first rail.

### Getting tools ready again

**Open.** The strip seats at the third beat. Two wheels take the hydrogens at beats four and a half and six and a half. The head lays its pair at beat nine. The strip leaves the drum and collects spare hydrogen in pairs. Local carriers supply the caps. Some heads leave bare to take hydrogen from the presses.

- **Missing:** No calculation has yet closed the round of a taker. Pulling the helper off again takes about 5.9 nanonewtons with one atom of germanium and 4.4 with one of bismuth. Held by two carbon legs, a bismuth atom should let go below three, for heat then has only 0.2 to 0.3 electronvolts left to climb. But a leg could open over 1.05 or 1.23 electronvolts, depending on the method, and 1.09 would be safe. Gas and light might free the takers without any pull. The slab test loads the head with a smooth wall, but printing needs the same ring without that push. In the gap the head comes free on the first lift without heat. With heat it often keeps its pair. Returning the second hydrogen may require a change of spin.
- **Closes with:** Follow one head through the lock, both takers, placement, hydrogen return and the next load. Measure peak handle force and check for a lone hydrogen.

### Getting hydrogen out

**Open.** The block keeps 5.00% of the incoming hydrogen. The rest rides out on the same heads. Bake at 740 kelvin for 250 milliseconds. A rate measured on germanium and extrapolated to these heads leaves 6.92 parts per million covered after cooling. Each head faces 26.0 million cycles a year.

- **Missing:** Hydrogen may bind differently to the two atoms in the head. Its carbon cage may lose hydrogen. Germanium may move. Heating a damaged load may leave carbon.
- **Closes with:** Cycle the actual heads. Count missing neighbours, lingering gas and repairs. Check that heads left bare for the presses collect their two hydrogens on the way back.

### Carbon placed by a tool, in a laboratory

**Demonstrated.** The tool copies a real idea. In 2026 a laboratory reported moving pairs of carbon atoms, one pair at a time, with a molecular tool that holds them by a germanium atom. On sites made ready for it, each step worked 84 to 97 % of the time (Cowie et al., arXiv:2605.27250). The same laboratory pulled single hydrogen atoms off silicon, and hit the intended one 41 of 52 times (arXiv:2512.24431).

- **Missing:** That was on silicon, not diamond, at 4 kelvin. On bare silicon it worked about half the time (107 of 197, arXiv:2606.13876). It is a preprint from one company, not yet confirmed by others. As far as we know, nobody has yet placed carbon on diamond with a tool.
- **Closes with:** Repeat the experiment in a second laboratory. Then try it on diamond.

### Doing it ten million times a second

**Open.** The book suggests ten million steps a second for each tool. At one car a day a drum turns about 105 times a second. It offers 944 places for strips each second. One head can come round about 0.82 times a second.

- **Missing:** Even this lower rate is beyond what a scanning probe has shown for repeated placement on diamond.
- **Closes with:** Stiff, parallel molecular mechanisms in place of single scanning-probe tips.

### The first step on the way there

**Open.** One proposal for a first factory aims at 100 milligrams a day for 325 kilowatts, using blocks of up to 1,000 atoms (Merkle, 2026, arXiv:2612.32718). Per kilogram that is about 1.69 million times our estimate of purchased electricity for new carbon blocks.

- **Missing:** Both are designs on paper. The energy comparison depends on how reliably the tools can work and how many can work together.
- **Closes with:** The first five milestones of our roadmap. None of them needs a factory.

### Almost never making a mistake

**Open.** For half the largest pieces to pass, allow one mistake in about 759112 pairs. Share that risk among unwanted reactions, bad aim, idle tools, bad loads, impurities and stray gas. Each gets one chance in 4.55 million per pair. Spread over 13 steps, that is one in 59 million per step. At 75 °C an unwanted reaction needs an extra 0.537 electronvolts. A tool allowed to miss by 0.126 nanometres needs a stiffness of 10.84 newtons per metre.

- **Missing:** That is a target. How likely a whole round is to work, and so a whole block, is not known. The thin hydrogen tools fall short. A smaller target, errors that happen together or a tool torn off its mounting could spoil many more pieces.
- **Closes with:** Quantum chemistry of every step and its side reactions, then error rates measured over long sequences.

## Energy

### Energy per kilogram

**Assumed.** We estimate that each kilogram of carbon laid gives off 175.5 megajoules. The reaction supplies 9.3. The mill uses 6.037 taker releases per carbon pair. Preparing the seams adds 1.29 megajoules per kilogram to the drive. The drive takes 142.5, the locks 15.9 and sorting 7.7. The lock bill includes 3.9 to free the gas and 9.38 to heat the strips. Purchased work for these steps is 5.54 times the book’s comparison with coal at 30 megajoules per kilogram. If springs return half the drive work, 104 megajoules of heat remain.

- **Missing:** For the three landings we count positive work at the handle, including its tilt. For each taker we add rises in energy while the drive moves the same atoms. We allow 4.8 electronvolts per pull. The cost of closing the last bonds and the heat of surface reactions need measurement. We need forces along the whole path to check the work. We allow one electronvolt per hydrogen molecule leaving germanium and assume that opposite flows return nine tenths of the heat of warming the strips. We allow one electronvolt to seat each head. With the assumed friction, a flat slide would take over ten thousand. Rolling guides with tiny contacts at the edges and one percent slip take about four. They must shed this heat all the way to the mill. The barrier to release sets the speed. Measure the heat separately. Scrap, making acetylene, water pumps, fans and construction cost extra.
- **Closes with:** A complete, step-by-step reaction sequence with computed energies.

### A twin of the line

**Assumed.** Assume 5.5 mistakes from heat per billion pairs at room temperature. With 12% more wall the model gives 1.033 new cars a day if every bond closes in time. At one a day the drums turn 105 times a second while moving. The estimated reject rate is 4.85%. Including rejects, make or buy 2430.1 kilograms of acetylene per day. The sorter sends 6885.3 kilograms back between stages, counting repeated passes. It discards 810.0 and delivers 1620.1. The pieces keep 2.09 kilograms of hydrogen and release 123.34.

- **Missing:** The wall prices all materials as grown diamond. The tested tools miss the bonding deadline, so we cannot count on this output.
- **Closes with:** Measure the error rates. Forecast a day on a small line before switching it on, then check the gauges against the forecast.

### What a car would cost

**Assumed.** The book compares the price of a car to a good dinner. At the assumed prices, 1424 kilograms of new carbon blocks take about 6000 dollars of electricity and 2358 dollars of acetylene, including gas discarded during sorting. Returning half the drive work would cut the electricity bill to about 3428 dollars.

- **Missing:** That leaves out scrap, cooling equipment, construction and labour. The colder proposal in the engineering plan adds electricity for refrigeration.
- **Closes with:** The same experiments that settle the energy, and a lighter design.

### Getting rid of the heat

**Calculated.** At one car a day the wall carries 2.53 megawatts including scrap. Water flows at 2 metres a second for 3 millimetres. It enters at 45 °C and leaves at 48.3 °C. Without waiting bays, making up the stops at this reject rate would bring the hottest tip to 74.08 °C. With one waiting set at each press the hottest tip reaches 71.10 °C at the outlet of the slowest channel. We set the speed so even a long run without stops stays below the limit. Supply and return channels are each 75 millimetres deep. The estimated variation in flow is 5.1%. If the water stops, the hottest mill reaches 75 °C in about 11.5 milliseconds. Limit normal running to 72 °C. A hexane cell with a sealed space 30 nanometres deep then lifts its lid 0.47 nanometres. Before 75 °C it can lift a one nanometre catch against ten piconewtons.

- **Missing:** We treat each column as one thermal mass and spread the work evenly. Test local heating during stops and starts. Measure losses at the junctions. The drive must take its load off the catch. Test how far the lid shakes and how quickly the drive stops.
- **Closes with:** Measure heat from the whole reaction sequence. Stop the water on a cooled test plate and measure the response.

### How many new cars can the wall supply?

**Calculated.** A new car every 30 seconds would give off 8.32 gigawatts before scrap. Printing strips alone would need 48.8 back walls. Even a 420 kilogram car needs 14. Leave a quarter of the wall for blocks and ignore pipes. At most 44 heavy cars a day could pass. The pumps impose a tighter limit. For 1424 kilograms of grown pieces daily they must draw about 1681 cubic metres a second at room temperature. Even if they catch three molecules in four, the openings need 7.93 square metres. With a separate pump face and room for pipes and scrap, a stack of plates can supply at most 1.47 new cars a day.

- **Missing:** No layout here supplies a fresh car every thirty seconds. We need to measure how well the pumps capture hydrogen and how much gets back through the locks.
- **Closes with:** Run a stack of cooled plates with the feed, return and vacuum lines in place. Measure the steady output of good blocks.

### Using the heat

**Calculated.** At one car a day including rejects, the water at the wall could warm about 1528 homes or distil up to 664 cubic metres of water a day. The filters need 3 to 7 megajoules per kilogram of carbon dioxide. The wall supplies about 27. A third option is an engine cooling the water from 48.3 °C to 45 °C against air at 20 °C. At half the ideal efficiency it would give about 106 kilowatts.

- **Missing:** These are alternative uses of the same heat. The filters need a heat pump to raise the temperature.
- **Closes with:** The full reaction sequence, and tools that are pulled by the bonds that they make.

### A power station

**Calculated.** For 1424 kilograms a day allow about 160 kilowatts for reuse, 2.74 megawatts for new carbon blocks with bought acetylene or 5.41 megawatts with carbon from the air. These are averages before scrap, cooling fans and water pumps. The oven needs heat even when no blocks arrive.

- **Missing:** Sun and wind vary. Shelves can bridge a short interruption. To run only a quarter of the time at the same output takes at least four times as many mill walls. Storage, start-up and standby power need a design.
- **Closes with:** A year of weather for one place, and a simulation of mills, shelves and batteries that go with it.

### Carbon from the air

**Calculated.** Before mill rejects the filters must catch 7.82 tonnes of carbon dioxide per car, including the gas lost in sorting. A heat pump uses the warm water to heat the filters to 100 °C. A car made of 1424 kilograms of grown diamond holds the carbon of 5.21 tonnes of carbon dioxide. Making acetylene alone takes at least 110 billion joules of work. With half the ideal efficiency for both the heat pump and synthesis, a car takes 129.8 megawatt hours of electricity in all. To hold more carbon than that electricity releases, emissions must stay below 40 grams of carbon dioxide per kilowatt hour. Synthesis gives off another 1.20 megawatts at a car a day. For cooling we draw one pair of fans. Allow 7 pairs for mill equipment and 3 more for synthesis.

- **Missing:** The same sorter handles bought and synthesized gas. Measure conversion, impurities and recovery. The calculation gives no credit for waste gas.
- **Closes with:** A pilot plant that makes a kilogram of clean acetylene from air, water and electricity.

## Beyond

### Building the first one

**Open.** A finished factory. A factory is itself one of the products you can choose.

- **Missing:** Who makes the first tools? Each head is a small cage of diamond with two atoms of germanium, on a stiff holder, at a known place. The plan needs more than a billion billion of them, all alike. As far as we know, nobody has made and mounted a single one. Our roadmap lists what others have tried, spent and found.
- **Closes with:** Demonstrate placement in two labs with 72 successes in 100 each. Half yield over 50 independent pairs needs 98.63% per pair rounded up. One way to show that before funding a block build is a fixed test of 218 fresh placements with no failures. That gives a one-sided 95% lower bound.
