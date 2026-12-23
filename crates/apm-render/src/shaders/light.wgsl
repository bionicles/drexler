// Half-resolution lighting: ambient occlusion in r, sunlight in g.

@group(1) @binding(0) var depth_map: texture_depth_2d;
@group(1) @binding(1) var detail_map: texture_2d<f32>;
@group(1) @binding(2) var shadow_map: texture_depth_2d;
@group(1) @binding(3) var shadow_sampler: sampler_comparison;

const DIRECTIONS = 3;
const STEPS = 5;
// Occlusion reaches a fixed fraction of the *image*, not of the world, so it looks the same at
// every magnification.
const REACH = 0.075;

struct Point { depth: f32, position: vec3f }

// The depth pixel nearest to `uv`, and where *that pixel* is. Using `uv` itself for the position would
// make flat slanted surfaces look bumpy.
fn point_at(uv: vec2f) -> Point {
  let size = vec2f(textureDimensions(depth_map));
  let pixel = floor(clamp(uv * size, vec2f(0.0), size - 1.0));
  let depth = textureLoad(depth_map, vec2i(pixel), 0);
  return Point(depth, eye_position((pixel + 0.5) / size, depth));
}

fn occlusion(uv: vec2f, p: vec3f, n: vec3f, noise: f32) -> f32 {
  let aspect = vec2f(G.viewport.y / G.viewport.x, 1.0);
  let world_reach = REACH * 2.0 * G.lens.y * -p.z;
  var blocked = 0.0;
  for (var d = 0; d < DIRECTIONS; d++) {
    let angle = (f32(d) + noise) * 3.14159265 / f32(DIRECTIONS);
    let direction = vec2f(cos(angle), sin(angle)) * aspect;
    for (var side = -1.0; side <= 1.0; side += 2.0) {
      var horizon = 0.0;
      for (var s = 0; s < STEPS; s++) {
        let t = (f32(s) + 0.35 + 0.65 * fract(noise * 7.13 + f32(d) * 0.37)) / f32(STEPS);
        let at = uv + direction * side * t * t * REACH;
        let q = point_at(at).position - p;
        let far = length(q);
        let near = clamp(1.0 - far / world_reach, 0.0, 1.0);
        horizon = max(horizon, (dot(q, n) / max(far, 1e-7) - 0.06) * near);
      }
      blocked += horizon;
    }
  }
  return clamp(1.0 - 1.25 * blocked / f32(DIRECTIONS * 2), 0.0, 1.0);
}

// How fast shadow-map depth changes across a surface with normal `n`, per unit of shadow-map x and y.
// Without this, a soft shadow's wide footprint makes slanted surfaces shade themselves in stripes.
fn receiver_slope(n: vec3f) -> vec2f {
  let t = normalize(cross(n, select(vec3f(1.0, 0.0, 0.0), vec3f(0.0, 1.0, 0.0), abs(n.x) > 0.5)));
  let a = (G.shadow_from_view * vec4f(t, 0.0)).xyz;
  let b = (G.shadow_from_view * vec4f(cross(n, t), 0.0)).xyz;
  let area = a.x * b.y - a.y * b.x;
  let slope = vec2f(a.z * b.y - b.z * a.y, b.z * a.x - a.z * b.x);
  // Nearly edge-on to the sun: no slope is right, and hardly any light arrives anyway.
  let least = 0.12 * length(cross(a, b));
  return slope / select(max(area, least), min(area, -least), area < 0.0);
}

fn sunlight(p: vec3f, n: vec3f, noise: f32) -> f32 {
  let away = -p.z;
  let at = G.shadow_from_view * vec4f(p + n * away * 0.004, 1.0);
  let uv = vec2f(at.x * 0.5 + 0.5, 0.5 - at.y * 0.5);
  let edge = max(abs(at.x), abs(at.y));
  if (edge > 1.0 || at.z < 0.0 || at.z > 1.0) { return 1.0; }
  let slope = receiver_slope(n);
  // The sampler blends neighbouring texels, whose middles are up to a texel away.
  let nearest = at.z - (abs(slope.x) + abs(slope.y)) * 2.0 / f32(textureDimensions(shadow_map).x);
  var lit = 0.0;
  for (var i = 0; i < 8; i++) {
    let r = sqrt((f32(i) + 0.5) / 8.0) * 0.0045;
    let a = f32(i) * 2.399963 + noise * 6.2831853;
    let step = r * vec2f(cos(a), sin(a));
    let z = nearest + dot(slope, step * 2.0);
    lit += textureSampleCompareLevel(shadow_map, shadow_sampler, uv + step * vec2f(1.0, -1.0), z);
  }
  return mix(lit / 8.0, 1.0, smoothstep(0.85, 1.0, edge));
}

@fragment
fn light(s: Screen) -> @location(0) vec4f {
  let here = point_at(s.uv);
  if (here.depth <= 0.0) { return vec4f(1.0); }
  let size = vec2f(textureDimensions(detail_map));
  let n = unpack_normal(textureLoad(detail_map, vec2i(s.uv * size), 0).xy);
  let noise = dither(s.pixel.xy);
  return vec4f(occlusion(s.uv, here.position, n, noise), sunlight(here.position, n, noise), 0.0, 1.0);
}
