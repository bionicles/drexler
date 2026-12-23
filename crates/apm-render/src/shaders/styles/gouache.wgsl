// Gouache: flat paint, soft shadow, ink outlines. After David Goodsell and David Macaulay.

fn style(l: Look) -> vec3f {
  let facing = dot(l.normal, G.sun.xyz);
  let lit = mix(0.0, smoothstep(-0.25, 0.75, facing), mix(1.0, l.sun, G.sun.w));
  let sky = 0.5 + 0.5 * dot(l.normal, (G.view_from_world * vec4f(0.0, 1.0, 0.0, 0.0)).xyz);
  // Shadows lean cool, lights lean warm: paint, not photography.
  let shadow = mix(vec3f(0.50, 0.55, 0.66), vec3f(0.74, 0.77, 0.84), sky);
  let light = vec3f(1.04, 1.01, 0.95);
  let occlusion = mix(vec3f(0.30, 0.33, 0.42), vec3f(1.0), l.occlusion);
  var color = l.albedo * mix(shadow, light, lit) * occlusion;

  let half_way = normalize(G.sun.xyz + l.view);
  color += l.gloss * 0.35 * smoothstep(0.93, 0.985, dot(l.normal, half_way)) * lit;
  color = mix(color, l.albedo * 1.5 + 0.12, clamp(l.glow, 0.0, 1.0));
  return mix(color, style_line() * (0.4 + 0.6 * color), clamp(l.outline * 0.85 + l.crease * 0.30, 0.0, 0.92));
}
fn style_line() -> vec3f { return G.ink.rgb; }
fn style_haze() -> vec3f { return G.haze.rgb; }
fn style_backdrop(uv: vec2f) -> vec3f {
  let d = (uv - vec2f(0.5, 0.45)) * vec2f(1.0, 1.2);
  return mix(G.backdrop.rgb, G.vignette.rgb, smoothstep(0.15, 0.85, length(d)));
}
