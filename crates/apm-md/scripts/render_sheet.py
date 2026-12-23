#!/usr/bin/env python3
"""Debug renderer: draws evenly spaced frames of an .apmt trajectory as a PNG contact sheet.

    uv run --with numpy --with pillow render_sheet.py in.apmt[.gz] out.png [options]

An independent reader of the format documented in src/traj.rs, so it doubles as a check on it.
"""

import argparse
import gzip
import pathlib
import struct

import numpy as np
from PIL import Image, ImageDraw

ROLES = ("workpiece", "anchor", "tool", "payload")
# RGB by (element, role).
COLOURS = np.array(
    [
        [(120, 128, 140), (70, 75, 85), (70, 130, 200), (255, 120, 30)],
        [(225, 228, 232), (150, 155, 165), (170, 205, 245), (255, 215, 60)],
    ],
    float,
)
RADII = np.array([0.77, 0.42])


def read(path):
    raw = pathlib.Path(path).read_bytes()
    if raw[:2] == b"\x1f\x8b":
        raw = gzip.decompress(raw)
    assert raw[:4] == b"APMT", "bad magic"
    version, n, frames = struct.unpack_from("<3I", raw, 4)
    assert version == 1
    dt, *box = struct.unpack_from("<7f", raw, 16)
    lo, hi = np.array(box[:3]), np.array(box[3:])
    codes = np.frombuffer(raw, np.uint8, 3 * n, 44).reshape(3, n)
    planes = np.frombuffer(raw, np.uint8, 6 * n * frames, 44 + 3 * n).reshape(frames, 2, 3 * n)
    folded = planes[:, 0].astype(np.uint16) | (planes[:, 1].astype(np.uint16) << 8)
    deltas = (folded >> 1) ^ (0 - (folded & 1)).astype(np.uint16)
    quantised = np.cumsum(deltas, axis=0, dtype=np.uint16)
    positions = lo + quantised.reshape(frames, n, 3) * (hi - lo) / 65535
    observables = np.frombuffer(raw, "<f4", 4 * frames, 44 + 3 * n + 6 * n * frames).reshape(frames, 4)
    return dt, codes[0], codes[1], codes[2], positions, observables


def camera(azimuth, elevation):
    a, e = np.radians([azimuth, elevation])
    right = np.array([np.cos(a), np.sin(a), 0])
    forward = np.array([-np.sin(a) * np.cos(e), np.cos(a) * np.cos(e), -np.sin(e)])
    return np.stack([right, np.cross(right, forward), forward])


def draw(positions, element, role, view, centre, scale, size, cut):
    """Z-buffered shaded spheres."""
    if cut is not None:
        keep = (positions - centre) @ view[2] > cut
        positions, element, role = positions[keep], element[keep], role[keep]
    p = (positions - centre) @ view.T
    image = np.full((size, size, 3), (18.0, 20.0, 26.0))
    depth = np.full((size, size), np.inf)
    light = np.array([-0.4, 0.6, -0.7]) / np.linalg.norm([0.4, 0.6, 0.7])
    for (x, y, z), e, r in zip(p, element, role):
        radius = RADII[e] * scale
        cx, cy = size / 2 + x * scale, size / 2 - y * scale
        x0, x1 = max(int(cx - radius), 0), min(int(cx + radius) + 2, size)
        y0, y1 = max(int(cy - radius), 0), min(int(cy + radius) + 2, size)
        if x0 >= x1 or y0 >= y1:
            continue
        v, u = np.mgrid[y0:y1, x0:x1]
        u, v = (u - cx) / radius, (cy - v) / radius
        w2 = 1 - u * u - v * v
        w = np.sqrt(np.clip(w2, 0, None))
        surface = z - w * RADII[e]
        hit = (w2 > 0) & (surface < depth[y0:y1, x0:x1])
        shade = 0.35 + 0.65 * np.clip(u * light[0] + v * light[1] - w * light[2], 0, 1)
        depth[y0:y1, x0:x1][hit] = surface[hit]
        image[y0:y1, x0:x1][hit] = (COLOURS[e, r] * shade[..., None])[hit]
    return Image.fromarray(image.astype(np.uint8))


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("trajectory")
    parser.add_argument("output")
    parser.add_argument("--panels", type=int, default=12)
    parser.add_argument("--columns", type=int, default=4)
    parser.add_argument("--size", type=int, default=360, help="panel edge, pixels")
    parser.add_argument("--width", type=float, default=32, help="visible width, angstrom")
    parser.add_argument("--azimuth", type=float, default=20)
    parser.add_argument("--elevation", type=float, default=15)
    parser.add_argument("--centre", type=float, nargs=3, help="look-at point, default centre of mass")
    parser.add_argument("--frames", type=int, nargs=2, help="first and last frame")
    parser.add_argument("--cut", type=float, help="hide atoms nearer the eye than this depth, angstrom")
    args = parser.parse_args()

    dt, element, role, _, positions, observables = read(args.trajectory)
    first, last = args.frames or (0, len(positions) - 1)
    chosen = np.unique(np.linspace(first, last, args.panels).round().astype(int))
    centre = np.array(args.centre) if args.centre else positions[0].mean(axis=0)
    view, scale = camera(args.azimuth, args.elevation), args.size / args.width
    rows = -(-len(chosen) // args.columns)
    sheet = Image.new("RGB", (args.columns * args.size, rows * args.size))
    for k, frame in enumerate(chosen):
        panel = draw(positions[frame], element, role, view, centre, scale, args.size, args.cut)
        energy, temperature, work, height = observables[frame]
        label = (
            f"#{frame}  {frame * dt / 1000:.2f} ps  T {temperature:.0f} K\n"
            f"E {energy:+.2f}  W {work:+.2f} eV  h {height:.2f}"
        )
        ImageDraw.Draw(panel).text((6, 4), label, fill=(240, 240, 240))
        sheet.paste(panel, (k % args.columns * args.size, k // args.columns * args.size))
    sheet.save(args.output)
    counts = {name: int((role == k).sum()) for k, name in enumerate(ROLES)}
    print(f"{args.output}: {len(element)} atoms {counts}, {len(positions)} frames, {dt:.1f} fs apart")


if __name__ == "__main__":
    main()
