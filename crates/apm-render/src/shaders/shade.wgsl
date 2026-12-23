// Gathers everything known about a pixel into a `Look`, then asks the style plugin for a colour.
//
// A style is a WGSL file that defines
//     fn style(l: Look) -> vec3f            colour of a surface pixel, linear
//     fn style_line() -> vec3f              ink colour, linear
//     fn style_haze() -> vec3f              what detail too small to see dissolves into, linear
//     fn style_backdrop(uv: vec2f) -> vec3f colour where nothing was drawn, linear

@group(1) @binding(0) var albedo_map: texture_2d<f32>;
@group(1) @binding(1) var detail_map: texture_2d<f32>;
@group(1) @binding(2) var depth_map: texture_depth_2d;
@group(1) @binding(3) var light_map: texture_2d<f32>;

struct Look {
  albedo: vec3f,
  glow: f32,
  gloss: f32,
  paint: u32,
  normal: vec3f,   // view space
  view: vec3f,     // unit vector towards the eye
  position: vec3f, // view space
  occlusion: f32,  // 1: open
  sun: f32,        // 1: lit
  outline: f32,    // silhouettes and gaps, 0–1
  crease: f32,     // edges within an object, 0–1
  uv: vec2f,
  pixel: vec2f,
};

fn detail_at(p: vec2i) -> vec4f {
  return textureLoad(detail_map, clamp(p, vec2i(0), vec2i(G.viewport.xy) - 1), 0);
}
fn depth_at(p: vec2i) -> f32 {
  return textureLoad(depth_map, clamp(p, vec2i(0), vec2i(G.viewport.xy) - 1), 0);
}

// Occlusion and sunlight, upsampled from half resolution without crossing depth edges.
fn light_at(uv: vec2f, depth: f32) -> vec2f {
  let size = vec2f(textureDimensions(light_map));
  let at = uv * size - 0.5;
  let base = floor(at);
  let f = at - base;
  var sum = vec2f(0.0);
  var total = 0.0;
  for (var i = 0; i < 4; i++) {
    let o = vec2f(f32(i & 1), f32(i >> 1u));
    let q = clamp(base + o, vec2f(0.0), size - 1.0);
    let other = depth_at(vec2i((q + 0.5) / size * G.viewport.xy));
    let bilinear = mix(1.0 - f.x, f.x, o.x) * mix(1.0 - f.y, f.y, o.y);
    let weight = (bilinear + 0.01) * (exp(-abs(other - depth) / max(depth, 1e-6) * 80.0) + 1e-4);
    sum += textureLoad(light_map, vec2i(q), 0).rg * weight;
    total += weight;
  }
  return sum / total;
}

// Outlines from second differences of depth (zero on any flat surface), object ids and normals.
fn edges(pixel: vec2i, depth: f32, detail: vec4f) -> vec2f {
  let r = max(1.0, G.look.x);
  let normal = unpack_normal(detail.xy);
  var jump = 0.0;
  var change = 0.0;
  var bend = 0.0;
  for (var i = 0; i < 4; i++) {
    let a = f32(i) * 0.78539816;
    let o = vec2i(round(vec2f(cos(a), sin(a)) * r));
    let da = depth_at(pixel + o);
    let db = depth_at(pixel - o);
    jump = max(jump, abs(da + db - 2.0 * depth) / max(depth, max(da, db)));
    let ta = detail_at(pixel + o);
    let tb = detail_at(pixel - o);
    change = max(change, step(0.012, max(abs(ta.z - detail.z), abs(tb.z - detail.z))));
    bend = max(bend, 1.0 - min(dot(unpack_normal(ta.xy), normal), dot(unpack_normal(tb.xy), normal)));
  }
  let silhouette = smoothstep(0.006, 0.03, jump);
  return vec2f(max(silhouette, 0.62 * change), smoothstep(0.12, 0.7, bend));
}

@fragment
fn shade(s: Screen) -> @location(0) vec4f {
  let pixel = vec2i(s.pixel.xy);
  let depth = depth_at(pixel);
  if (depth <= 0.0) { return vec4f(style_backdrop(s.uv), 1.0); }
  let detail = detail_at(pixel);
  let albedo = textureLoad(albedo_map, pixel, 0);
  let light = light_at(s.uv, depth);
  let edge = edges(pixel, depth, detail);
  let position = eye_position(s.uv, depth);
  let paint = u32(detail.z);
  let haze = clamp(detail.w, 0.0, 1.0);
  let fade = clamp(-detail.w, 0.0, 1.0); // the same towards the backdrop, for things in front of nothing
  // Light of its own if positive, heat if negative.
  let glow = albedo.a * 2.0 - 1.0;
  let heat = smoothstep(0.01, 1.0, -glow);
  let look = Look(
    albedo.rgb, max(glow - 0.01, 0.0), G.palette[min(paint, 23u)].a, paint,
    unpack_normal(detail.xy), normalize(-position), position,
    mix(1.0, light.x, G.look.y), light.y,
    edge.x * (1.0 - haze) * (1.0 - fade), edge.y * (1.0 - haze) * (1.0 - fade), s.uv, s.pixel.xy,
  );
  let cold = style(look);
  let warm = mix(cold, cold * vec3f(1.0, 0.42, 0.22) + vec3f(0.42, 0.07, 0.0), 0.85 * heat);
  let surface = mix(warm, style_haze(), haze);
  return vec4f(mix(surface, style_backdrop(s.uv), max(G.haze.w, fade)), 1.0);
}
