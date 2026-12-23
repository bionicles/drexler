// A triangle that covers the screen, for every image-space pass.

struct Screen {
  @builtin(position) pixel: vec4f,
  @location(0) uv: vec2f,
};

@vertex
fn screen(@builtin(vertex_index) i: u32) -> Screen {
  let uv = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
  return Screen(vec4f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0), uv);
}
