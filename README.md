# Could a factory assemble a car every thirty seconds?

In chapter 10 of [*Radical Abundance*](https://www.amazon.com/dp/1610391136) (2013), K. Eric Drexler
imagines a factory that builds a car from blocks. Smaller rooms make those blocks from smaller blocks,
all the way down to single atoms. You can explore the factory in a browser with WebGPU.

**The film delivers its first car after 49 seconds, then one every 30 seconds while stocks last.**
The arms fail the load test at that speed. With blocks ready, our [calculations](docs/STRATEGIES.md)
allow five minutes between cars. Moving new blocks to the right shelves brings that to about seven minutes.
One wall of mills could make a whole set of new blocks in about a day, if its tools close every bond in time. On the ways
tried so far, they do not. We count 1,300 kg of diamond per car, with hydrogen on its surfaces. The motors, grips and closest passes still need tests.

![Six moments of the tour: arms putting the car together, smaller chambers feeding larger ones, blocks in stock, a tool that has just laid two carbon atoms on diamond, water carrying heat away, and a damaged block burning in oxygen](docs/images/tour.webp)

Nobody has built this factory. We can test parts of the idea on a computer. The hardest step comes at the
smallest scale, where a tool has to add two carbon atoms to a growing diamond and let go.

**One placement with heat.** Three calculations put the energy that binds acetylene to a germanium tip
between 1.4 and 1.6 electronvolts. In short simulations the tip can lay a pair beside a finished row
and fill a gap if hydrogen protects the next groove. Each trial starts with a prepared surface.
With only one to five trials of each kind, we cannot tell how often a tool would fail.

**Two placements without heat.** One tool runs [twice without a break](crates/apm-md/data/two_rounds.txt)
on the same piece of diamond. Each time, it picks up acetylene, gives its two hydrogens to other tools
and lays the carbon pair. We keep track of all 165 atoms, and work out the forces among those that are in contact.
The tool ends with the bonds it started with. For the second pair, two bonds close after the tool leaves, and we
had to help them over a barrier. On cuts from a deeper piece, a more accurate method finds barriers of up to 1.06
electronvolts in one gap and 1.23 in the other. At 75 °C, heat would need about 1.7 hours and 2.5 years for these. The next
drum comes after 0.85 milliseconds. But small pieces give way at their edges. In slabs that repeat without an
edge, as stiff as a real block, neither bond has to climb at any of the points that we checked: a fast method finds at most
0.034 electronvolts, and the accurate one none. By that, both bonds close in far less than a millionth of a second. A higher
point between the samples could change this, and a whole row still has to be laid that way without our help. On bare carbon, the fast model
used for the film can miss by more than an electronvolt.

**What remains.** Try both placements together with heat. Check the energy at each step with a more
accurate method. Then try a whole row, including the removal and return of hydrogen, the first layer
and the sloping ends of a block. Even success would give us only solid diamond. We have no recipe
for the materials in the motors, batteries or tyres.

**We build on others.** The idea to join parts into larger parts, stage by stage, was worked out by
[Merkle (1997)](https://doi.org/10.1088/0957-4484/8/1/005). Tools with germanium that lay pairs of carbon on this very face of diamond
were calculated by [Mann, Peng, Freitas and Merkle (2004)](https://doi.org/10.1166/jctn.2004.008) and in the third part of the same
[series](https://www.molecularassembler.com/Papers/JCTNPengFeb06.pdf) (2006), also for a pair that goes into a gap. A
[whole set of tools](https://doi.org/10.1166/jctn.2008.2531) that make each other followed in 2008. Single hydrogens were taken off diamond
with a microscope by [Bobrov and others (2003)](https://doi.org/10.1016/S0039-6028(02)02623-7), and pairs of carbon were laid on silicon by
[Cowie and others (2026)](https://arxiv.org/abs/2605.27250). A whole factory, from molecules to products, was designed by
[Phoenix (2003)](https://www.jetpress.org/volume13/Nanofactory.htm), and in more detail by
[Merkle (2026)](https://arxiv.org/abs/2612.32718). What we add is a simulation that anyone can fly through, and an open list of what fails.

**Look at the failures.** All [trials with heat](crates/apm-md/data/trials) are here, good and bad, with their settings and a script that
judges them.

[What's real?](docs/GAPS.md) describes what each calculation shows and what still needs a test.
[What would it take?](docs/ROADMAP.md) ranks the experiments by what we expect to learn per dollar.
[Can it be made?](docs/ENGINEERING.md) compares the film with a design that puts less strain on the machines.
[Three of the missing inventions](docs/STRATEGIES.md) compares ways to join blocks, hold them and lay carbon.

## What you can do

- **Take the tour.** Follow one continuous shot from the garage down to an acetylene molecule and back.
  Then watch the recycler turn a worn block into acetylene. Allow about 11 minutes at the default speed
  of 1.5×, or just over 16 minutes at normal speed. Drag the timeline or jump to a chapter. Turn the view
  with a finger or the mouse. Slide it with two fingers or the right button.
- **Build something else.** Choose a car, a drone, a cabin, a rocket, a chip, a humanoid robot or another factory.
  Double-tap a room in the picture or use **In** and **Out** on the stage map. Run the machine backwards to recycle the product.
- **Compare two factories.** Four arms place 27 parts in succession. On screen, loaded hands average 3.6 m/s.
  Half the moves peak below 7.3 m/s and half above. The fastest reach 10.3 m/s. In the second design,
  sliding shoes on nine beams bring the parts together in layers on a line moving at 1.1 m/s.
  The film shows 3.8 seconds between cars on the line. Both schedules assume ready parts and grips that hold.
- **Change what it is made of.** Blocks are mostly empty lattice. How much is solid sets weight, stiffness and
  strength, and the plan shows what that does to time, energy and raw material.
- **Plan the research.** Set a budget, and see which experiments tell most for the money. Suppose that one brings good
  news or bad, and the plan changes.
- **Try an experiment.** Each of the 24 in the plan has a test bench on the page. Press acetylene on to a tool, and see its energy on the
  way. Follow a tool through the steps of its round, push its last two bonds shut, and see how much time they need. Tear a joint of any size, or let
  heat shake a tool, and see how often it misses. The pictures and energies behind the benches are in
  [`crates/apm-md/data`](crates/apm-md/data), where a text beside each file, or the line above each picture, says what it is and by which method.
- **See it drawn differently.** Gouache, studio, electron microscope or blueprint. Light or dark follows your system.

## What is simulated, and how

| Scale | What happens | Where it comes from |
|---|---|---|
| 6.4 m to 4 µm | Four arms share 27 moves. Each of nine hatches can deliver three pieces in succession. A tray supports each piece until pickup. Fitted pads support the bottom layer | The same schedule runs at 14 scales. Each room has a third of the length and a third of the time of the room it feeds. The [load table](docs/STRATEGIES.md) covers all 14 stages |
| 6 m | In the end, two machines take turns at one dock. Each builds a car, then takes an old one apart, and builds the next from the same shelf. So nobody has to carry blocks back. In the model, a second row of shelves has a matching spare for each block that fails | Our design. Tests check that the two are never in each other's way, and that even the smallest rooms are at rest when a machine turns around. For another product, blocks would have to be sorted first |
| 1.3 µm to 150 nm | In three stages, moving beams hold the pieces from above and lower them into place. Pushers send the blocks on | Tests sample the paths of parts, shoes and beams, compare loads with grip strength and estimate how much heat shakes a beam. The sliding joints still need tests |
| 50 nm | Wheels clear hydrogen from a groove. Drums lay pairs of carbon atoms. More wheels cover the new row. Each layer takes 198 operations. Needles flag visible defects and three gates exchange flagged blocks for spares | The film shows 88 layers on a belt about 0.3 mm long. The tallest car piece needs 116 layers and a 0.394 mm belt. Its gates need extra clearance |
| 50 nm | Sorting wheels supply acetylene. Two tools take its hydrogen atoms in turn and leave them on germanium. Cold strips carry the surplus to separate locks for heating and pumping | The film shows three sorting rows. The calculation needs five stages with gas returned between stages, and throws away a third of the acetylene. The design needs a seal that keeps stray molecules away from bare diamond |
| 2 nm | A tool with two germanium atoms lays a pair of carbon atoms into the gap between two others, and then the next one | Two rounds of one tool without a break, in a learned force field (OrbMol) without heat: `crates/apm-md/scripts/two_rounds.py`. The film shows both landings of that one tool, each at a drum that does this job. In [short simulations with heat](crates/apm-md/data/trials), five pairs landed on bare diamond and all five damaged it. One trial on a smaller sample did no harm. With two hydrogens in the next groove, all four trials kept the carbon bonds intact, though a hydrogen moved at the rim in two. With only the working groove bare and the rim held still, both trials succeeded |
| 20 µm to 20 m | A water film takes heat from the mills. A heat pump can use some of it to free carbon dioxide from filters. Fans blow the rest away | At one new car a day the water warms from 45 to 48.4 °C. If each press has a spare set of parts waiting, the hottest mill reaches 70.6 °C, and without it 74.2 °C. Our limit is 72 °C. We draw one pair of cooling fans. Allow six pairs for mill equipment and three for acetylene synthesis. The synthesis plant still needs a design |
| 10 nm | Forks on a comb pull rails of bolts until their heads catch under the lips of slots, and pins drop in behind. To release a block, the pins lift and the comb pushes the rails back | Two short slices broke at the neck in simulated pulls. In a [separate slide](crates/apm-md/examples/bolt.rs), a full head moved only a fraction of the distance needed to unlock it and stayed under continuous lips. Run `BOLT_PERIODS=2 cargo run --release -p apm-md --example bolt -- slide 32 72 1 100` |
| 2 nm | Two blocks snap together and are pulled apart, straight and from one edge | Molecular dynamics for small blocks. In a hard stop, a millimetre crack at the edge of the car’s skin needs 3.86 J/m² to stop it. The 7,800 bolts on the face in the film give 4.78 J/m² if they all seat, but only 2.81 if the rails stretch as they do in our model. On small blocks such latches weigh too much. We have no design yet that surely opens them again: with every other lip moved by one layer, two bolts slid with a third of the force, and that is not enough for a whole rail. The proposed crash brake still needs room for 1.59 m of travel |
| 800 nm to 1 nm | Oxygen burns damaged blocks at 700 °C. The film shows a section through its lock, its lining, ten centimetres of insulation and a small window | The model counts the neighbours left after oxygen opens surface bonds. Extrapolating [height loss at 600 °C](https://arxiv.org/abs/1104.5075) with the [measured temperature dependence](https://doi.org/10.1557/JMR.1990.2320) gives about 108 nm/h per face if two faces share the loss. Both measurements were in air. The rate in oxygen needs a test |

The numbers in the app (times, rates, energy, atoms, error limits) come from `apm-core`, whose tests refer to the
book's claims by number: C1 to C46 in [our paraphrase of the chapter](docs/source/radical-abundance-ch10-paraphrase.md).

## How fast it is

Measured in Chrome 159 on Windows, at 23 moments of the tour that cover every kind of scene, while other programs kept both
the processor and the graphics card busy:

| | Slowest scene | Fastest scene |
|---|---|---|
| RTX 4090, 3840 × 2160, uncapped | 172 frames a second | 952 |
| RTX 4090, 2560 × 1440, uncapped | 184 | 1,009 |
| Intel UHD 770 (built into the processor), phone screen of 1170 × 2532, at 60 Hz | 45 | 57 |

At 3840 × 2160, the page drew at 85 % of the full resolution and scaled the picture up; at 2560 × 1440, it drew at 125 % and
scaled it down, for smoother edges. The slowest scenes are those that look into many small chambers at once. On the built-in
graphics, 3 of the 23 moments ran below 50 frames a second. There, the page draws at half to 85 % of the resolution, and
leaves out the smallest things. It has not been measured on a real phone, or in Safari or Firefox, yet. In Firefox 162 and WebKit 27.2 on Linux, neither of which
gave us WebGPU, only the page without the moving picture is tested: its layout, the captions, the controls and the list of gaps.

Repeat the measurement with
`cd web && bun run e2e speed`, or add `card=weak pace=screen` for the slower graphics card.

## Run it

You need [Rust](https://rustup.rs), [Bun](https://bun.sh) and [just](https://just.systems).

```sh
just setup    # once: helper tools
just build    # mesh and carve everything, compile to WebAssembly, bundle the page
just serve    # http://localhost:8080
```

`just prove` checks the proofs in `proofs/Gaps.lean` with [Lean](https://lean-lang.org): in a row that is filled pair by pair, no
order spares the tools from laying at least half of all pairs beside another.

`just` lists the rest. `just check` runs every test and lint, and `just defects` plays the tour and
looks for sudden jumps in the picture. It takes hours; `just defects from=95 to=97` searches two seconds, and
`share=0.1` leaves most of the graphics card to others. `just rigid` takes seconds, and looks for things that grow or
shrink, which no real thing does. `just clash` takes minutes, and looks for things that run into each other.
`just swaps` looks for things that turn into others where one machine hands them on to the next, and `just bare` for moments with nothing to see.

`just film` films the tour, with voice and captions, into `out/tour.mp4`; `copies=signal` adds one below
100 MB, and `workshop=2` films the two factories side by side. It needs `ffmpeg`.

## How the code is laid out

| Crate | Job |
|---|---|
| `apm-core` | The arithmetic: scaling, schedule, materials, energy, recycling, build plans, the gap ledger |
| `apm-md` | Reactive molecular dynamics, and the compact format its recordings are stored in |
| `apm-geom` | Shapes, meshes, atoms carved from diamond, machine parts, products |
| `apm-scene` | What to draw at any moment. Everything is a function of time, so the timeline can be dragged |
| `apm-render` | Drawing it with WebGPU |
| `apm-web` | The browser's way in |
| `apm-tools` | Baking, headless pictures, the defect hunter |

`web/` is the page, in plain TypeScript. `narration/script.json` is the script; `tools/narrate.py` has it spoken.

**To add a drawing style**, write one WGSL file in `crates/apm-render/src/shaders/styles/` with four small functions
and list it in `style.rs`. **To add a product**, describe its solids in `crates/apm-geom/src/products/` and add it to the
catalogue: it is then cut into blocks, scheduled, weighed and recycled like the others. **To add a scene**, implement
the `Act` trait in `crates/apm-scene/src/acts/`.

## Credits

After K. Eric Drexler, [*Radical Abundance*](https://www.amazon.com/dp/1610391136) (PublicAffairs, 2013), chapter 10. Buy the book: it says far
more than our [paraphrase](docs/source/radical-abundance-ch10-paraphrase.md) of ten of its pages. The page scans are not in this repository. The look owes much to David Goodsell's paintings of molecules and David Macaulay's
cutaway drawings. The voice is synthetic (ElevenLabs). Sources for the chemistry are listed in the
[recordings' notes](web/assets/md) and in `apm-md`.

**How it was made.** AI wrote most of the code and the texts, worked out much of the design, and ran the calculations, on the ideas and
under the direction of a human. No laboratory has checked any of it. If you find a mistake, please open an issue.

## Licence

[Apache 2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT), whichever you prefer. The book belongs to its author and publisher.
