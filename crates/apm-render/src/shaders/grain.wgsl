// The atoms that flat surfaces are made of. Nothing stores them: every kind of face repeats a small rectangle, and
// each pixel looks up which of its atoms it would see.

const CARBON = 18u;
const HYDROGEN = 19u;

// How far the carbon on top of a block is below its hydrogen, nm.
const BARE = 0.089;
// A bare block is drawn lower by so much (`BARE` in `blocks.rs`): its carbon atoms touch the outside.
const LOWER = 0.044;
// How high the carbon atoms of a layer are above the bottom of a block: `LOWEST` in `facet.rs`, and so much more for every layer.
const LOWEST = -0.159;
const LAYER = 0.12611;
// How much higher than its layers a block is drawn (`RIM` in `mills`), and after how far its atoms repeat along it.
const RIM = 0.03;
const ROW = 0.3567;

struct Grain {
  normal: vec3f,   // in the axes of the object
  tint: vec3f,     // how white, how bright, and how clearly atoms show at all
};

// Whether something at `p`, seen from the eye, is where recorded atoms take the place of the pattern: in a hexagon with
// two sides across z, in the top of a block, but not in the next layer above.
fn in_hole(p: vec3f) -> bool {
  for (var i = 0u; i < u32(G.grain.z); i++) {
    let away = (p - G.holes[i].xyz) * G.grain.x;
    let across = max(abs(away.z), abs(away.x) * 0.8660254 + abs(away.z) * 0.5);
    if (across < G.holes[i].w && abs(away.y) < 0.1) { return true; }
  }
  return false;
}

// Whether `p` is so close to one of those places that it takes a closer look to tell.
fn near_hole(p: vec3f) -> bool {
  for (var i = 0u; i < u32(G.grain.z); i++) {
    let away = (p - G.holes[i].xyz) * G.grain.x;
    if (length(away.xz) < 1.2 * G.holes[i].w + 0.6 && abs(away.y) < 1.2) { return true; }
  }
  return false;
}

// What the top of a block from a mill looks like while it grows (`Instance::surface`).
struct Top {
  shift: f32,    // how far the newest layer is shifted both ways, in patterns: every other one by half
  is_bare: bool, // whether it has no hydrogen yet
  end: f32,      // at the sides, no atoms are higher than this, nm
  begins: vec2f, // how far along the block and above its bottom the piece that is drawn begins, nm
};

fn top_of(extent: u32) -> Top {
  let layers = extent & 0xffu;
  let below = f32((extent >> 8u) & 0xffu);
  let end = select(1e9, LOWEST + (f32(layers) + 0.5) * LAYER, layers > 0u);
  let along = f32((extent >> 16u) & 0x3fffu) / 16384.0 * ROW;
  let begins = vec2f(along, select(0.0, below * LAYER + RIM, below > 0.0));
  return Top(0.5 * f32((extent >> 30u) & 1u), (extent >> 31u) != 0u, end, begins);
}

