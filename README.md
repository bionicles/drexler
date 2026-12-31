# Could a factory put a car together in thirty seconds?

An interactive, narrated simulation of the factory in chapter 10 of K. Eric Drexler's *Radical Abundance*
(2013): a machine the size of a one-car garage that builds a car from blocks, made of blocks, made of blocks,
all the way down to single atoms. It runs in a browser, on a phone, with WebGPU.

Thirty seconds is how long it would take to put blocks together that were made before. The mills behind them would need a day for the
blocks of a car.

![Six moments of the tour: arms putting the car together, smaller chambers feeding larger ones, blocks in stock, a tool pulling a hydrogen atom off diamond, water carrying heat away, and a damaged block turning into gas](docs/images/tour.webp)

Nobody has built this factory, and we cannot show yet that it would work. It is a proposal that is being tested on a computer, piece by
piece. What we have so far:

- **Holds up in calculation:** a tool with two germanium atoms holds acetylene firmly (1.5 to 1.7 electronvolts, by three methods). In
  short simulations with heat, it lays pairs of carbon beside a finished row of diamond, and into gaps if hydrogen protects the
  groove next door. These are single trials on surfaces that were prepared for them, 1 to 5 of each kind.
- **Holds up without heat:** one tool goes through its [whole round](crates/apm-md/data/whole_round.txt) without a break, in a learned force
  field. It picks up acetylene, loses both hydrogens to two takers, lays the pair with all four bonds right, and is empty again with the
  bonds that it had before.
- **Not shown:** the same round with heat, twice in a row, and by a more accurate method at every step. A row that is laid pair by pair, the
  first layer, the corners of a block, and how rare mistakes are.
- **No recipe at all:** anything but solid diamond, such as motors, batteries or tyres.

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

