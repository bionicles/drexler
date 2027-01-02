// Solid machinery and blocks.

struct MeshInfo { half: vec3f, structure: f32 }; // structure: 0, or 1 for blocks of blocks; negative: with bevels

@group(1) @binding(0) var<storage, read> instances: array<Instance>;
@group(1) @binding(1) var<storage, read> infos: array<MeshInfo>;

struct Varying {
  @builtin(position) @invariant clip: vec4f,
  @location(0) view: vec3f,
  @location(1) normal: vec3f,
  @location(2) local: vec3f,           // position in the block's box, −1…1
  @location(3) local_normal: vec3f,
  @location(4) @interpolate(flat) instance: u32,
  @location(5) @interpolate(flat) paint: u32,
  @location(6) @interpolate(flat) structure: f32,
  @location(7) @interpolate(flat) mirrored: u32,
  @location(8) nanometres: vec3f,      // the same as `local`, but in true size
  @location(9) @interpolate(flat) length: f32, // of the whole block, nm
};

// The axes of an instance, in columns.
fn axes(i: Instance) -> mat3x3f {
  return transpose(mat3x3f(i.row0.xyz, i.row1.xyz, i.row2.xyz));
}

// 1: normal; 2: as bold as a real gap.
fn seam_strength(i: Instance) -> f32 { return f32(i.cells >> 27u) * 2.0 / 31.0; }

@vertex
fn vertex(
  @builtin(instance_index) index: u32,
  @location(0) position: vec3f,
  @location(1) normal: vec4f,
  @location(2) tag: vec4u, // paint, then the mesh's number in 24 bits
) -> Varying {
  let i = instances[index];
  let info = infos[tag.y | (tag.z << 8u) | (tag.w << 16u)];
  var out: Varying;
  // Fresh from being put together, a block's bevels are those of its pieces: a third as wide.
  let fresh = select(0.0, clamp(seam_strength(i) - 1.0, 0.0, 1.0), info.structure < 0.0);
  let shape = mix(position, sign(position) * info.half, fresh * 2.0 / 3.0);
  let world = place(i, shape);
  out.view = (G.view_from_world * vec4f(world, 1.0)).xyz;
  out.clip = G.clip_from_view * vec4f(out.view, 1.0);
  out.normal = (G.view_from_world * vec4f(turn(i, normal.xyz), 0.0)).xyz;
  out.local = shape / info.half;
  let m = axes(i);
  // Measured from the corner where a block begins: it grows at the other end, and upwards, and its atoms must stay where
  // they are.
  out.nanometres = (shape - info.half * vec3f(1.0, -1.0, 1.0)) * vec3f(length(m[0]), length(m[1]), length(m[2])) * G.grain.x;
  out.length = 2.0 * info.half.x * length(m[0]);
  out.local_normal = normal.xyz;
  out.instance = index;
  let override_paint = i.paint & 0xffu;
  out.paint = select(override_paint, tag.x, override_paint == 0xffu);
  out.structure = abs(info.structure);
  // A reflected instance shows its triangles the other way round.
  out.mirrored = u32(dot(cross(i.row0.xyz, i.row1.xyz), i.row2.xyz) < 0.0);
  return out;
}

fn in_light(index: u32, position: vec3f) -> vec4f {
  let world = place(instances[index], position);
  return G.shadow_from_view * G.view_from_world * vec4f(world, 1.0);
}

@vertex
fn shadow_vertex(@builtin(instance_index) index: u32, @location(0) position: vec3f) -> @builtin(position) vec4f {
  return in_light(index, position);
}

