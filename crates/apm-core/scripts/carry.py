#!/usr/bin/env python3
"""Sample the arm commands in apm-scene/src/arm.rs. Run carry.py [steps per stroke] [seconds per car] [--clearance].

All dimensions and times refer to the garage. Divide lengths and times by 3**stage,
masses by 27**stage and gravity by 3**stage to get the same stresses in a feeder.
A top fixture takes the weight at its centre in the garage. In full blocks the
side grips stay where the film puts them. This is rigid motion with solid links.
"""

import re
import sys

import numpy as np

from weigh_car import CORE, DIAMOND, parts, slabs, RHO

source = (CORE / "strategy/grip.rs").read_text()
factory = (CORE / "factory.rs").read_text()
schedule = (CORE / "schedule.rs").read_text()
SIZE = float(re.search(r"GARAGE: .*? = \[([0-9.]+)", factory)[1])
FILM = float(re.search(r"GARAGE_PERIOD: f64 = ([0-9.]+)", factory)[1])
first, last = map(float, re.search(r"PLACING: .*? = \[(.*)\]", schedule)[1].split(","))
KEY = float(re.search(r"KEY: f32 = ([0-9.]+)", schedule)[1])
SLOT = FILM * (last - first) / 26


def hand(name):
    return float(re.search(name + r": f64 = ([0-9.]+)", source)[1])


def dimensions(name):
    line = re.search(name + r": .*? = (.*);", source)[1]
    return np.array(re.findall(r"\d+\.\d+", line), float) * SIZE


STEM = hand("STEM") * SIZE
DROP = hand("DROP") * SIZE
LINKS = dimensions("LINKS")
RADII = dimensions("GIRTH").reshape(2, 2)
# Enclosing solids in apm_geom::machines, counting overlaps. The neck turns about
# its own axis, the cheek and pin about diameters. I = integral of r² dm.
# Ling, Sanny & Moebs (2016), University Physics 1, section 10.4.
# https://openstax.org/books/university-physics-volume-1/pages/10-4-moment-of-inertia-and-rotational-kinetic-energy
HAND = DIAMOND * SIZE**3 * (4*np.pi*.010**3/3 + np.pi*hand("STEM")**2*.012
                            + .060*.006*.024 + 2*hand("WIDTH")*.005*hand("DEPTH"))
FOOT = DIAMOND * SIZE**3 * (.092*.060*.014 + np.pi*(.030**2*.024 + 4*.005**2*.008))
YAW = 0.
for r, length, vertical in ((.027, .026, True), (.027, .052, False), (.019, .067, False)):
    mass = DIAMOND * SIZE**3 * np.pi * r**2 * length
    FOOT += mass
    YAW += mass * SIZE**2 * (r*r/2 if vertical else r*r/4 + length**2/12)
norm = lambda v: np.linalg.norm(v, axis=-1)
smooth = lambda s: np.clip(s, 0, 1) ** 3 * (10 + np.clip(s, 0, 1) * (6 * np.clip(s, 0, 1) - 15))

