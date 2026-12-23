// Blueprint: construction lines on tinted paper.

fn paper() -> vec3f { return mix(vec3f(0.86, 0.91, 0.96), vec3f(0.010, 0.035, 0.085), G.look.z); }
fn style_line() -> vec3f { return mix(vec3f(0.02, 0.10, 0.28), vec3f(0.55, 0.78, 1.0), G.look.z); }
fn style(l: Look) -> vec3f {
  let wash = mix(paper(), l.albedo, 0.16) * mix(0.72, 1.0, l.occlusion);
  let hatch = smoothstep(0.35, 0.5, abs(fract((l.pixel.x + l.pixel.y) / (7.0 * max(G.look.w, 1.0))) - 0.5));
  let shade = (1.0 - smoothstep(-0.1, 0.3, dot(l.normal, G.sun.xyz) * mix(0.4, 1.0, l.sun))) * hatch;
  let line = clamp(l.outline + 0.65 * l.crease + 0.18 * shade, 0.0, 1.0);
  return mix(wash, style_line(), line) + l.glow * vec3f(0.5, 0.25, 0.05);
}
fn style_haze() -> vec3f { return mix(paper(), style_line(), 0.25); }
fn style_backdrop(uv: vec2f) -> vec3f {
  let p = uv * G.viewport.xy / (28.0 * max(G.look.w, 1.0));
  let g = abs(fract(p - 0.5) - 0.5) * 28.0;
  let grid = 1.0 - smoothstep(0.4, 1.0, min(g.x, g.y));
  return mix(paper(), style_line(), 0.10 * grid);
}
