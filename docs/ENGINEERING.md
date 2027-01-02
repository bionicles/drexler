# Can it be made, and who could pay for it?

<!-- Generated from crates/apm-core by `just engineering`. Edit those files, not this one. -->

## In short

- **The film fails the load test.** The arms finish a car every 30 seconds on screen. Our estimates
  suggest that the design meets about 10 of 25 requirements. It needs all of them.
- **Eight changes bring that to about 15.** A grown seam still needs a fracture test.
  Smaller blocks reduce scrap. Slower arms mean fewer cars per hour from stock.
- **Aiming is still hard.** Heat shakes the tools. We need to measure how far each tip can miss and still
  make the right bond. A stiffer support could help.
- **7 of the 18 sizes look within reach today.** Another 5 would stretch the makers of silicon
  machines. A workshop could start by testing one chamber with parts made elsewhere.
- **Gas and electricity add up to about $8,400 per car.** Vacuum equipment, hall and crew cost far more.
  As planned, a car a day would lose money. The first experiments could cost $5.7 million to $20 million.
  The next steps might cost $170 million to $680 million. We have no construction budget for a working factory.

## 1. From a drawing to a design with margins

We count 1,424 kilograms of new carbon blocks per car. The load calculation gives the arms 300 seconds
between cars with the blocks in place. Moving blocks between shelves brings that to 407 seconds.
Supplying those blocks takes about a day on one wall of mills. The design below is a separate proposal.
We have yet to show that its extra tools and belts fit.

Each row includes all the changes above it. The last column adds up the estimated chances of meeting the
individual requirements. It cannot tell us the chance of meeting them all together.

| | Change | Price | Good enough, of 25 |
| --- | --- | --- | --- |
| | The factory as drawn | | 9.8 |
| 1 | **Allow five minutes per car**. Keep the order of the moves. At a tenth of the speed, acceleration takes a hundredth of the force. The hand still has to hold the weight. Give it a flat seat over the centre of mass wherever the pads fit. Use a solid stem 48 millimetres in radius in the garage, scaled down with the hand. | Fewer cars per hour from stock. | 10.6 |
| 2 | **Steer a thousand small arms with one computer**. Most of the smallest arms do the same thing at the same time. A thousand of them follow one command. | If one of them stops, the others do not notice. So blocks have to be checked behind every group. | 11.2 |
| 3 | **Make the first blocks 27 times smaller**. Divide each block into 27 pieces and check each one. For the same yield, a pair can go wrong about 27 times as often. Share that allowance among 30 steps per pair, up from 13. | One more stage of beams and sliding shoes, and more than twice as many drums. | 12.2 |
| 4 | **Prepare the whole strut end**. Remove hydrogen from both ends in a vacuum press. Aim to pair two sites in three. | The body can only be reused whole. | 12.3 |
| 5 | **Give each tool a queue**. Add waiting places in the lock. Give the ring a thousand times as long to close before inspection. | A thousand batches waiting at the lock, plus space to check them. | 12.7 |
| 6 | **Stand the tools on a wide base**. The tip alone can reach a stiffness of 13 N/m in our calculations. Make its support stiff enough to keep most of that advantage. | None. | 13.0 |
| 7 | **Align the ends locally**. Measure the residual gap and move each support separately before pressing. | A separate actuator and position measurement for each support. | 13.5 |
| 8 | **Roll, and repair every week**. Allow one percent slip on rollers. On small sleds, two motors pull from opposite sides. Four sets of teeth take turns pushing. Provide a second set of mills and make spare parts on site. | More parts, and a small arm for repairs. | 14.6 |

### What the two designs require

The [research plan](ROADMAP.md) includes separate tests of a frame joint and a single motor. Here the car's
skin sets the tear test. The motor must accelerate the whole sled and overcome friction. The grip must carry
an off-centre load. The chemical limits allow for 526,176 pairs in the tallest piece and a mill as hot as
75 °C before shutdown.

Both designs run their mills warm. Cold would steady the tools, but also hold back the steps that heat has to
finish: closing a ring, landing a molecule, letting go of hydrogen. And it would take more electricity than all the rest.

