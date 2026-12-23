// Studio: physically plausible lighting under softboxes, no outlines.

fn softboxes(d: vec3f) -> f32 {
  let up = dot(d, (G.view_from_world * vec4f(0.0, 1.0, 0.0, 0.0)).xyz);
  let strip = smoothstep(0.55, 0.62, up) * (1.0 - smoothstep(0.86, 0.93, up));
  return 0.10 + 0.25 * smoothstep(-0.4, 0.9, up) + 0.9 * strip;
}
fn style(l: Look) -> vec3f {
  let n = l.normal;
  let h = normalize(G.sun.xyz + l.view);
  let nl = max(dot(n, G.sun.xyz), 0.0) * l.sun;
  let nh = max(dot(n, h), 0.0);
  let up = 0.5 + 0.5 * dot(n, (G.view_from_world * vec4f(0.0, 1.0, 0.0, 0.0)).xyz);
  let fresnel = 0.04 + 0.96 * pow(1.0 - max(dot(n, l.view), 0.0), 5.0);
  let shine = mix(12.0, 420.0, l.gloss);
  let diffuse = l.albedo * (nl * vec3f(1.9, 1.8, 1.65) + mix(0.16, 0.55, up) * l.occlusion * vec3f(0.92, 0.97, 1.08));
  let glint = pow(nh, shine) * (shine + 8.0) * 0.035 * nl * mix(0.3, 1.0, l.gloss);
  let mirror = softboxes(reflect(-l.view, n)) * fresnel * mix(0.35, 1.6, l.gloss) * l.occlusion;
  var color = diffuse * 0.72 + glint + mirror;
  color += l.albedo * l.glow * 2.5;
  color *= 0.80;
  return color * (2.51 * color + 0.03) / (color * (2.43 * color + 0.59) + 0.14); // ACES fit (Narkowicz)
}
fn style_line() -> vec3f { return G.ink.rgb; }
fn style_haze() -> vec3f { return 0.6 * G.haze.rgb; }
fn style_backdrop(uv: vec2f) -> vec3f {
  return mix(G.backdrop.rgb, G.vignette.rgb, smoothstep(0.2, 1.0, uv.y));
}
