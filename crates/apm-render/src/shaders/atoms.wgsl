// Atoms as one camera-facing square each, ray-traced per pixel: as exact spheres (`ball`), or as discs
// with the same shading (`disc`), which lets the graphics card skip whatever is hidden behind them.

struct Atom { position: vec3f, look: u32 }; // look: paint, openness, facing, 1 + owner's paint
struct Batch { atom_base: u32, atom_count: u32, instance_base: u32 };

@group(1) @binding(0) var<storage, read> instances: array<Instance>;
@group(1) @binding(1) var<storage, read> atoms: array<Atom>;
@group(1) @binding(2) var<uniform> B: Batch;

const HYDROGEN = 19u;

struct Varying {
  @builtin(position) clip: vec4f,
  @location(0) ray: vec3f,
  @location(1) @interpolate(flat) center: vec3f,
  @location(2) @interpolate(flat) radius: f32,
  @location(3) @interpolate(flat) albedo: vec3f,
  @location(4) @interpolate(flat) misc: vec4f, // glow, paint, id, haze
  @location(5) @interpolate(flat) tiny: f32, // 1: too small on screen for its roundness to be seen
  @location(6) @interpolate(flat) outward: vec3f, // which way the surface that it belongs to faces, or 0 if unknown
};

// Smooth pseudo-random motion with unit variance per axis: three incommensurate waves.
fn wander(seed: u32, clock: f32) -> vec3f {
  var sum = vec3f(0.0);
  for (var w = 0u; w < 3u; w++) {
    let s = seed * 7u + w * 101u;
    let phase = 6.2831853 * vec3f(hash11(s), hash11(s + 1u), hash11(s + 2u));
    let rate = 5.0 + 9.0 * vec3f(hash11(s + 3u), hash11(s + 4u), hash11(s + 5u));
    sum += sin(clock * rate + phase);
  }
  return sum * 0.8165; // three unit sines have variance 3/2
}

// Which way an atom's part faces where it sits, seen from the eye. `facing` is 0 if unknown, or 1 + an octahedral map in
// 15 × 15 steps.
fn outward_of(i: Instance, facing: u32) -> vec3f {
  if (facing == 0u) { return vec3f(0.0); }
  let n = unpack_normal(vec2f(f32((facing - 1u) % 15u), f32((facing - 1u) / 15u)) / 7.0 - 1.0);
  return normalize((G.view_from_world * vec4f(turn(i, n), 0.0)).xyz);
}

// Whether an atom at `p` on a tile of a block is not to be drawn (`Mask` in `layer.rs`): which rows there are, first where
// pairs have a lower number than another, and then from there on.
fn is_left_out(mask: u32, p: vec3f) -> bool {
  if (mask == 0u) { return false; }
  let half_a_row = 0.5 * f32((mask >> 15u) & 1u);
  let row = u32(clamp(round(p.x / 0.3567 - half_a_row), 0.0, 5.0));
  let pair = u32(clamp(floor(p.z / 0.2522250), 0.0, 5.0));
  let rows = select(mask, mask >> 6u, pair >= ((mask >> 12u) & 7u));
  return ((rows >> row) & 1u) == 0u;
}

