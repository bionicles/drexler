# Can it be made, and who could pay for it?

<!-- Generated from crates/apm-core by `just engineering`. Edit those files, not this one. -->

A simulation can show things that nobody could ever build. This page is the guard against that. It follows the order in
which engineers work: say what is needed, change the design until it has margins, check for every part who can make it,
find a way up from what exists, count the cost, and say beforehand what would end the project.

## In short

- **As drawn, it would fail.** The film shows the book's factory. It hangs on 25 answers that nobody has yet. By our own
  estimates, it could live with about 12 of them, and it needs them all.
- **Nine changes bring that to about 20.** The two that help most are smaller first blocks, and bolts all over
  every joint. Taking five minutes for a car instead of thirty seconds costs nothing at all.
- **The hardest part is aiming.** Heat shakes every tool. What decides is how stiff it is, together with how far it may be
  off, and with all changes the chance for that is still small. Colder mills or stiffer tools help most.
- **7 of the 18 sizes of machine could be built today**, on blocks made in other ways, and 5 more would stretch
  the makers of silicon machines. That is where a company should start, because it can sell something.
- **A finished factory would be cheap, and a car would cost about $3,800 to run through it.** The money goes into the
  way there: $5.7 million to $20 million to learn whether it can work, and then perhaps $170 million to $680 million, which is little more than a guess.

## 1. From a drawing to a design with margins

Each line shows how many of the 25 answers would then probably be good enough, with all changes down to that line.

| | Change | Price | Good enough, of 25 |
| --- | --- | --- | --- |
| | The factory as drawn | | 11.7 |
| 1 | **Take five minutes, not thirty seconds**. The mills make one car a day, so a car in thirty seconds helps nobody. At a tenth of the speed, small arms need a fortieth of the force, and friction, steering and motors have ten times as much time. | None. | 13.4 |
| 2 | **Steer a thousand small arms with one computer**. Most of the smallest arms do the same thing at the same time. A thousand of them follow one command. | If one of them stops, the others do not notice. So blocks have to be checked behind every group. | 14.0 |
| 3 | **Make the first blocks 27 times smaller**. Every block is checked, and a flawed one is thrown away. A smaller block has fewer chances for a flaw, so each step may go wrong 27 times as often. And each pair may take thirty steps instead of ten. | One more stage of presses, and three times as many drums. | 15.3 |
| 4 | **Put bolts all over every joint**. As drawn, one mill in 27 makes slots, so bolts hold a ninth of a joint. With slots in all blocks along a joint, tearing it takes nine times as much energy: by our simulation of single bolts, more than a hard stop has. Faces touch only on raised pads, so most dust falls between them. | Nine times as many mills for slots and rails, and moving parts in every block. | 16.9 |
| 5 | **Give each tool a queue**. Tools ride on a belt of their own, as in the community's drawing of Drexler's arm: they are filled, checked and calmed far from the diamond, a thousand times longer than on a drum. Empty ones go round again. | A thousand times as many tools. They weigh little. | 17.4 |
| 6 | **Stand the tools on a wide base**. By our quantum chemistry, the last atoms of a tool give way by 13 N/m at worst, whether they are held by one germanium atom or two. All the rest should be so stiff that it does not add to that. | None. | 18.0 |
| 7 | **Cool the mills**. Heat is what shakes tools on to the wrong atom, and what drives wrong reactions. The table below shows what each temperature buys. | Electricity for cooling, see the table. | 18.4 |
| 8 | **Pull parts into place with tapered keys**. Cones that slide into cones, as in ordinary machines. They only have to catch. | None. | 19.0 |
| 9 | **Roll, and repair every week**. Rollers slide a hundred times less far than sliders. And the factory makes its own spare parts. | More parts, and a small arm for repairs. | 19.9 |

These numbers add up 25 separate guesses of ours. Read them as a compass and not as a forecast: they show which change is
worth more than which. We do not say how likely it is that all answers are good. That depends on how they hang together, and
nobody knows.

What is left after all changes is mostly about chemistry: whether anyone else can place carbon with a tool, whether
diamond lets go of a chosen hydrogen, and how exactly a tool has to be aimed. No drawing helps there. Only experiments do.
Should diamond refuse, silicon is worth a try: tools have taken single hydrogens off it and put carbon on it. But that would
be another factory.

### What the new design asks for