// Blocks are made of blocks. At 1/3, 1/9, 1/27… of the box, draw seams between cells, and give the parts of microblocks
// the paint that the recipe calls for. Each level fades out before it gets too fine to resolve, leaving the coarser
// paint. `size` is the length of the box.
fn blockwork(albedo: vec3f, paint: u32, local: vec3f, normal: vec3f, structure: f32, strength: f32, size: f32) -> vec3f {
  let p = clamp(local * 0.5 + 0.5, vec3f(0.0005), vec3f(0.9995));
  let slope = fwidth(p);
  // Ignore the axis a face is perpendicular to: its coordinate is constant there.
  let facing = 1.0 - smoothstep(vec3f(0.75), vec3f(0.92), abs(normal));
  var color = albedo;
  var kind = paint;
  var line = 0.0;
  var n = 3.0;
  for (var level = 0; level < 5; level++) {
    let q = p * n;
    let width = slope * n;
    let coarse = 1.0 - smoothstep(0.05, 0.14, max(width.x, max(width.y, width.z)));
    // Bold seams stand for real gaps, which never fade out. How strong they look from afar was measured: like this,
    // the picture changes least when 27 blocks become one.
    let real = select(0.0, 0.75 * clamp(strength - 1.0, 0.0, 1.0), level == 0);
    let painted = max(coarse, real);
    let visible = min(strength, 1.0) * painted;
    if (painted <= 0.0 || structure == 0.0 || (G.grain.x > 0.0 && size * G.grain.x < n * G.grain.y)) { break; }

    let cell = vec3u(q);
    if (G.grain.w > 0.0 && abs(log(size * 3.0 / (n * G.grain.w))) < 0.5 * log(3.0)) {
      let middles = select(vec2u(0u), vec2u(1u), cell.yz % 3u == vec2u(1u));
      let sort = middles.x + middles.y;
      kind = (G.recipes[kind / 4u][kind % 4u] >> (8u * sort)) & 0xffu;
      color = mix(color, G.palette[kind].rgb, painted);
    }
    // Without seams, there is only the paint, which is the same all along the block.
    if (visible <= 0.0) { break; }
    color *= 1.0 + (hash31(cell) - 0.5) * visible * 0.09 / f32(level + 1);

    let px = abs(fract(q - 0.5) - 0.5) / max(width, vec3f(1e-6));
    // Joints are between cells, not at the rim of the block.
    let between = step(vec3f(0.5), q) * step(q, vec3f(n - 0.5));
    let on = (1.0 - smoothstep(vec3f(0.4), vec3f(1.3), px / max(G.look.w, 1.0))) * facing * between;
    let bold = select(1.0, max(strength, 1.0), level == 0);
    line = max(line, max(on.x, max(on.y, on.z)) * visible * bold * (1.0 - 0.16 * f32(level)));
    n *= 3.0;
  }
  return color * (1.0 - 0.42 * line);
}

// Whether the ninth of the block that `local` is in has been left out.
fn is_missing(i: Instance, local: vec3f) -> bool {
  let cell = vec3u(clamp(floor((local * 0.5 + 0.5) * 3.0), vec3f(0.0), vec3f(2.0)));
  return ((i.cells >> (cell.x + 3u * cell.y + 9u * cell.z)) & 1u) == 0u;
}

// Where a line of sight goes, relative to the eye, but along the axes of the scene.
fn unturned(view: vec3f) -> vec3f {
  return view * mat3x3f(G.view_from_world[0].xyz, G.view_from_world[1].xyz, G.view_from_world[2].xyz);
}

// Open sections of the frame. At car scale a member represents a bundle.
// Use the true spacing at the last visible scale and stop cutting holes
// before a member narrows to two pixels. Both depth passes use this test.
fn opening(v: Varying, p: vec3f, n: vec3f) -> bool {
  let effect = instances[v.instance].extent;
  // Rejected body on the roller feed. Only material upstream of the
  // teeth survives. Use the same plane for depth and colour.
  if ((effect >> 16u) == 0xa702u && v.structure != 0.0 &&
      v.local.x * 3.9 > 2.0 - 4.0 * unpack2x16unorm(effect).x) { return true; }
  let size = v.length * G.grain.x;
  if (v.paint != 0u || v.structure == 0.0 || size < 430000.0) { return false; }
  let axis = abs(n);
  let uv = select(select(p.xy, p.xz, axis.y > axis.z), p.yz, axis.x > max(axis.y, axis.z));
  let pitch = 5e6 + 68e6 * smoothstep(35e6, 105e6, size) + 247e6 * smoothstep(210e6, 500e6, size);
  let pixel = 2.0 * G.lens.y * abs(v.view.z) * G.grain.x / G.viewport.y;
  let clear = smoothstep(1.8, 3.1, 0.086 * pitch / max(pixel, 1.0));
  let d = abs(fract(uv / pitch) - 0.5);
  let edge = min(0.5 - max(d.x, d.y), 0.7071 * abs(d.x - d.y));
  return edge > mix(0.23, 0.043, clear);
}

// Finds what is nearest, so that atoms are only looked up there.
@fragment
fn nearest(v: Varying) {
  if (opening(v,v.nanometres,v.local_normal) || is_missing(instances[v.instance], v.local) || near_hole(unturned(v.view))) { discard; }
}