| Question | Film design | Proposed design | Chance for film design | Chance for proposal |
| --- | --- | --- | --- | --- |
| Can another laboratory place carbon on silicon, too? | yes | yes | 75 % | 75 % |
| Can a tool take a chosen hydrogen atom off diamond? | yes | yes | 60 % | 60 % |
| Can a tool put carbon on diamond, where we choose? | yes | yes | 55 % | 55 % |
| How much higher is the energy barrier for the easiest unwanted reaction? | at least 0.537 eV | at least 0.463 eV | 10 % | 21 % |
| How stiff is the tip of the tool? | at least 10.8 N/m | at least 10.8 N/m | 3 % | 30 % |
| How far can the tip miss its target and still work? | at least 1.26 Å | at least 1.17 Å | under 1 % | 1 % |
| How often is a tool too excited to react? | at most 1.7 × 10⁻⁸ per step | at most 2 × 10⁻⁷ per step | 39 % | 83 % |
| In how many steps for each pair of carbon atoms can a mistake spoil the block? | at most 13 steps | at most 30 steps | 50 % | 96 % |
| How high is the barrier for a molecule already caught to close its ring on the head? | at most 0.592 eV | at most 0.77 eV | 30 % | 50 % |
| How often does a checked head carry a wrong load or none? | at most 1.7 × 10⁻⁸ per turn | at most 4.6 × 10⁻⁷ per turn | 6 % | 13 % |
| How much gas follows a strip into the mill? | at most 7.9 × 10⁻¹⁰ per pair | at most 2.1 × 10⁻⁸ per pair | 34 % | 50 % |
| How much heat do the mills and their equipment give off per kilogram of carbon? | at most 179 MJ/kg | at most 358 MJ/kg | 97 % | over 99 % |
| How much energy per unit area does it take to split a grown diamond seam? | at least 6.86 J/m² | at least 6.86 J/m² | under 1 % | 7 % |
| How strongly do two clean, flat diamond faces hold each other? | at least 0.004 J/m² | at least 0.004 J/m² | over 99 % | over 99 % |
| How many particles land on a square metre of joint? | at most 1 per m² | at most 1 per m² | 9 % | 9 % |
| How accurately can a millimetre-sized part settle into place? | at most 5 × 10⁻⁸ m | at most 5 × 10⁻⁷ m | 19 % | 68 % |
| How much friction per unit area do sliding diamond surfaces produce? | at most 130,000 Pa | at most 13 million Pa | 53 % | 94 % |
| How far can a part slide before it wears out? | at least 78 km | at least 0.78 km | 73 % | 96 % |
| How many heating cycles can the same printing head survive? | at least 26 million rounds | at least 26 million rounds | 27 % | 27 % |
| How firmly can a gripper hold a part and still release it? | at least 55.5 million Pa | at least 1.12 million Pa | under 1 % | 16 % |
| How much thrust can a small motor deliver per unit area? | at least 821,000 Pa | at least 8,210 Pa | 6 % | 83 % |
| How much energy does it take to steer one arm through one movement? | at most 4.6 × 10⁻¹³ J | at most 4.6 × 10⁻⁹ J | 21 % | 97 % |
| How often does one of the smallest chambers break? | at most 0.38 per year | at most 1.65 per year | 79 % | 92 % |
| How many flaws does radiation leave in a block? | at most 0.167 per 100 eV | at most 0.835 per 100 eV | over 99 % | over 99 % |
| How well does heat cross a stack of small parts? | at least 0.347 W/(m·K) | at least 0.347 W/(m·K) | 37 % | 37 % |

## 2. Who can build which part today?

The factory is one machine in 18 sizes: 14 rooms with arms, three with beams, and the mills. Each size can be tested by itself, because it needs nothing from the smaller
ones but blocks.

| Sizes | Chambers | Parts they join | Who could build it | What is missing |
| --- | --- | --- | --- | --- |
| 5 | 6.4 m to 7.9 cm | 1.3 m to 1.6 cm | Any builder of robots | Nothing. Seating parts to a micron at this pace is hard, and worth money by itself. |
| 2 | 2.6 cm to 8.8 mm | 5.3 mm to 1.8 mm | Makers of small robots and of machines that place electronic parts | Hands that pick up and let go without glue or suction, in vacuum. |
| 5 | 2.9 mm to 36 µm | 594 µm to 7.3 µm | Foundries for microscopic machines in silicon | Arms with several joints, and parts that do not stick or wear. Nobody has put 27 parts together at this size. |
| 3 | 12 µm to 1.3 µm | 2.4 µm to 272 nm | Single pieces, carved with beams of ions | Everything that moves and lasts. From here down, it is cheaper to have parts made by the mills. |
| 3 | 446 nm to 50 nm | 91 nm to 0.15 nm | Nobody | Tools that build with atoms. |

Two experiments could bring the ends of the size range closer together.

- **From the top, now.** A chamber could assemble 27 supported pieces and check every seam before fitting the removable parts.
- **From the bottom, one atom at a time.** Try to place a pair of carbon atoms on diamond. Even this first step
  could fail.
- **They meet at blocks of half a micron.** Until mills exist, blocks of that size can be etched in silicon. They are
  far too dear for a car, and good enough to test every machine that handles them.

### What the estimate assumes

The machines would make their own carbon parts. At one car a day, including rejected blocks,
one wall needs about 0.129 kilograms of germanium in the printing heads. Allow 5.5 kilograms
for two sets with the longer queue, each sized for that daily output. The heads carry hydrogen back.
The estimate excludes spare strips outside the lock and germanium on takers.
Gauges would reject faulty blocks. Arms replace complete assemblies. A failed body goes to the crusher. We allow two sets of mills and weekly repairs.

## 3. The way up from one tool