| Question | As drawn it needs | Now it needs | Chance before | Chance now |
| --- | --- | --- | --- | --- |
| Can another laboratory place carbon on silicon, too? | yes | yes | 75 % | 75 % |
| Can a tool take a chosen hydrogen atom off diamond? | yes | yes | 60 % | 60 % |
| Can a tool put carbon on diamond, where we choose? | yes | yes | 55 % | 55 % |
| How far ahead of the worst unwanted reaction is the wanted one? | at least 0.44 eV | at least 0.26 eV | 25 % | 75 % |
| How stiff is the tip of the tool? | at least 9 N/m | at least 9 N/m | 9 % | 68 % |
| How far may the tool be off? | at least 1.3 Å | at least 0.96 Å | under 1 % | 6 % |
| How often is a tool in a state in which it does not react? | at most 3.5 × 10⁻⁸ per step | at most 3.1 × 10⁻⁷ per step | 45 % | 84 % |
| How many steps does it take to add two carbon atoms? | at most 10 steps | at most 30 steps | 25 % | 89 % |
| How high is the barrier to get acetylene on to a tool? | at most 0.87 eV | at most 1 eV | 86 % | over 99 % |
| How often does a pocket come round empty? | at most 0.007 per turn | at most 0.21 per turn | 68 % | over 99 % |
| How often does a stray molecule reach an open tool? | at most 3.5 × 10⁻⁷ per step | at most 9.5 × 10⁻⁶ per step | 58 % | 79 % |
| How much heat does bonding give off? | at most 96 MJ/kg | at most 190 MJ/kg | 73 % | 98 % |
| How much energy does it take to tear a joint with latches? | at least 4.3 J/m² | at least 4.3 J/m² | under 1 % | 58 % |
| How strongly do two clean, flat diamond faces hold each other? | at least 0.027 J/m² | at least 2.7 × 10⁻⁴ J/m² | 79 % | over 99 % |
| How many particles land on a square metre of joint? | at most 1 per m² | at most 1,000 per m² | 9 % | 87 % |
| How exactly does a part of a millimetre fall into place? | at most 2 × 10⁻⁷ m | at most 2 × 10⁻⁶ m | 42 % | 95 % |
| How hard do sliding diamond faces resist? | at most 230,000 Pa | at most 23 million Pa | 61 % | 95 % |
| How far can a part slide before it wears out? | at least 78 km | at least 0.78 km | 73 % | 96 % |
| How often can a germanium crystal take hydrogen up and give it off as gas before it is worn? | at least 110 million rounds | at least 110 million rounds | 19 % | 19 % |
| How hard can a gripper hold that can also let go? | at least 1.5 million Pa | at least 31,000 Pa | 13 % | 81 % |
| How hard can a small electric motor push? | at least 110,000 Pa | at least 2,300 Pa | 27 % | 97 % |
| How much energy does it take to steer one arm through one movement? | at most 4.6 × 10⁻¹³ J | at most 4.6 × 10⁻⁹ J | 21 % | 97 % |
| How often does one of the smallest chambers break? | at most 0.38 per year | at most 1.6 per year | 79 % | 92 % |
| How many flaws does radiation leave in a block? | at most 0.26 per 100 eV | at most 1.3 per 100 eV | 68 % | 90 % |
| How well does heat cross a stack of small parts? | at least 0.013 W/(m·K) | at least 0.013 W/(m·K) | 97 % | 97 % |

### How cold should the mills be?

Cold makes tools steadier and wrong reactions rarer. But the wanted reactions get slower, too. At each temperature, a
wanted step may have no higher barrier than this if it is to happen in a microsecond. A tool that presses can lower it.

| Mills at | Good enough, of 25 | Barrier of a wanted step, at most | Electricity for cooling, for each car |
| --- | --- | --- | --- |
| 300 K | 19.5 | 0.35 eV | $0 |
| 250 K | 19.7 | 0.29 eV | $570 |
| **200 K** | 19.9 | 0.23 eV | $1,400 |
| 150 K | 20.2 | 0.17 eV | $2,800 |
| 100 K | 20.4 | 0.12 eV | $5,700 |
| 77 K | 20.5 | 0.09 eV | $8,200 |

## 2. Who can build which part today?

The factory is one machine in 18 sizes. Each size can be tested by itself, because it needs nothing from the smaller
ones but blocks.

