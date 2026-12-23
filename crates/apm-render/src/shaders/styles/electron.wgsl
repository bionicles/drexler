// Electron: secondary-electron contrast, as a scanning electron microscope would show it. Edges and
// tilted faces emit more electrons and look bright. Below the wavelength of light there is no colour.

fn style(l: Look) -> vec3f {
  let tilt = 1.0 - max(dot(l.normal, l.view), 0.0);
  let yield_ = 0.20 + 0.55 * tilt * tilt + 0.55 * l.outline + 0.30 * l.crease;
  let element = 0.75 + 0.5 * dot(l.albedo, vec3f(0.3, 0.5, 0.2));
  let detector = 0.85 + 0.30 * dot(l.normal, G.sun.xyz);
  let grain = (dither(l.pixel + fract(G.lens.w * 7.0) * 61.0) - 0.5) * 0.035;
  let signal = yield_ * element * detector * mix(0.25, 1.0, l.occlusion) + l.glow * 0.4 + grain;
  return vec3f(pow(max(signal, 0.0), 1.25));
}
fn style_line() -> vec3f { return vec3f(0.0); }
fn style_haze() -> vec3f { return vec3f(0.05); }
fn style_backdrop(uv: vec2f) -> vec3f { return vec3f(0.012); }