| With | Make | Atoms | Takes at least | Mistakes per atom for half yield | Before the next step gets money |
| --- | --- | --- | --- | --- | --- |
| One tool, moved by a person | A small block, three layers high | 100 | 8.3 hours | 1 in 145 | Demonstrate placement in two labs with 72 successes in 100 each. Half yield over 50 independent pairs needs 98.63% per pair rounded up. One way to show that before funding a block build is a fixed test of 218 fresh placements with no failures. That gives a one-sided 95% lower bound. |
| One tool, moved by a program, with tools that are filled again | A bearing that turns | 10,000 | 2.8 hours | 1 in 7,214 | One tool used 100 times. A bearing that turns 1,000 times. |
| Ten thousand tools on one chip | The parts of a first arm | 10 million | 2.8 hours | 1 in 14,428 | A thousand pieces of 10,000 atoms each, every one of them checked, fit together and move. |
| One arm with a belt of tools | Another arm like itself | 10 million | 2.8 hours | 1 in 144,271 | It makes a second arm before it breaks, and that one works. |
| An arm that was made by an arm | A third one | 10 million | 2.8 hours | 1 in 144,271 | The third works as well as the first, and nothing in it comes from a laboratory: all of its atoms came in as gas, those of its tools as well. From here on, numbers double. |

These are target speeds. The crucial step is an arm that makes parts for another arm. At a thousand atoms a
second, placing 10 million atoms takes 2.8 hours. If the arm spends a tenth of its time placing atoms, a copy
takes 27.8 hours. A car a day then needs 1648 kilograms of these machines. Starting from one arm,
that takes 72.8 doublings, or about 84 days if every copy works.

## 4. What it costs

| For each car | |
| --- | --- |
| Acetylene | $2,400 |
| Electricity for the drive, hydrogen, sorting and motion | $6,000 |
| Allowance for 2100 kilograms of factory structure spread over 1826 cars | $7 |
| **Together** | **$8,400** |

The table charges for the gas the sorter discards. It values the structure at the same price per kilogram as the blocks. It leaves out scrap, fans, water pumps,
labour, rent, safety, insurance and the cost of developing the machine.

It also leaves out the vacuum equipment, the hall and the crew. They cost more than all of this. The next chapter counts them.

| For the way there | |
| --- | --- |
| All experiments in [What would it take?](ROADMAP.md) | $5.7 million to $20 million |
| From there to a first machine that makes one of its own parts | $170 million to $680 million |

## 5. Would it earn money?

Everything here supposes that the machine works, which nobody has shown. It leaves out tax, the cost of development
and the mills themselves, which the line is meant to make.

**Cars, as planned: no.** One car a day would lose about $20 million a year.

| For each car, one a day | Best | Likely | Worst | From |
| --- | --- | --- | --- | --- |
| **Sales**, after the dealer's share | $48,000 | $48,000 | $48,000 | published |
| Acetylene | −$2,500 | −$2,500 | −$2,500 | our model |
| Electricity | −$6,300 | −$6,300 | −$6,300 | our model |
| Motors, battery, chips, tyres, glass, seats: bought | −$5,000 | −$10,000 | −$15,000 | guess |
| Warranty, selling, shipping, office | −$2,900 | −$4,100 | −$5,800 | published, guess |
| **Left after the costs of each car** | $32,000 | $25,000 | $19,000 |  |
| Vacuum equipment, which grows with the output | −$12,000 | −$54,000 | −$480,000 | guess |
| Hall, cooling and power supply | −$5,200 | −$10,000 | −$21,000 | guess |
| Crew around the clock | −$11,000 | −$17,000 | −$28,000 | guess |
| **Profit for each car** | $3,500 | −$56,000 | −$510,000 |  |
| **Profit in a year** | $1.3 million | −$20 million | −$190 million |  |

More cars do not help, because the vacuum equipment grows with the output. In a factory of any size it has to cost
less than $49 million for each car a day. We expect $100 million. Nine tenths of that are surfaces that catch stray gas, at a guessed
$100 a square metre. We charge 19 percent of the price of all equipment each year for interest, wear, repairs and insurance.

**Plain diamond: perhaps.** The same factory could sell the 520 tonnes as diamond. It would have to fetch 67 dollars
a kilogram. Powder recovered from old tools fetches 180, and imported powder 1050.

| Profit in a year | Best | Likely | Worst |
| --- | --- | --- | --- |
| Diamond at 180 dollars a kilogram | $77 million | $56 million | −$110 million |
| Diamond at 1050 dollars a kilogram | $520 million | $490 million | $310 million |

At the lower price, 214 kilograms a day would pay for everything. Two things stand against it. The whole output would be 17 percent
of all the industrial diamond made in the world, so the price would fall. And our blocks are only 30 nanometres long. Powder for
grinding needs larger grains, so the blocks have to be joined first.

Before the first sale, the development has to be paid: $170 million to $680 million.

## 6. When to stop

Each result below would end the part of the project that depends on it.

- Nobody else can place carbon on silicon with a tool.
- Fewer than 30 of 100 chosen hydrogen atoms come off diamond after two years, and silicon does no better.
- Fewer than 20 of 100 chosen places take carbon, with two different tools.
- In quantum chemistry, no way to lay carbon next to a finished row leaves more than 95 of 100 bonds right.
- A grown seam with a micrometre crack at the edge takes less than 6.86 joules per square metre to tear.
- A chamber the size of a matchbox can't work for a day without help.
