# Trials at room temperature and above, the good ones and the bad ones

A tool lays a pair of carbon atoms on diamond C(110), or closes a finished place with hydrogen. All forces come from fast, approximate
quantum mechanics (GFN2-xTB), at room temperature (300 K). The newest trials, at 75 °C, have [their own list](warm_row.txt). Each trial is one run with one row of random numbers. **They are far too few to say how often
it goes well.** They show what can go wrong, and which idea deserves the next month of work.

Judge them yourself. The script compares every bond of the diamond before and after:

```bash
uv run --python 3.11 --with numpy crates/apm-md/scripts/audit_trials.py crates/apm-md/data/trials
```

## What happened

| Trials | Place | Result |
|---|---|---|
| `hot_back1`, `hot_back2`, `hot_back3`, `gap_hot10`, `row_hot1` | A gap or the next place of a row, on a **bare** face, 243 to 247 atoms | **All five harmed the diamond.** The pair found its place each time, and a bond opened below it. `hot_back3` and `gap_hot10` were interrupted while the tool was still there |
| `row_hot2` | The same | Interrupted before both atoms had landed. No verdict |
| `cover_hot1`, `cover_hot2` | A gap. The face has hydrogen everywhere but in the **two places** themselves | Interrupted early. By then, both had torn a bond of the pair next door |
| `shield_hot1`, `shield_hot2` | A gap. **Two hydrogens** in the next, empty groove | Right |
| `last_hot1`, `last_hot2` | The last gap of a row, with the same two hydrogens | The pair is right, and all bonds between carbons are whole. In both, a hydrogen at the rim moved from one carbon to another, and the script calls that harm |
| `groove_gap1`, `groove_last1` | A gap, and the last gap. Hydrogen everywhere but in **the groove that is being filled**. Hydrogens at the rim are held in place | Right |
| `small_bare1`, `small_shield1` | A gap, on a **smaller** piece of 189 atoms, bare and with the two hydrogens | Both right. So the harm on bare faces depends on how large the piece is, and we do not know yet which size speaks for a whole block |
| `strip_hot_a1` | A tool that touches a finished layer with whole acetylene, to give both hydrogens away. The groove is open | Failed: what was left on the tool swung aside and bonded to the neighbours |
| `strip_hot_c1`, `strip_hot_c2` | The same, with hydrogen on the neighbours | Right: both hydrogens are in their places, and the tool leaves with its pair. (The script says "beside", for here the pair is meant to stay on the tool) |

The surfaces were prepared for these trials. None of them was left behind by an earlier trial.

## The newest trials

[`warm_row.txt`](warm_row.txt) lists the landings of the calculated row, repeated at 75 °C with a learned model for crystals
(`scripts/warm_row.py`, judged by `scripts/warm_judge.py`). Most of them fail: the pair takes hold of its neighbour too early, or stays
tied to the tool. The older trials above began closer to the surface, with hydrogen all around and with another method. Why
they went better is an open question.

## How to repeat them

`NAME.txt` is the log, and `NAME.xyz` holds some of the pictures on the way. All began like this, in the folder `crates/apm-md/scripts`:

```bash
uv run --python 3.11 --with tblite --with "numpy<2.3" lay_pair.py ridge_tip.txt NAME.xyz \
    units=6 layers=3 md=1 dwell=0.6 speed=2 rub=2 calm=5 ...
```

| Trial | Further settings |
|---|---|
| `hot_back1`, `2`, `3` | `wall=1 laid=-1,1 turn=-32 clear=2.4 press=0.5 up=3 seed=1` (`2`, `3`) |
| `row_hot1` | `wall=1 laid=-2,-1,1 turn=10 dx=-0.3 clear=1.8 press=0.5 up=2.5 seed=1` |
| `row_hot2` | `wall=1 laid=-2,-1,1 turn=10 dx=0.3 clear=1.8 press=0.5 up=2.5 seed=2` |
| `gap_hot10` | `wall=1 laid=-1,1 turn=10 dx=-0.3 clear=1.8 press=0.5 up=2.5 seed=3` |
| `cover_hot1`, `2` | `wall=1 cover=1 laid=-1,1 turn=-32 clear=1.8 press=0.5 up=3 seed=1` (`2`) |
| `shield_hot1`, `2` | `wall=1 laid=-1,1 shield=87,96 turn=-32 clear=2.4 press=0.5 up=3 seed=1` (`2`) |
| `last_hot1` | `wall=1 laid=-2,-1,1,2 shield=87,96 turn=10 dx=0.3 clear=1.8 press=0.5 up=3 seed=1` |
| `last_hot2` | The same with `dx=0 seed=2` |
| `groove_gap1` | `wall=1 firm=1 cover=groove laid=-1,1 turn=10 dx=0 clear=1.8 press=0.5 up=3 seed=1` |
| `groove_last1` | The same with `laid=-2,-1,1,2` |
| `small_bare1` | `wall=1 laid=-1,1 turn=-32 clear=1.8 press=0.5 up=3 seed=1`, but `units=5 layers=2` |
| `small_shield1` | The same with `shield=beside` |
| `strip_hot_a1` | `firm=1 whole=1 cover=groove turn=10 clear=1.6 press=-0.85 up=3 seed=1` |
| `strip_hot_c1`, `2` | The same with `cover=1`, and `dx=0.3 seed=2` for `c2` |

What the settings mean is at the top of `lay_pair.py`. In all of them, hydrogen is four times as heavy as it really is, so that a step can
be 1.5 femtoseconds long, and heat is taken only from atoms more than 5 Å away from the pair. Some runs were interrupted when the
computer was needed for something else, and went on from their last state, so they will not repeat to the last digit.

`everything.tar.xz` holds all logs and pictures of our trials with this script, more than 250 of them: also those without heat, with other
tools, at the ends of rows, and those that were given up. Most ask a different question, and many failed.
