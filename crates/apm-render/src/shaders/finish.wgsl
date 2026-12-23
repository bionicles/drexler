// Antialiasing (FXAA, after Lottes), scaling to the display, and output encoding.

@group(1) @binding(0) var image: texture_2d<f32>;
@group(1) @binding(1) var smooth_sampler: sampler;

fn encode(c: vec3f) -> vec3f {
  let low = c * 12.92;
  let high = 1.055 * pow(max(c, vec3f(0.0031308)), vec3f(1.0 / 2.4)) - 0.055;
  return select(high, low, c <= vec3f(0.0031308));
}
fn tap(uv: vec2f) -> vec3f { return textureSampleLevel(image, smooth_sampler, uv, 0.0).rgb; }
fn luma(c: vec3f) -> f32 { return sqrt(dot(c, vec3f(0.299, 0.587, 0.114))); }

@fragment
fn finish(s: Screen) -> @location(0) vec4f {
  let px = 1.0 / vec2f(textureDimensions(image));
  let m = tap(s.uv);
  let nw = luma(tap(s.uv + px * vec2f(-0.5, -0.5)));
  let ne = luma(tap(s.uv + px * vec2f(0.5, -0.5)));
  let sw = luma(tap(s.uv + px * vec2f(-0.5, 0.5)));
  let se = luma(tap(s.uv + px * vec2f(0.5, 0.5)));
  let mid = luma(m);
  let low = min(mid, min(min(nw, ne), min(sw, se)));
  let high = max(mid, max(max(nw, ne), max(sw, se)));

  var color = m;
  if (high - low > 0.035) {
    var along = vec2f(-((nw + ne) - (sw + se)), (nw + sw) - (ne + se));
    let shrink = 1.0 / (min(abs(along.x), abs(along.y)) + max((nw + ne + sw + se) * 0.03125, 0.0078));
    along = clamp(along * shrink, vec2f(-8.0), vec2f(8.0)) * px;
    let near = 0.5 * (tap(s.uv - along / 6.0) + tap(s.uv + along / 6.0));
    let wide = 0.5 * near + 0.25 * (tap(s.uv - along * 0.5) + tap(s.uv + along * 0.5));
    let l = luma(wide);
    color = select(wide, near, l < low || l > high);
  }
  // Half a step of dither hides banding in the soft gradients.
  return vec4f(encode(color) + (dither(s.pixel.xy) - 0.5) / 255.0, 1.0);
}
