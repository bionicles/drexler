# A factory that makes a car in thirty seconds

An interactive, narrated simulation of the factory in chapter 10 of K. Eric Drexler's *Radical Abundance*
(2013): a machine the size of a one-car garage that builds a car from blocks, made of blocks, made of blocks,
all the way down to single atoms. It runs in a browser, on a phone, with WebGPU.

![The factory, the dive, the molecular mill and a carbon dimer being placed on diamond](docs/images/tour.webp)

Nobody has built this factory. Every part of the simulation says how sure we are of it: see
[What's real?](docs/GAPS.md), which the app shows too.

## What you can do

- **Take the tour.** Five minutes, with a voice, captions that follow it word by word, and a timeline you can drag.
- **Build something else.** A car, a drone, a cabin, a rocket, or another factory. Look closer, up to the last of its
  fourteen or so nested stages. Run it backwards to recycle what you made.
- **Compare two factories.** Next to the book's, whose arms place 27 parts one after another, stands our own design,
  a line that joins them all at once while they move. At the same part speed it finishes a car every 3.8 seconds
  instead of 30. The plan says what that costs.
- **Change what it is made of.** Blocks are mostly empty lattice. How much is solid sets weight, stiffness and
  strength, and the plan shows what that does to time, energy and raw material.
- **See it drawn differently.** Gouache, studio, electron microscope or blueprint. Light or dark follows your system.

## What is simulated, and how

| Scale | What happens | Where it comes from |
|---|---|---|
| 6 m to 3 µm | 14 nested stages of chambers, each a third the size of the one before | One schedule for 27 parts and four arms, solved once and used at every scale (`apm-core`) |
| 440 nm to 2 nm | 27 blocks make one, five times over | Geometry |
| 20 nm | Sorting rotors, conveyor, activation wheels | Drawn to scale, carved from a real diamond lattice; not a simulation |
| 2 nm | A hydrogen pulled off diamond, two carbons put in its place, two blocks snapping together | Reactive molecular dynamics at 300 K, in this repository (`apm-md`), checked against LAMMPS and published tables |

The numbers in the app (times, rates, energy, atoms, error limits) come from `apm-core`, whose tests refer to the
book's claims by number: C1 to C46 in [our paraphrase of the chapter](docs/source/radical-abundance-ch10-paraphrase.md).

## How fast it is

Measured in Chrome 159 on Windows, at ten moments of the tour that cover every kind of scene:

| | Slowest scene | Fastest scene |
|---|---|---|
| RTX 4090, 3840 × 2160, uncapped | 342 frames a second | 1,428 |
| RTX 4090, 2560 × 1440, uncapped | 326 | 1,613 |
| Intel UHD 770 (built into the processor), phone screen of 1170 × 2532, at 60 Hz, six moments | 56, with one dip to 45 while it adapted | 57 |

These numbers are from before the last round of changes to how the factory is drawn, which left the amount to draw
about the same. The page draws less finely on slow devices, and leaves out the smallest things. It has not been measured on a real
phone, or in Safari or Firefox, yet. Repeat it with `cd web && bun run e2e speed`.

## Run it

You need [Rust](https://rustup.rs), [Bun](https://bun.sh) and [just](https://just.systems).

```sh
just setup    # once: helper tools
just build    # mesh and carve everything, compile to WebAssembly, bundle the page
just serve    # http://localhost:8080
```

`just` lists the rest. `just check` runs every test and lint, and `just defects` plays the tour and
looks for sudden jumps in the picture. It takes hours; `just defects from=95 to=97` searches two seconds, and
`share=0.1` leaves most of the graphics card to others. `just rigid` takes seconds, and looks for things that grow or
shrink, which no real thing does.

`just film` films the tour, with voice and captions, into `out/tour.mp4`; `fit=29` keeps it below 29 MB, and
`workshop=2` films the two factories side by side. It needs `ffmpeg`.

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