fn sphere(vertex_index: u32, index: u32) -> Varying {
  let local = index - B.instance_base;
  let a = atoms[B.atom_base + local % B.atom_count];
  let which = B.instance_base + local / B.atom_count;
  let i = instances[which];

  var v: Varying;
  // Decide first, from the atom's place at rest: about half of them need no more work than this.
  let rest = (G.view_from_world * vec4f(place(i, a.position), 1.0)).xyz;
  // On the calculated surface byte 2 stores how far to open the
  // space-filling display, in place of a culling direction.
  let local_tile = (a.look >> 31u) != 0u;
  let detail = (a.look >> 16u) & 0xffu;
  let outward = outward_of(i, select(detail, 0u, local_tile));
  // Not if it sits on the far side of its part. The margin allows for atoms near edges, which can be seen from a little way
  // round.
  if (dot(outward, rest / max(length(rest), 1e-6)) > 0.45 || is_left_out(i.extent, a.position)) {
    v.clip = vec4f(0.0, 0.0, -1.0, 1.0);
    return v;
  }

  let paint = a.look & 0xffu;
  let openness = f32((a.look >> 8u) & 0xffu) / 255.0;
  let seed = (i.paint >> 8u) * 8191u + local % B.atom_count;
  let scale = length(i.row0.xyz);
  // Hydrogen, light and held by one bond, moves about one and a half times as far.
  let rms = bitcast<f32>(i.cells) * select(0.85, 1.25, paint == HYDROGEN);
  v.center = rest;
  if (rms > 0.0) {
    v.center = (G.view_from_world * vec4f(place(i, a.position + rms * wander(seed, G.lens.w)), 1.0)).xyz;
  }
  // Recorded atoms are cold. A negative amplitude opens up the
  // spheres for the ball-and-stick view of the contact distances.
  let sticks = select(max(0.0, -bitcast<f32>(i.cells)), f32(detail)/255.0, local_tile);
  v.radius = G.radii[paint / 4u][paint % 4u] * scale * (1.0 - select(0.74,0.86,local_tile) * sticks);

  // Smallest square, facing the eye, that covers the sphere's perspective outline.
  let away = max(length(v.center), 1e-6);
  let forward = v.center / away;
  let right = normalize(cross(forward, vec3f(0.0, 1.0, 0.0001)));
  let up = cross(right, forward);
  let sine = min(v.radius / away, 0.999);
  v.tiny = 1.0 - smoothstep(1.0, 4.0, 0.5 * G.viewport.y * v.radius / (G.lens.y * away));
  let reach = v.radius / sqrt(1.0 - sine * sine);
  let corner = vec2f(f32(vertex_index & 1u), f32(vertex_index >> 1u)) * 2.0 - 1.0;
  v.ray = v.center + (right * corner.x + up * corner.y) * reach;
  v.outward = outward;
  v.clip = G.clip_from_view * vec4f(v.ray, 1.0);
  if (v.center.z > -G.lens.z - v.radius) { v.clip = vec4f(0.0, 0.0, -1.0, 1.0); }

  let override_paint = i.paint & 0xffu;
  let main_paint = select(paint, override_paint, override_paint != 0xffu && paint != HYDROGEN);
  var color = G.palette[main_paint].rgb;
  // From afar, the solid that stands for a part has one plain colour, and so do its atoms.
  var plain = color;
  var belongs_to = main_paint;
  let owner = (a.look >> 24u) & 127u;
  if (owner > 0u) {
    // Hydrogen caps take a pale version of the part they belong to, so machines read as one colour. Others keep a third of their own.
    let part = select(owner - 1u, override_paint, override_paint != 0xffu);
    plain = G.palette[part].rgb;
    // Or there would be a line around every one of them.
    belongs_to = part;
    color = select(mix(plain, color, 0.33), mix(plain, vec3f(1.0), 0.30), paint == HYDROGEN);
  }
  v.albedo = mix(color * openness, plain, v.tiny);
  v.misc = vec4f(glow_of(i), f32(belongs_to), identity(i), haze_of(i));
  return v;
}

@vertex
fn vertex(@builtin(vertex_index) vertex_index: u32, @builtin(instance_index) index: u32) -> Varying {
  return sphere(vertex_index, index);
}

struct Hit { surface: Surface, position: vec3f };

fn trace(v: Varying) -> Hit {
  let ray = normalize(v.ray);
  let along = dot(ray, v.center);
  let miss = v.center - ray * along;
  let inside = v.radius * v.radius - dot(miss, miss);
  if (inside < 0.0) { discard; }
  let position = ray * (along - sqrt(inside));
  // Crowds of tiny spheres would shimmer, and shade each other black. From afar, a sphere is a dot on the surface that it
  // belongs to.
  let afar = select(-ray, v.outward, dot(v.outward, v.outward) > 0.5);
  let normal = normalize(mix((position - v.center) / v.radius, afar, v.tiny));
  return Hit(surface(v.albedo, v.misc.x, normal, u32(v.misc.y), v.misc.z, v.misc.w), position);
}

struct Pixel {
  @location(0) albedo: vec4f,
  @location(1) detail: vec4f,
  @builtin(frag_depth) depth: f32,
};

@fragment
fn ball(v: Varying) -> Pixel {
  let hit = trace(v);
  return Pixel(hit.surface.albedo, hit.surface.detail, clamp(G.lens.z / -hit.position.z, 0.0, 1.0));
}

@fragment
fn disc(v: Varying) -> Surface {
  return trace(v).surface;
}
