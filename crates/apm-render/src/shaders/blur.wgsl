// Removes the lighting pass's dither without bleeding across edges.

@group(1) @binding(0) var light_map: texture_2d<f32>;
@group(1) @binding(1) var depth_map: texture_depth_2d;

@fragment
fn blur(s: Screen) -> @location(0) vec4f {
  let size = vec2i(textureDimensions(light_map));
  let ratio = vec2f(textureDimensions(depth_map)) / vec2f(size);
  let here = vec2i(s.pixel.xy);
  let depth = textureLoad(depth_map, vec2i(s.pixel.xy * ratio), 0);
  var sum = vec2f(0.0);
  var total = 0.0;
  for (var y = -2; y <= 2; y++) {
    for (var x = -2; x <= 2; x++) {
      let at = clamp(here + vec2i(x, y), vec2i(0), size - 1);
      let other = textureLoad(depth_map, vec2i((vec2f(at) + 0.5) * ratio), 0);
      let weight = exp(-abs(other - depth) / max(depth, 1e-6) * 60.0) + 1e-4;
      sum += textureLoad(light_map, at, 0).rg * weight;
      total += weight;
    }
  }
  return vec4f(sum / total, 0.0, 1.0);
}