Every part of the simulation says how sure we are of it, in [What's real?](docs/GAPS.md), which the app shows too. What to measure first,
what that costs and when to stop is in [What would it take?](docs/ROADMAP.md) How the design has to change to have margins, and who could
build which part today, is in [Can it be made?](docs/ENGINEERING.md) Rival ideas for a latch and for a way to lay carbon go through the same
tests in [Two of the missing inventions](docs/STRATEGIES.md). If you find an error, please open an issue: that helps more than praise.

## What you can do

- **Take the tour.** Fifteen minutes and not a single cut: from the garage along a shelf of blocks down to one acetylene
  molecule and back, and then through the recycler until a worn-out block is acetylene again. It has a voice, captions that follow it word by
  word, and a timeline you can drag. The map leads to every chapter. Turn the picture with a finger or the mouse, and slide it with
  two fingers or the right button.
- **Build something else.** A car, a drone, a cabin, a rocket, a chip for artificial intelligence, a humanoid robot, or another factory. Look closer, up to the last of its
  fourteen or so nested stages. Tap a box twice, or once on the map, and you are in it. Run it backwards to recycle what you made.
- **Compare two factories.** Next to the book's, whose arms place 27 parts one after another, stands our own design,
  a line that joins them all at once while they move. At the same part speed it finishes a car every 3.8 seconds
  instead of 30. The plan says what that costs.
- **Change what it is made of.** Blocks are mostly empty lattice. How much is solid sets weight, stiffness and
  strength, and the plan shows what that does to time, energy and raw material.
- **Plan the research.** Set a budget, and see which experiments tell most for the money. Suppose that one brings good
  news or bad, and the plan changes.
- **Try an experiment.** Each of the 24 in the plan has a test bench on the page. Press acetylene on to a tool, and see its energy on the
  way. Follow a tool through its whole round, picture by picture, with energies from quantum chemistry. Tear a joint of any size, or let
  heat shake a tool, and see how often it misses. The pictures and energies behind the benches are in
  [`crates/apm-md/data`](crates/apm-md/data), where a text beside each file, or the line above each picture, says what it is and by which method.
- **See it drawn differently.** Gouache, studio, electron microscope or blueprint. Light or dark follows your system.

## What is simulated, and how

| Scale | What happens | Where it comes from |
|---|---|---|
| 6 m to 3 µm | 14 nested stages of chambers, each a third the size of the one before | One schedule for 27 parts and four arms, solved once and used at every scale (`apm-core`) |
| 6 m | In the end, two machines take turns at one dock. Each builds a car, then takes an old one apart, and builds the next from the same shelf. So nobody has to carry blocks back | Our design. Tests check that the two are never in each other's way, and that even the smallest rooms are at rest when a machine turns around. For another product, blocks would have to be sorted first |
| 1.3 µm to 150 nm | Three stages without arms make the microblocks: tongues, presses, pushers | Our design. Tests check that nothing collides, and that rods, tongues and walls are stiff enough by calculation |
| 50 nm | Blocks grow on a belt 0.07 mm long. Every drum of tools does one thing in one place of each tile: it lays two carbons, or closes the finished top with a hydrogen. Takers on two wheels beside each drum pull the hydrogens off the acetylene, and leave them on crystals of germanium. 36 drums make a layer, 6 more close its sides, and 88 layers make a block. Behind each layer, needles feel for mistakes, and at the end, blocks that have one are taken out; wheels sort the molecules | Drawn to scale on the lattice of diamond. Wheels, drums and rollers are cut from one crystal each, and relaxed in the force field of our simulations (`apm-md`), so that every atom has its bonds and its room. Flat walls show the pattern of an ideal crystal |
| 2 nm | A tool with two germanium atoms lays a pair of carbon atoms into the gap between two others | Fast, approximate quantum mechanics (GFN2-xTB) at 300 K, `crates/apm-md/scripts/lay_pair.py`, judged by `audit_trials.py`. Beside a finished row, 5 of 5 pairs that are laid first are right. In the gaps between them, the tool has to be turned by the right angle. Then 6 of 6 are right without heat. With heat, a bare face does not work on the larger piece of diamond: 5 of 5 pairs find their places, but each time a bond opens below. On a smaller piece, 1 of 1 went well. With hydrogen on two atoms of the next, empty groove, 5 of 5 pairs are right, and all bonds between carbons stay whole. In two of these, a hydrogen at the rim moved. If all of the face keeps its hydrogen, and only the groove that is being filled is cleared, 2 of 2 are right. Other places have only been tried with shortcuts, such as heavy hydrogen and fast tools. With these, most places at the ends of rows work, but 1 of 4 in the gaps: see [What's real?](docs/GAPS.md) The film shows that one, on a drum that does this job. The last frame stays for a moment, until the pair counts as part of the block |
| 2 nm | A whole layer of diamond on one tile: 36 pairs of carbon atoms on bare ridges | Reactive molecular dynamics in this repository (`apm-md`), checked against LAMMPS and published tables. Each pair is put in its place and left to settle at 300 K. In 13 of the 36 states in between, some atoms at the open end of a row have a wrong bond, and it ends in diamond. It does not show that tools can do it |
| 20 µm to 20 m | Heat leaves with a film of water behind the mills. Outside, it helps filters to give up the carbon dioxide that they have caught from the air, and two fans blow the rest away | Conduction and flow, in closed form and simulated, and sums for the fans, the filters and the electricity (`apm-core`). What turns the carbon dioxide into acetylene is not designed |
| 10 nm | Bolts on rails latch blocks of 0.3 µm or more together, in the factory. Mills make them: slots where tools come empty, and rails that a chain slides into the blocks. In the recycler, a key pushes the rails aside, and the block comes off | Our design. One bolt was pulled until it broke, and slid out of its slot, in molecular dynamics (`cargo run --release -p apm-md --example bolt`). A whole row with some bolts missing is a calculation (`crates/apm-md/scripts/latch_row.py`) |
| 2 nm | Two blocks snap together, and are pulled apart again, straight and from one edge | Molecular dynamics. Larger joints open as cracks (`apm-core`): most arms are strong enough for that, but without latches such joints are too weak for a car |
| 800 nm to 1 nm | Damaged blocks wear away in glowing hydrogen, from their corners and edges, atom by atom | Kinetic Monte Carlo on the lattice for one corner: the fewer neighbours hold an atom, the sooner it leaves. The order in which atoms leave comes from that rule. The pace is a choice within what experiments show, 3 to 100 nm an hour |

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

After K. Eric Drexler, *Radical Abundance* (PublicAffairs, 2013), chapter 10. The page scans are not in this
repository; the paraphrase is ours. The look owes much to David Goodsell's paintings of molecules and David Macaulay's
cutaway drawings. The voice is synthetic (ElevenLabs). Sources for the chemistry are listed in the
[recordings' notes](web/assets/md) and in `apm-md`.
