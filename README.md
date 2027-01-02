# Could a factory assemble a car every thirty seconds?

In chapter 10 of [*Radical Abundance*](https://www.amazon.com/dp/1610391136) (2013), K. Eric Drexler
imagines a factory that builds a car from blocks. Smaller rooms make those blocks from smaller blocks,
all the way down to single atoms. You can explore the factory in a browser with WebGPU.

> **This is an open problem, not a finished design.**
> *Works in calculations without heat:* one tool lays three pairs of carbon atoms side by side on diamond.
> *Fails so far:* the same at 75 °C. Only 2 of 45 trials ended right.
> *New, at 75 °C:* a whole acetylene molecule landed right in 25 of 25 trials. But there the computer led it down, and no real tool yet.
> *Wanted:* ideas and checks. Start at [where we are stuck](#where-we-are-stuck), and
> [open an issue](https://github.com/bionicles/drexler/issues).

The film delivers its first car 49 seconds after you press the button, then one every 30 seconds while stocks last.
The arms fail the load test at that speed. With blocks ready, our [calculations](docs/STRATEGIES.md)
allow five minutes between cars. Moving new blocks to the right shelves brings that to about seven minutes.
A wall twelve per cent wider than the room could supply 1.03 new cars a day if every bond closes in time. The car weighs an estimated 1,424 kg including brakes, guards and fasteners. We price the whole mass as diamond for the wall calculation. The motors, grips and closest passes still need tests.

The proposed car has a single grown frame under a skin of narrow strips. The truss members are
5 mm long and 0.43 mm thick. About 300 quarter-turn screws hold 42 replaceable parts.
The service cutaway shows 40 of them on the car, including six guards. The other two, the banks of the
proposed crash brake, are on a stand beside it. The service bay tests
the body whole. A failed body goes through the crusher and into the oven as 300 nm grains.

![Six moments of the tour: arms putting the car together, smaller chambers feeding larger ones, blocks in stock, a tool that has just laid two carbon atoms on diamond, water carrying heat away, and a grain burning in oxygen](docs/images/tour.webp)

Nobody has built this factory. We can test parts of the idea on a computer. The hardest step comes at the
smallest scale, where a tool has to add two carbon atoms to a growing diamond and let go.

### Three placements without heat

In [one calculation](crates/apm-md/data/close_row.txt), ten takers
clear a groove in a repeating slab of diamond. One tool picks up acetylene three times. Two takers take
the hydrogens each time. The tool puts carbon pairs at sites 0 and 2, then in the gap at site 1.
Only the loading wall, taker feet and tool handle are driven. No force guides a carbon into its bond.
Three new bonds form on the last press. The fourth closes on the first lift. All 275 atoms are
accounted for, and the tool recovers its original contacts. If the tool turns back early, the three
presses take 2.40, 2.66 and 2.73 nN, each calculated by itself. We aim to stay below 3 nN,
for then the seat of the tool gives way by no more than 15 pm. But the aim is a knife edge: of eight small changes, by 0.1 Å or one degree, four leave a bond open.

### With heat, it mostly fails

We repeated the last landing at 75 °C with a fast learned model, along
ten different ways. The gap between two pairs came out right in 1 of 15 trials. Otherwise the pair took hold of a
neighbour too early, or stayed tied to the tool. Beside only one neighbour, 1 of 12 landed in its place. With hydrogen on the next
place, and the tool straight, slanted, turned or held down for longer, none of 18 did.
The tool moves millions of times too fast in these trials. They show what goes wrong, not how often it
would. Here is [the list](crates/apm-md/data/trials/warm_row.txt).

### A better way in

Acetylene can keep its two hydrogens until it has landed. Then only two places on the diamond have to be bare. In 25 of 25
trials at 75 °C it landed right, beside one neighbour or between two, and it stayed when we let go. But a soft guide that
exists only in the computer led both of its ends. Without any tool, none of 36 molecules shot at the gap landed right.
Two tool heads that push from above let it slip out sideways, and a germanium tool drops it. You can watch all
of them in the molecule zoo on the website.

The learned model has an error that matters here. Before the molecule can land it has to get over a hill of energy, and the
model draws that hill 0.1 to 0.7 eV smaller than better calculations do. So molecules land more easily in
our trials than they would. It also pushes a molecule under a flat ring the wrong way, so those two heads need another test.
We are training the model on better calculations now.

### Where we are stuck

Which real tool can do what the guide does: hold a whole acetylene by both ends, push it over the hill, and let go?
The best candidate so far holds its two hydrogens between two oxygen atoms and pushes from above with an alcohol group.
In a fast, rough calculation at -23 °C it closed all four bonds and came away. We have not yet tested it warm.
Silicon could come first, where laboratories already move single atoms. Ideas are welcome.

### What else is open

How every tool gets exactly one molecule, in the right shape. How a taker gets rid of its
hydrogen without too strong a pull. The first layer, the sloping ends and the underside of a block, and how two blocks grow
together. And who makes the first tools: as far as we know, nobody can yet. Even success would give us
only solid diamond. We have no recipe for building motors, batteries, chips or tyres
atom by atom. Ordinary ones would do for a small car: by our estimate, 35 kg of motor and gear and 55 kg of battery.

### We build on others

The idea to join parts into larger parts, stage by stage, was worked out by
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
  Follow a rejected body to the crusher and a grain of diamond back to acetylene. Allow about 12 minutes at the default speed
  of 1.5×, or just over 17 minutes at normal speed. Drag the timeline or jump to a chapter. Turn the view
  with a finger or the mouse. Slide it with two fingers or the right button.
- **Build something else.** Choose a car, a drone, a cabin, a rocket, a chip, a humanoid robot or another factory.
  Double-tap a room in the picture or use **In** and **Out** on the stage map. See which pieces could come back whole.
- **Compare two factories.** Four arms place 27 parts in succession. On screen, loaded hands average 3.6 m/s.
  Half the moves peak below 7.3 m/s and half above. The fastest reach 10.3 m/s. In the second design,
  sliding shoes on nine beams bring the parts together in layers on a line moving at 1.1 m/s.
  The film shows 3.8 seconds between cars on the line. Both schedules assume ready parts and grips that hold.
- **Change what it is made of.** Blocks are mostly empty lattice. How much is solid sets weight, stiffness and
  strength, and the plan shows what that does to time, energy and raw material.
- **Plan the research.** Set a budget, and see which experiments tell most for the money. Suppose that one brings good
  news or bad, and the plan changes.
- **Try an experiment.** Each of the 24 in the plan has a test bench on the page. Press acetylene on to a tool, and see its energy on the
  way. Follow a tool through the steps of its round, and compare the barriers in earlier, smaller samples. Tear a joint of any size, or let
  heat shake a tool, and see how often it misses. The pictures and energies behind the benches are in
  [`crates/apm-md/data`](crates/apm-md/data), where a text beside each file, or the line above each picture, says what it is and by which method.
- **See it drawn differently.** Gouache, studio, electron microscope or blueprint. Light or dark follows your system.

## What is simulated, and how

| Scale | What happens | Where it comes from |
|---|---|---|
| 6.4 m to 4 µm | Four arms share 27 moves. Each of nine hatches can deliver three pieces in succession. A tray supports each piece until pickup. Fitted pads support the bottom layer | The same schedule runs at 14 scales. Each room has a third of the length and a third of the time of the room it feeds. The [load table](docs/STRATEGIES.md) covers all 14 stages |
| 6 m | The service bay keeps sound bodies and parts for the next car of the same kind. A failed body goes to the crusher. In free play, an exploded view shows each product’s proposed service boundary. | The model allows a matching spare for each part and one for the shell. A different product needs new pieces. |
| 1.3 µm to 150 nm | In three stages, moving beams hold the pieces from above and lower them into place. Pushers send the blocks on | Tests sample the paths of parts, shoes and beams, compare loads with grip strength and estimate how much heat shakes a beam. The sliding joints still need tests |
| 50 nm | Wheels clear hydrogen from a groove. Drums lay pairs of carbon atoms. More wheels cover the new row. Each layer takes 198 operations. Needles flag visible defects and three gates exchange flagged blocks for spares | The film shows 88 layers on a belt about 0.3 mm long. The tallest car piece needs 116 layers and a 0.394 mm belt. Its gates need extra clearance |
| 50 nm | Sorting wheels supply acetylene. Two tools take its hydrogen atoms in turn and leave them on germanium. Cold strips carry the surplus to separate locks for heating and pumping | The film shows three sorting rows. The calculation needs ten stages with gas returned between stages, and throws away a third of the acetylene. The design needs a seal that keeps stray molecules away from bare diamond |
| 2 nm | Three drums lay alternate carbon pairs and then fill the gap | One tool made all three placements without guidance in [a repeating slab](crates/apm-md/data/close_row.txt). GFN2-xTB gives the slab shapes and OrbMol the isolated loading and taker steps. In [short simulations with heat](crates/apm-md/data/trials), five pairs landed on bare diamond and all five damaged it. One trial on a smaller sample did no harm. With two hydrogens in the next groove, all four trials kept the carbon bonds intact, though a hydrogen moved at the rim in two. With only the working groove bare and the rim held still, both trials succeeded |
| 20 µm to 20 m | A water film takes heat from the mills. A heat pump can use some of it to free carbon dioxide from filters. Fans blow the rest away | At one new car a day the water warms from 45 to 48.3 °C. If each press has a spare set of parts waiting, the hottest mill reaches 71.1 °C, and without it 74.1 °C. Our limit is 72 °C. We draw one pair of cooling fans. Allow seven pairs for mill equipment and three for acetylene synthesis. The synthesis plant still needs a design |
| 1 nm to 5 mm | Tools remove hydrogen from matching patches before a press closes. Blocks inside a strut would stay together for good. A driver releases the complete part. | The frame calculation tests a missing member beside a window. The quarter-turn fasteners are sized with one missing from each part. The permanent bond still needs a test. The close-up shows a proposed sequence. The window cutaway uses a local spring model for load sharing. At car scale the drawing groups struts so that the openings remain visible. |
| 2 nm to 1 m | Two hydrogen-covered blocks snap together in molecular simulations. The body has a skin of narrow strips. | In the trial skin a one-millimetre cut breaks three links. Surviving strips reach 676 MPa before allowing for sharp corners. An impact could break several more. We need tests of how the strips share the load. The proposed crash brake still needs room for 1.59 m of travel |
| 300 nm to 1 nm | Oxygen burns grains of diamond at 700 °C. The film shows a section through its lock, its lining, ten centimetres of insulation and a small window | The model counts the neighbours left after oxygen opens surface bonds. Extrapolating [height loss at 600 °C](https://arxiv.org/abs/1104.5075) with the [measured temperature dependence](https://doi.org/10.1557/JMR.1990.2320) gives about 108 nm/h per face if two faces share the loss. Both measurements were in air. The rate in oxygen needs a test |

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
