// Shared by every pass.

struct Globals {
  clip_from_view: mat4x4f,
  view_from_world: mat4x4f,
  shadow_from_view: mat4x4f,
  sun: vec4f,        // view-space direction to the light; w: shadow strength
  viewport: vec4f,   // width, height, 1/width, 1/height of the internal image
  lens: vec4f,       // tan(half fov) x, y; near plane; thermal clock
  look: vec4f,       // outline width px; occlusion strength; darkness 0–1; pixels per CSS pixel
  haze: vec4f,       // shade of deep recesses, which detail too small to see dissolves into; w: veil
  backdrop: vec4f,   // background colour at the centre
  vignette: vec4f,   // background colour at the edges
  ink: vec4f,        // outline colour
  palette: array<vec4f, 25>, // linear rgb; a: gloss
  radii: array<vec4f, 7>,    // atom radius by paint, packed four to a vector
  recipes: array<vec4u, 7>,  // paints of a block's corner, edge and core bars, by paint
  grain: vec4f,              // nanometres per unit of length, or 0; width of the smallest blocks, nm; number of holes; length of a microblock
  facets: array<Pattern, 3>, // atoms on flat faces, by the axis that they face
  holes: array<vec4f, 16>,   // where recorded atoms take their place: centre, seen from the eye, and half width in nm
};

// A rectangle of atoms that repeats: its sides and how many there are; for each its place, depth, and 1 for hydrogen.
struct Pattern { cell: vec4f, atoms: array<vec4f, 24> };

@group(0) @binding(0) var<uniform> G: Globals;

struct Instance {
  row0: vec4f,
  row1: vec4f,
  row2: vec4f,
  light: u32,  // haze and glow
  extent: u32, // for layers of blocks: from where, to where
  cells: u32,
  paint: u32,
};

// What tells the object from its neighbours, 0–1. It stays the same from frame to frame.
fn identity(i: Instance) -> f32 { return f32(i.paint >> 8u) / 16777216.0; }

fn haze_of(i: Instance) -> f32 { return unpack2x16snorm(i.light).x; }
fn glow_of(i: Instance) -> f32 { return unpack2x16snorm(i.light).y; }

fn place(i: Instance, p: vec3f) -> vec3f {
  let q = vec4f(p, 1.0);
  return vec3f(dot(i.row0, q), dot(i.row1, q), dot(i.row2, q));
}
fn turn(i: Instance, n: vec3f) -> vec3f {
  return vec3f(dot(i.row0.xyz, n), dot(i.row1.xyz, n), dot(i.row2.xyz, n));
}

fn hash11(x: u32) -> f32 {
  var h = x * 747796405u + 2891336453u;
  h = ((h >> ((h >> 28u) + 4u)) ^ h) * 277803737u;
  return f32((h >> 22u) ^ h) / 4294967295.0;
}
fn hash31(p: vec3u) -> f32 {
  return hash11(p.x + 1619u * p.y + 31337u * p.z);
}

// Octahedral packing of unit vectors into two numbers.
fn pack_normal(n: vec3f) -> vec2f {
  let p = n.xy / (abs(n.x) + abs(n.y) + abs(n.z));
  let folded = (1.0 - abs(p.yx)) * select(vec2f(-1.0), vec2f(1.0), p >= vec2f(0.0));
  return select(folded, p, n.z >= 0.0);
}
fn unpack_normal(p: vec2f) -> vec3f {
  let z = 1.0 - abs(p.x) - abs(p.y);
  let t = max(-z, 0.0);
  return normalize(vec3f(p + select(vec2f(t), vec2f(-t), p >= vec2f(0.0)), z));
}

struct Surface {
  @location(0) albedo: vec4f, // rgb, glow
  @location(1) detail: vec4f, // packed normal, paint + object id, haze
};
fn surface(albedo: vec3f, glow: f32, normal: vec3f, paint: u32, id: f32, haze: f32) -> Surface {
  return Surface(vec4f(albedo, 0.5 + 0.5 * clamp(glow, -1.0, 1.0)), vec4f(pack_normal(normal), f32(paint) + 0.05 + 0.9 * id, haze));
}

// Depth is reversed with an infinite far plane: near/z. It is linear in screen space on any plane.
fn eye_depth(depth: f32) -> f32 { return G.lens.z / max(depth, 1e-9); }
fn eye_position(uv: vec2f, depth: f32) -> vec3f {
  let ndc = vec2f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0);
  return vec3f(ndc * G.lens.xy, -1.0) * eye_depth(depth);
}

// Interleaved gradient noise (Jimenez 2014): blurs away cleanly.
fn dither(pixel: vec2f) -> f32 {
  return fract(52.9829189 * fract(dot(pixel, vec2f(0.06711056, 0.00583715))));
}
