// Solid machinery and blocks.

struct MeshInfo { half: vec3f, structure: f32 }; // structure: 0, or 1 + plain subdivisions; negative: with bevels

@group(1) @binding(0) var<storage, read> instances: array<Instance>;
@group(1) @binding(1) var<storage, read> infos: array<MeshInfo>;

struct Varying {
  @builtin(position) clip: vec4f,
  @location(0) view: vec3f,
  @location(1) normal: vec3f,
  @location(2) local: vec3f,           // position in the block's box, −1…1
  @location(3) local_normal: vec3f,
  @location(4) @interpolate(flat) instance: u32,
  @location(5) @interpolate(flat) paint: u32,
  @location(6) @interpolate(flat) structure: f32,
  @location(7) @interpolate(flat) mirrored: u32,
};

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
  out.local_normal = normal.xyz;
  out.instance = index;
  let override_paint = i.paint & 0xffu;
  out.paint = select(override_paint, tag.x, override_paint == 0xffu);
  out.structure = abs(info.structure);
  // A reflected instance shows its triangles the other way round.
  out.mirrored = u32(dot(cross(i.row0.xyz, i.row1.xyz), i.row2.xyz) < 0.0);
  return out;
}

@vertex
fn shadow_vertex(@builtin(instance_index) index: u32, @location(0) position: vec3f) -> @builtin(position) vec4f {
  let world = place(instances[index], position);
  return G.shadow_from_view * G.view_from_world * vec4f(world, 1.0);
}

// Blocks are made of blocks. At 1/3, 1/9, 1/27… of the box, draw seams between cells and give each
// cell the paint its parent's recipe calls for; each level fades out before it gets too fine to
// resolve, leaving the coarser paint.
fn blockwork(albedo: vec3f, paint: u32, local: vec3f, normal: vec3f, structure: f32, strength: f32) -> vec3f {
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
    let visible = min(strength, 1.0) * max(coarse, real);
    if (visible <= 0.0 || structure == 0.0) { break; }

    let cell = vec3u(q);
    if (f32(level) + 1.0 >= structure) {
      let middles = select(vec3u(0u), vec3u(1u), cell % 3u == vec3u(1u));
      let sort = middles.x + middles.y + middles.z;
      kind = (G.recipes[kind / 4u][kind % 4u] >> (8u * sort)) & 0xffu;
      color = mix(color, G.palette[kind].rgb, visible);
    }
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

@fragment
fn fragment(v: Varying, @builtin(front_facing) front: bool) -> Surface {
  let i = instances[v.instance];
  // All derivatives come before any discard.
  let worked = blockwork(G.palette[v.paint].rgb, v.paint, v.local, v.local_normal, v.structure, seam_strength(i));
  let cell = vec3u(clamp(floor((v.local * 0.5 + 0.5) * 3.0), vec3f(0.0), vec3f(2.0)));
  if (((i.cells >> (cell.x + 3u * cell.y + 9u * cell.z)) & 1u) == 0u) { discard; }

  var normal = normalize(v.normal);
  var albedo = worked;
  if (front == (v.mirrored == 1u)) {
    // Seen from inside: shade as if the solid were cut here.
    normal = normalize(-v.view);
    albedo = 0.72 * G.palette[v.paint].rgb;
  }
  return surface(albedo, i.glow, normal, v.paint, identity(i), i.haze);
}