// What a line of sight along `ray` meets at `place` on a face with normal `n`. All in the object's axes and nanometres;
// `pixels` is how many of them a nanometre covers, and `world` is the same place seen from the eye. A negative brightness
// means that there is nothing here.
fn grain_at(place: vec3f, ray: vec3f, n: vec3f, pixels: f32, world: vec3f, top: Top) -> Grain {
  let p = place + vec3f(top.begins, 0.0);
  let hydrogen = G.radii[HYDROGEN / 4u][HYDROGEN % 4u];
  let carbon = G.radii[CARBON / 4u][CARBON % 4u];
  let clarity = smoothstep(1.0, 3.5, pixels * hydrogen);
  if (clarity <= 0.0) { return Grain(n, vec3f(0.0, 1.0, 0.0)); }

  let size = abs(n);
  let axis = select(select(2u, 1u, size.y >= size.z), 0u, size.x >= max(size.y, size.z));
  let u = (axis + 1u) % 3u;
  let v = (axis + 2u) % 3u;
  let up = sign(n[axis]);
  // On the face, and away from it.
  let sight = vec3f(ray[u], ray[v], min(ray[axis] * up, -0.08));
  let cell = G.facets[axis].cell.xy;
  let is_top = axis == 1u && up > 0.0;
  // Atoms are as dark as they are deep. On a bare top, that counts from the carbon.
  let is_bare = is_top && top.is_bare;
  let surface = select(0.0, BARE, is_bare);
  let lower = select(0.0, LOWER, is_bare);
  // At the end of a block that is away from the corner where patterns begin, neighbours pair up with the other neighbour.
  let is_far = axis == 0u && up < 0.0;
  let start = vec2f(p[u], p[v]) - select(0.0, top.shift, is_top) * cell + select(vec2f(0.0), vec2f(0.0, 0.25), is_far) * cell;

  let holed = axis == 1u && G.grain.z > 0.0;
  if (holed && up < 0.0 && in_hole(world)) { return Grain(n, vec3f(0.0, -1.0, 0.0)); }
  // A flat line of sight passes over several atoms before it is as deep as their middles, and may graze any of them.
  // Atoms of a few pixels do not need as many looks.
  let most = clamp(pixels * hydrogen, 1.0, 5.0);
  let looks = u32(clamp(ceil(hydrogen / -sight.z / 0.16), 1.0, most));
  var nearest = 1e9;
  var recorded = false;
  var normal = vec3f(0.0, 0.0, 1.0);
  var tint = vec2f(0.0, 0.25);
  for (var i = 0u; i < u32(G.facets[axis].cell.z); i++) {
    let atom = G.facets[axis].atoms[i];
    if (is_bare && atom.w > 0.5) { continue; }
    let radius = select(carbon, hydrogen, atom.w > 0.5);
    for (var look = 0u; look < looks; look++) {
      // Where the line is as deep as the atom's middle, or on its way there, and the nearest of its copies to there.
      let deep = (atom.z + hydrogen - lower) / -sight.z;
      let along = deep - f32(look) / f32(looks) * radius / -sight.z;
      let apart = atom.xy - (start + sight.xy * along);
      let flat = apart - cell * round(apart / cell);
      if (axis != 1u && select(start.y + sight.y * along + flat.y, start.x + sight.x * along + flat.x, axis == 0u) > top.end) { continue; }
      let middle = vec3f(flat, sight.z * (deep - along));
      let past = dot(middle, sight) / dot(sight, sight);
      let miss = middle - sight * past;
      let inside = radius * radius - dot(miss, miss);
      if (inside <= 0.0) { continue; }
      let back = past - sqrt(inside / dot(sight, sight));
      if (along + back < nearest) {
        nearest = along + back;
        let off = flat + sight.xy * along; // z, then x
        recorded = holed && in_hole(world + vec3f(off.y, 0.0, off.x) / G.grain.x);
        normal = (sight * back - middle) / radius;
        // Outlined in ink like everything else, unless the line would be as thick as the atom.
        let rim = smoothstep(0.7, 1.7, (radius - sqrt(dot(miss, miss))) * pixels);
        let ink = 0.62 * smoothstep(4.0, 9.0, radius * pixels);
        tint = vec2f(0.30 * atom.w, (1.0 - 2.2 * (atom.z - surface)) * (1.0 - ink * (1.0 - rim)));
      }
    }
  }
  // Where the atom in sight is a recorded one, that will be drawn on its own.
  if (recorded || (holed && nearest > 1e8 && in_hole(world))) { return Grain(n, vec3f(0.0, -1.0, 0.0)); }
  var turned = vec3f(0.0);
  turned[u] = normal.x;
  turned[v] = normal.y;
  turned[axis] = normal.z * up;
  return Grain(normalize(mix(n, turned, clarity)), vec3f(tint, clarity));
}