# Which arm carries what from which hatch, in the order of the film. Arms 2 and 3 hang from the ceiling.
arm, hatch = np.array(re.findall(r"\((\d), (\d)\)", schedule.split("27] = [")[1].split("];")[0]), int).T
ceiling, side, part = arm >= 2, arm % 2 * 2.0 - 1, np.arange(27)
either = lambda hanging, standing: np.where(ceiling, hanging, standing)
shelf = (hatch // 3 - 1) / 6 - 0.205 / 3
room = np.where(hatch // 3 == 2, 0.234 - shelf, 1 / 6 - 0.004)


def paths(height, width, shift, garage):
    """Three strokes per move, each with all its waypoints and time in seconds."""
    half = height / (2*SIZE)
    cross = np.choose(part % 3, [0, -1, 1])
    start = np.stack([0*part - 2/3 + .825/3, shelf + half, (hatch % 3 - 1)*3.9/SIZE/3], -1)
    y = np.choose(part//9, [.315, .7825, 1.1275])/SIZE if garage else half*(1+2*(part//9))
    z = cross * (.575 if garage else width) / SIZE
    goal = np.stack([.155 + 1.3/SIZE*(1-part//3%3), y-.205, z], -1)
    raised, above = start.copy(), goal.copy()
    raised[:, 1] += either(.239, .109) * np.maximum(0, room - 2*half - .034)
    above[:, 1] += either(.012, .009)
    # Keep the wrist outside the ceiling rail over the highest row of tall blocks.
    lane = np.where((part >= 18) & (height > .60), .085, .077)
    out = np.array([either(-.141, -.307), raised[:, 1],
                    side*np.where(hatch%3 == 1, either(-.037, .102), either(lane, .113))]).T
    # Clear the blocks waiting just below the first side hatches.
    if not garage:
        out[1:3, 2] = side[1:3] * .112
    near = out.copy()
    near[:, 0] += 0.02
    near[:, 1] += either(0.121, 0.983) * (above[:, 1] - near[:, 1])
    # Finish the climb before passing over the middle row.
    if not garage and height > .60:
        near[22:24, 1] = above[22:24, 1]+.003
    grip = shift / SIZE
    pick, place = start + grip, goal + grip
    station = np.stack([either(-.231, -.253), shelf + either(.089, .114),
                        side*np.where(hatch%3 == 1, either(.038, .141), either(.114, .189))], -1)
    following = station.copy()
    for who in np.unique(arm):
        following[arm == who] = np.roll(station[arm == who], -1, axis=0)
    hover = raised + grip
    door = hover.copy()
    door[:, 0] = np.maximum(station[:, 0], pick[:, 0])
    rise = either(.017, .012)
    lifted = place.copy()
    lifted[:, 1] += rise
    away = np.stack([either(-.135, -.223), np.maximum(lifted[:, 1], following[:, 1] + rise),
                     .5*(place[:, 2] + following[:, 2])], -1)
    yield [station, door, hover, pick], SLOT * either(.443, .446)
    yield [q + grip for q in (start, raised, out, near, above, goal)], SLOT * either(1.408, 1.365)
    yield [place, lifted, away, following], SLOT * either(.983, 1.030) - FILM*KEY


def glide(points, fraction):
    legs = np.diff(points, axis=0)
    length = norm(legs)
    span = np.maximum(1e-6, np.sqrt(length*(length + either(1.2, 1.3))))
    start = np.zeros_like(span)
    for i in range(1, len(legs)):
        overlap = either(.843, .316) if i in (1, len(legs)-1) else either(1, .52)
        start[i] = start[i-1] + span[i-1] - overlap*np.minimum(span[i], span[i-1])
    time = fraction[:, None, :] * (start[-1]+span[-1])
    return points[0] + np.einsum("tij,ijk->tjk", smooth((time-start)/span), legs)


def soft_min(a, b, k):
    return np.minimum(a, b) - 0.25 * k * np.maximum(0, 1 - abs(a - b) / k) ** 2


def clip(x, low, high, k):
    return soft_min(-soft_min(-x, -low, k), high, k)


def joints(wrist):
    """Where shoulder, elbow and wrist are , in lengths of the chamber."""
    x, y, z = np.moveaxis(wrist, -1, 0)
    at, on = clip(x, -0.392, 0.372, 0.05), [-0.392, -0.062, 0.372]
    rail = sum(f * (at - on[j - 2]) * (at - on[j - 1]) / (on[j] - on[j - 2]) / (on[j] - on[j - 1]) for j, f in enumerate([either(-0.075, -0.151), either(0.181, 0.031), 0.430]))
    high, wide = either(0.172, -0.172), side * either(0.066, 0.235)
    reach = np.sqrt(np.maximum(1e-4, (0.985 * 0.421) ** 2 - (high - y) ** 2 - (wide - z) ** 2))
    shoulder = np.stack(np.broadcast_arrays(x + clip(rail - x, -reach, reach, 0.01), high, wide), axis=-1)
    along = wrist - shoulder
    apart = norm(along)
    assert apart.min() > .077 and apart.max() < .421, (apart.min(), apart.max())
    along /= apart[..., None]
    share = (0.239**2 + apart**2 - 0.182**2) / (0.478 * apart)
    top = [0.0, 1.0, 0.0] - along * along[..., 1:2]
    top /= norm(top)[..., None]
    lean = either(1.550, -0.109) + either(-0.182, -0.481) * smooth((x + 0.30) / 0.45) + either(0.29, 3.375) * (wide - z) * side
    # Stock fixtures. Turn the elbows just enough to clear the side walls
    # and roofs while keeping the link ends clear of their own parts.
    lean += either(.009, -.056*smooth((y+.10)/.10))
    across = top * np.cos(lean)[..., None] + np.cross(top, along) * (side * np.sin(lean))[..., None]
    return shoulder, shoulder + 0.239 * (along * share[..., None] + across * np.sqrt(1 - share**2)[..., None]), wrist



def moments(link, cut=0.):
    """Integrals of 1, u and u² against mass beyond cut, u along a tapered link."""
    a, b = RADII[link]
    terms = [a*a, 2*a*(b-a), (b-a)**2]
    return [DIAMOND*np.pi*LINKS[link]*sum(c*(1-cut**k)/k for k,c in enumerate(terms, n+1)) for n in range(3)]


def increases(energy):
    # No recovery on slowing down, or transfer between members.
    return np.maximum(0, np.diff(energy, axis=0, prepend=0)).sum()


def measure(steps, mass, height, width, grip, offset, garage, period, scale):
    ratio = FILM / period
    gravity = [0, 9.81/scale, 0]
    work = np.zeros(6)
    lift = np.zeros_like(work)
    travel = np.zeros(4)
    peak = np.zeros(3)
    for stroke, (points, duration) in enumerate(paths(height, width, grip, garage)):
        nodes = [q * SIZE for q in joints(glide(points, np.linspace(0, 1, steps+1)[:, None]))]
        dt = duration[None, :, None] / (steps * ratio)
        speed = [np.diff(q, axis=0)/dt for q in nodes]
        acc = [np.diff(v, axis=0)/dt for v in speed]
        ahead = np.where(ceiling[:, None], nodes[1], nodes[2]) - nodes[0]
        angle = np.unwrap(np.arctan2(ahead[..., 2], ahead[..., 0]), axis=0)
        yaw = np.diff(angle, axis=0) / dt[..., 0]
        work[4] += increases(.5 * FOOT * norm(speed[0])**2)
        work[5] += increases(.5 * YAW * yaw**2)
        hinge = np.cross(nodes[1]-nodes[0], nodes[2]-nodes[1])
        hinge /= norm(hinge)[..., None]
        turn = np.diff(hinge, axis=0) / dt
        travel += np.bincount(arm, weights=abs(speed[0][..., 0]*dt[..., 0]).sum(0))
        # Kinetic energy of every section. Its velocity is affine in u.
        for i in range(2):
            v, dv = speed[i], speed[i+1]-speed[i]
            m, first, second = moments(i)
            ke = .5*(m*v*v + 2*first*v*dv + second*dv*dv).sum(-1)
            # Each round slice also rotates about its centre. The change of
            # the hinge axis perpendicular to the link gives the spin about it.
            d = nodes[i+1]-nodes[i]
            axis = (d[:-1]+d[1:]) / (2*LINKS[i])
            spin2 = norm(np.cross(axis, turn))**2
            a, b = RADII[i]
            radial = m*a*a + 2*first*a*(b-a) + second*(b-a)**2
            work[i] += increases(ke + radial/8 * (norm(dv/LINKS[i])**2 + 2*spin2))
            lift[i] += increases(gravity[1]*(m*nodes[i][..., 1]+first*d[..., 1]) -
                              gravity[1]*(m*nodes[i][0, :, 1]+first*d[0, :, 1]))
        payload = mass if stroke == 1 else np.zeros_like(mass)
        for i, m in enumerate((HAND, payload), 2):
            work[i] += increases(.5*m*norm(speed[2])**2)
            lift[i] += increases(gravity[1]*m*(nodes[2][..., 1]-nodes[2][0, :, 1]))
        if stroke == 1:
            # Worst specific work of any one payload, independent of its mass.
            loaded = np.maximum(0, np.diff(.5*norm(speed[2])**2, axis=0, prepend=0)).sum(0)
            raised = np.maximum(0, np.diff(nodes[2][..., 1], axis=0)).sum(0)*gravity[1]
            assert np.allclose([loaded @ mass, raised @ mass], [work[3], lift[3]])
        nodes = [q[1:-1] for q in nodes]
        # Integrate r cross dm(a+g) from the hand back to the shoulder. The first
        # two mass moments suffice because position and acceleration are affine.
        f = (acc[2]+gravity)*payload[:, None]
        fh = (acc[2]+gravity)*HAND
        torque = np.cross(offset, f) + np.cross([0, -.012*SIZE, 0], fh)
        total = f + fh
        stress = lambda m, f, r: 4*norm(m)/(np.pi*r**3) + norm(f)/(np.pi*r**2)
        peak[2] = max(peak[2], stress(torque, total, STEM).max())
        for i in (1, 0):
            d = nodes[i+1]-nodes[i]
            a, da = acc[i]+gravity, acc[i+1]-acc[i]
            for cut in np.linspace(1, 0, 11):
                m, first, second = moments(i, cut)
                own = m*a + first*da
                bend = torque + np.cross(d, (1-cut)*total + (first-cut*m)*a + (second-cut*first)*da)
                r = RADII[i] @ [1-cut, cut]
                peak[i] = max(peak[i], stress(bend, total+own, r).max())
            total = total + own
            torque = bend
        print(("reach", "carry", "return")[stroke],
              "max acceleration", [round(float(norm(a).max()), 2) for a in acc], "max wrist m/s", round(norm(speed[2]).max(), 3))
    print("upper, fore, stem MPa", peak/1e6, "J/kg upper, fore, hand, load, sled, yaw",
          work/mass.sum(), "kinetic", work.sum()/mass.sum(), "lift", lift.sum()/mass.sum())
    print("foot travel m", travel)
    if garage:
        return np.array([work.sum(), lift.sum()])/mass.sum()
    # A car needs scale³ cycles in this stage and each moving mass is smaller
    # by that same factor. Report lift for unit scale, to divide by scale later.
    return (work.sum()-work[3], loaded.max(), (lift.sum()-lift[3])*scale, raised.max()*scale)


def clearance(height, width, grip, garage, steps):
    """Sample the fixture paths together. Enclose each tapered rod in overlapping balls,
    the hands and parts in boxes. Dimensions from apm_scene::factory::clearance.
    The scene tests also check the shuttle, rails, empty hatches and film grips.
    """
    moves = list(paths(height, width, grip, garage))
    phase = np.arange(steps)[:, None] / steps
    place = np.linspace(first, last, 27)
    reach, carry, back = np.array([duration for _, duration in moves]) / FILM
    pick = place - carry
    start = pick - reach - KEY
    wrist = sum((glide(points, (phase-at)/duration)-points[0])
                for (points, _), at, duration in zip(moves, (start, pick, place+2*KEY), (reach, carry, back)))
    wrist += moves[0][0][0]
    turns = np.stack([np.argmin(np.where(arm == who, (phase-start) % 1, np.inf), axis=1)
                      for who in range(4)], axis=1)
    select = (np.arange(steps)[:, None], turns)
    shoulder, elbow, tip = [node[select] for node in joints(wrist)]
    # Conservatively cover the furthest point half way between two samples.
    u = np.linspace(0, 1, 81)
    rods = [a[:, :, None]+(b-a)[:, :, None]*u[:, None] for a,b in ((shoulder, elbow),(elbow, tip))]
    centres = np.concatenate([*rods, elbow[:, :, None], tip[:, :, None]], axis=2)
    radii = (RADII[:, :1]*(1-u) + RADII[:, 1:]*u + abs(np.diff(RADII)) / 160)
    radii = np.r_[np.hypot(radii, LINKS[:, None]/160).ravel()/SIZE, .0235, .0145]
    palm = tip - [0, DROP/SIZE-.0045, 0]
    pad = np.array([hand("SPACING")+hand("WIDTH")/2, .0045, hand("DEPTH")/2])
    height, width = np.broadcast_arrays(height, width, part)[:2]
    half = np.stack([part*0+.65, height/2, width/2], -1)/SIZE
    # A part may be on its way out of the feeder for 0.12 of its local cycle.
    arrive = pick.copy()
    for h in np.unique(hatch):
        seq = np.arange(3)/3
        arrive[hatch == h] = (pick[hatch == h]-seq).min()+seq-.12/3-KEY
    waiting = (phase-arrive) % 1 < pick-arrive
    carried = (phase >= pick) & (phase < place)
    placed = (phase >= place)
    pos = np.where(waiting[..., None], moves[1][0][0], wrist)
    pos = np.where(placed[..., None] & ~waiting[..., None], moves[1][0][-1], pos)-grip/SIZE
    # Split the two shelves of each hatch and test all six pairs of arms.
    ledges = np.array([[-.44, (h//3-1)/6-.21/3, ((h%3-1)*3.9/SIZE+z)/3]
                       for h in range(9) for z in [-.05, .05]])
    # Flush faces of adjacent parts may meet but cannot pass through each other.
    for i in part:
        t = np.flatnonzero(carried[:, i])
        q = pos[t, i, None]
        between = (abs(q-pos[t])-half-half[i]).max(-1)
        others = (waiting|carried|placed)[t] & (part != i)
        assert between[others].min() >= -1e-10, (i, between[others].min())
        ledge = (abs(q-ledges)-half[i]-np.array([.20, .005, .015])/3).max(-1)
        assert ledge[:, np.arange(18)//2 != hatch[i]].min() > 0
    worst = {}
    def note(name, gap):
        if gap.min() < worst.get(name, (np.inf,))[0]:
            t = gap.reshape(steps, -1).min(1).argmin()
            worst[name] = (round(float(gap.min()), 6), turns[t].tolist())
    for i in range(4):
        wall = np.array([.5, .234, 3.9/SIZE/2-.016])
        note("arm to wall", (wall-abs(centres[:, i])).min(-1)-radii)
        note("hand to wall", (wall-abs(palm[:, i])-pad).min(-1))
        def boxes(name, pos, half, skip):
            # Only evaluate close pairs of balls and boxes.
            d = abs(palm[:, i, None]-pos)-half-pad
            if name != "own part":
                note("hand to "+name, np.where(skip, np.inf, d.max(-1)))
            c = centres[:, i]
            low, high = c.min(1)[:, None], c.max(1)[:, None]
            near = np.maximum(low-pos, pos-high)-half
            t, k = np.where((near.max(-1) < .04) & ~skip)
            if len(t):
                delta = abs(c[t]-np.broadcast_to(pos, near.shape)[t, k, None])-np.broadcast_to(half, near.shape)[t, k, None]
                gaps = np.full(steps, np.inf)
                np.minimum.at(gaps, t, (norm(np.maximum(0, delta))-radii).min(1))
                note("arm to "+name, gaps)
        boxes("ledge", ledges, np.array([.20, .005, .015])/3, False)
        boxes("table", np.array([.165, -.213, 0]), np.array([.335, .008, .17]), False)
        for rail, y, low in ((.235, -.234, -.26), (.066, .234, -.475)):
            rails = np.array([[(low+.480)/2, y, z] for z in (-rail,rail)])
            boxes("rail", rails, np.array([(.480-low)/2, .007, .012]), False)
        boxes("part", pos, half, ~(waiting | carried | placed) | (turns[:, i, None] == part))
        boxes("own part", pos, half, ~(waiting | carried | placed) | (turns[:, i, None] != part))
        for j in range(4):
            if j != i:
                boxes("hand", palm[:, j:j+1], pad, False)
        for j in range(i):
            a, b = centres[:, i], centres[:, j]
            close = np.maximum(a.min(1)-b.max(1), b.min(1)-a.max(1)).max(-1) < .08
            if close.any():
                # Cull distant pairs on a coarse grid. A missed centre can be
                # at most two sample spacings away on either link.
                ix = np.r_[0:81:4,81:162:4,162,163]
                delta = a[close][:, ix, None] - b[close][:, None, ix]
                near = (norm(delta)-radii[ix,None]-radii[ix]).min((1,2))
                close[close] = near < .02
                gaps = np.full(steps, np.inf)
                for subset in np.array_split(np.flatnonzero(close), 1+close.sum()//100):
                    if not len(subset):
                        continue
                    delta = a[subset, :, None] - b[subset, None, :]
                    gaps[subset] = (norm(delta)-radii[:, None]-radii).min((1, 2))
                note("arm to arm", gaps)
    print("clearances in chamber lengths and nearest moves", worst)
    assert all(x > 0 for x, _ in worst.values()), worst


def main(steps, period):
    # Independently integrate tapered links as stacks of thin discs.
    u = (np.arange(1000)+.5)/1000
    for i, (a, b) in enumerate(RADII):
        m = np.pi*(a+(b-a)*u)**2*DIAMOND*LINKS[i]
        assert np.allclose(moments(i), [m.mean(), (m*u).mean(), (m*u*u).mean()])
    mass, centres = parts(slabs())
    height = np.choose(part//9, [.63, .305, .385])
    nominal = np.stack([1.3*(1-part//3%3), np.choose(part//9, [.315, .7825, 1.1275]),
                        np.choose(part%3, [0., -.575, .575])], -1)
    grip = centres - nominal
    grip[:, 1] = height/2 + DROP
    # Clamp so the pads stay inside the part. Include any remaining eccentricity.
    grip[:, 0] = np.clip(grip[:, 0], -.65+.030*SIZE, .65-.030*SIZE)
    grip[:, 2] = np.clip(grip[:, 2], -.285+.014*SIZE, .285-.014*SIZE)
    # Clear the front, the first side window and the roof with the elbow and wrist.
    grip[0, 0], grip[10, 2], grip[18, 0] = -.010, -.080, -.330
    offset = centres-nominal-grip
    print("equivalent offsets of the heaviest part below the pads, m", (mass[:, None]*abs(offset+[0, DROP, 0])).max(axis=0)/mass.max())
    outer = measure(steps, mass, height, .58, grip, offset, True, period, 1)
    if "--clearance" in sys.argv:
        clearance(height, np.where(part%3 == 0, .58, .57), grip, True, steps)
    feeders = []
    for height, width in ((h, w) for h in (.63, .305, .385) for w in (.58, .57)):
        grip = np.stack([0*part, 0*part + height/2 + DROP,
                         np.where((part >= 18) & (height > .60), hand("SIDE"), .022)*SIZE*np.choose(part%3, [0, -1, 1])], -1)
        full = np.full(27, RHO.max()*1.30*height*width)
        feeders.append(measure(steps, full, height, width, grip, -grip, False, period, 27))
        if "--clearance" in sys.argv:
            clearance(height, width, grip, False, steps)
    # Charge all 27 motions even for a partly empty room. Assign each kilogram
    # the largest positive work of any path. No credit for braking or lowering.
    machine, load, rise, up = np.max(feeders, axis=0)
    inner = np.array([machine/mass.sum()+load, rise/mass.sum()+up])
    stages = int(re.search(r"CAR_STAGES: u32 = ([0-9]+)", factory)[1])
    print("J/kg kinetic and lift in the garage", outer, "feeders at unit scale", inner)
    print("total J/kg", outer.sum() + sum(inner[0]+inner[1]/3**n for n in range(1, stages)))


if __name__ == "__main__":
    main(int(sys.argv[1]) if len(sys.argv) > 1 else 1200, float(sys.argv[2]) if len(sys.argv) > 2 else FILM)