| Sizes | Chambers | Parts they join | Who could build it | What is missing |
| --- | --- | --- | --- | --- |
| 5 | 6.4 m to 7.9 cm | 1.3 m to 1.6 cm | Any builder of robots | Nothing. Seating parts to a micron at this pace is hard, and worth money by itself. |
| 2 | 2.6 cm to 8.8 mm | 5.3 mm to 1.8 mm | Makers of small robots and of machines that place electronic parts | Hands that pick up and let go without glue or suction, in vacuum. |
| 5 | 2.9 mm to 36 µm | 594 µm to 7.3 µm | Foundries for microscopic machines in silicon | Arms with several joints, and parts that do not stick or wear. Nobody has put 27 parts together at this size. |
| 3 | 12 µm to 1.3 µm | 2.4 µm to 272 nm | Single pieces, carved with beams of ions | Everything that moves and lasts. From here down, it is cheaper to have parts made by the mills. |
| 3 | 446 nm to 50 nm | 91 nm to 0.15 nm | Nobody | Tools that build with atoms. |

So it can be built from both ends:

- **From the top, now.** A chamber that joins 27 parts without glue or screws, checks every joint, and takes the product
  apart again is useful with blocks of aluminium or silicon. Each smaller size is a product of its own, and pays for the
  next.
- **From the bottom, one atom at a time.** This is the part that may turn out to be impossible, and so the first
  $5.7 million to $20 million go there.
- **They meet at blocks of half a micron.** Until mills exist, blocks of that size can be etched in silicon. They are
  far too dear for a car, and good enough to test every machine that handles them.

### Rules for every part

1. **Made of what the factory makes.** Carbon and hydrogen only. The exceptions are bought: water, a coolant for the cold
   mills, and about 3.1 kilograms of germanium at the tips of all tools.
2. **Small enough to be checked.** Nothing goes in that has not passed the gauge. What fails is thrown away, not mended.
3. **Can be taken out again.** Every part is held by latches, so that the machine can replace its own.
4. **No part does its job alone.** Two mills for every one that is needed, and repairs every week.

## 3. The way up from one tool

| With | Make | Atoms | Takes at least | Mistakes allowed | Before the next step gets money |
| --- | --- | --- | --- | --- | --- |
| One tool, moved by a person | A small block, three layers high | 100 | 8.3 hours | 1 in 100 | 72 of 100 pairs stay where they were put, in each of two laboratories. If four in five do, both see that 19 times in 20. |
| One tool, moved by a program, with tools that are filled again | A bearing that turns | 10,000 | 2.8 hours | 1 in 7,000 | One tool used 100 times. A bearing that turns 1,000 times. |
| Ten thousand tools on one chip | The parts of a first arm | 10 million | 2.8 hours | 1 in 10,000 | A thousand pieces of 10,000 atoms each, every one of them checked, fit together and move. |
| One arm with a belt of tools | Another arm like itself | 10 million | 2.8 hours | 1 in 100,000 | It makes a second arm before it breaks, and that one works. |
| An arm that was made by an arm | A third one | 10 million | 2.8 hours | 1 in 100,000 | The third works as well as the first, and nothing in it comes from a laboratory: all of its atoms came in as gas, those of its tools as well. From here on, numbers double. |

The speeds behind the times are what we would ask for. Nobody has reached them. The last step is the one that counts: an
arm that can make the parts of another arm. It has about 10 million atoms, and at a thousand atoms a second that takes
2.8 hours. If a tenth of its time goes into placing atoms, 69 doublings lead from there to the
150 kilograms of such machines that a car a day needs. That would take about 80 days.

## 4. What it costs

| For each car | |
| --- | --- |
| Acetylene | $1,400 |
| Electricity for bonding | $990 |
| Electricity for cooling the mills to 200 kelvin | $1,400 |
| The factory itself: about 2100 kilograms of the same material, worn out after 1826 cars | $3 |
| **Together** | **$3,800** |

Rent, people, safety, insurance and profit come on top, and so does paying back what the way there has cost.

| For the way there | |
| --- | --- |
| All experiments in [What would it take?](ROADMAP.md) | $5.7 million to $20 million |
| From there to a first machine that makes one of its own parts | $170 million to $680 million |

## 5. When to stop

Each of these ends the project, or at least the part that hangs on it. They are written down now, so that nobody can talk
them away later.

- Nobody else can place carbon on silicon with a tool.
- Fewer than 30 of 100 chosen hydrogen atoms come off diamond after two years, and silicon does no better.
- Fewer than 20 of 100 chosen places take carbon, with two different tools.
- In quantum chemistry, no way to lay carbon next to a finished row leaves more than 95 of 100 bonds right.
- A joint with latches tears at less than 4 joules per square metre.
- A chamber the size of a matchbox can't work for a day without help.