@fragment
fn fragment(v: Varying, @builtin(front_facing) front: bool) -> Surface {
  let i = instances[v.instance];
  // All derivatives come before any discard.
  let worked = blockwork(G.palette[v.paint].rgb, v.paint, v.local, v.local_normal, v.structure, seam_strength(i), v.length);
  if (opening(v,v.nanometres,v.local_normal) || is_missing(i, v.local)) { discard; }

  var normal = normalize(v.normal);
  var albedo = worked;
  let is_cut = front == (v.mirrored == 1u);
  if (is_cut) {
    // Seen from inside: shade as if the solid were cut here.
    normal = normalize(-v.view);
    albedo = 0.72 * G.palette[v.paint].rgb;
  }
  if (G.grain.x > 0.0 && !is_cut) {
    var m = axes(i);
    m = mat3x3f(normalize(m[0]), normalize(m[1]), normalize(m[2]));
    let world = unturned(v.view);
    let pixels = 0.5 * G.viewport.y / (G.lens.y * -v.view.z * G.grain.x);
    let oxygen = (i.extent >> 16u) == 0xa705u;
    let seen = grain_at(v.nanometres, normalize(world) * m, normalize(v.local_normal), pixels, world, top_of(select(i.extent,0u,oxygen)));
    if (seen.tint.y < 0.0) { discard; }
    normal = normalize((G.view_from_world * vec4f(m * seen.normal, 0.0)).xyz);
    let cap = select(vec3f(1.0),G.palette[20u].rgb,oxygen);
    albedo = mix(albedo, mix(albedo, cap, seen.tint.x) * seen.tint.y, seen.tint.z);
  }
  // Illustrative tap response on every surviving surface of the frame.
  if ((i.extent >> 16u) == 0xa701u && v.structure != 0.0) {
    let point = v.local * vec3f(3.90, 1.32, 1.72);
    let delay = distance(point, vec3f(1.92,0.43,0.0));
    let phase = 5.05 * unpack2x16unorm(i.extent).x - 0.28 - delay;
    let pulse = 1.0 - smoothstep(0.04,0.39,abs(phase));
    albedo = mix(albedo, G.palette[14u].rgb, select(0.84, 0.46, v.paint == 1u) * pulse);
  }
  return surface(albedo, glow_of(i), normal, v.paint, identity(i), haze_of(i));
}

// Blocks that a surface runs through are drawn as unit cubes, of which only one layer is there: what lies between two
// parallel planes.
struct Layer { across: vec3f, extent: vec2f };

fn layer_of(i: Instance) -> Layer {
  let flat = vec2f(f32(i.cells & 0x1fffu), f32((i.cells >> 13u) & 0x1fffu)) / 8191.0 * 2.0 - 1.0;
  return Layer(unpack_normal(flat), unpack2x16unorm(i.extent) * 4.0 - 2.0);
}

struct CutSurface {
  @location(0) albedo: vec4f,
  @location(1) detail: vec4f,
  @builtin(frag_depth) depth: f32,
};

@fragment
fn cut(v: Varying, @builtin(front_facing) front: bool) -> CutSurface {
  let i = instances[v.instance];
  let layer = layer_of(i);
  // The model matrix by columns. They are at right angles, so this is easy to undo.
  let m = axes(i);
  let stretch = vec3f(dot(m[0], m[0]), dot(m[1], m[1]), dot(m[2], m[2]));
  let eye = -2.0 * (vec3f(i.row0.w, i.row1.w, i.row2.w) * m) / stretch;

  let outer = front == (v.mirrored == 0u);
  let near = dot(layer.across, eye);
  let far = dot(layer.across, v.local);
  // Where the line of sight enters the layer, if the eye is not between its planes.
  let below = near < layer.extent.x;
  let border = select(layer.extent.y, layer.extent.x, below);
  let entry = eye + (v.local - eye) * (border - near) / (far - near);

  // On the outside of the cube, show the cube. Behind a part that is missing, show where the layer begins instead.
  let p = select(entry, v.local, outer);
  let facing = select(layer.across, -layer.across, below);
  let flat = select(facing, v.local_normal, outer);
  let worked = blockwork(G.palette[v.paint].rgb, v.paint, p, normalize(flat), v.structure, seam_strength(i), v.length);

  if (opening(v,0.5*p*sqrt(stretch)*G.grain.x,flat)) { discard; }
  if (outer) {
    if (far < layer.extent.x || far > layer.extent.y) { discard; }
  } else {
    let between = near >= layer.extent.x && near <= layer.extent.y;
    let reached = (border - near) / (far - near);
    if (between || reached <= 0.0 || reached > 1.0 || any(abs(entry) > vec3f(1.0))) { discard; }
  }
  let turned = (G.view_from_world * vec4f(m * (facing / stretch), 0.0)).xyz;
  let normal = normalize(select(turned, v.normal, outer));
  let clip = G.clip_from_view * G.view_from_world * vec4f(place(i, 0.5 * p), 1.0);
  let seen = surface(worked, glow_of(i), normal, v.paint, identity(i), haze_of(i));
  return CutSurface(seen.albedo, seen.detail, clip.z / clip.w);
}

struct CutShadow { @builtin(position) clip: vec4f, @location(0) along: f32, @location(1) @interpolate(flat) extent: vec2f };

@vertex
fn cut_shadow_vertex(@builtin(instance_index) index: u32, @location(0) position: vec3f) -> CutShadow {
  let layer = layer_of(instances[index]);
  return CutShadow(in_light(index, position), 2.0 * dot(layer.across, position), layer.extent);
}

@fragment
fn cut_shadow(v: CutShadow) {
  if (v.along < v.extent.x || v.along > v.extent.y) { discard; }
}
