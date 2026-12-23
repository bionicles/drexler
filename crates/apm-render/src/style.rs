//! Style plugins. Adding one means adding a WGSL file and a line to [`STYLES`].

/// A way of drawing: see `shaders/shade.wgsl` for the two functions a style must define.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    /// Stable identifier.
    pub id: &'static str,
    /// Name shown to people.
    pub name: &'static str,
    /// WGSL defining `style`, `style_line` and `style_backdrop`.
    pub wgsl: &'static str,
}

/// Every built-in style, default first.
pub const STYLES: &[Style] = &[
    Style { id: "gouache", name: "Gouache", wgsl: include_str!("shaders/styles/gouache.wgsl") },
    Style { id: "studio", name: "Studio", wgsl: include_str!("shaders/styles/studio.wgsl") },
    Style { id: "electron", name: "Electron", wgsl: include_str!("shaders/styles/electron.wgsl") },
    Style { id: "blueprint", name: "Blueprint", wgsl: include_str!("shaders/styles/blueprint.wgsl") },
];

/// Shared WGSL plus a pass's own source.
pub(crate) fn source(parts: &[&str]) -> String {
    std::iter::once(COMMON).chain(parts.iter().copied()).collect::<Vec<_>>().join("\n")
}

pub(crate) const COMMON: &str = include_str!("shaders/common.wgsl");
pub(crate) const SCREEN: &str = include_str!("shaders/screen.wgsl");
pub(crate) const GRAIN: &str = include_str!("shaders/grain.wgsl");
pub(crate) const MESH: &str = include_str!("shaders/mesh.wgsl");
pub(crate) const ATOMS: &str = include_str!("shaders/atoms.wgsl");
pub(crate) const LIGHT: &str = include_str!("shaders/light.wgsl");
pub(crate) const BLUR: &str = include_str!("shaders/blur.wgsl");
pub(crate) const SHADE: &str = include_str!("shaders/shade.wgsl");
pub(crate) const FINISH: &str = include_str!("shaders/finish.wgsl");

#[cfg(test)]
mod tests {
    use super::*;

    /// The first line that mixes a shift with another bit operator without parentheses. Browsers reject
    /// that, as the standard says; naga lets it pass.
    fn ambiguous_shift(source: &str) -> Option<&str> {
        source.lines().find(|line| {
            let code = line.split("//").next().unwrap_or_default().replace("&&", ",").replace("||", ",");
            // For each open bracket: whether a shift and whether a bit operator stands directly inside.
            let mut open = vec![[false; 2]];
            code.bytes().zip(code.bytes().skip(1).chain(*b" ")).any(|(byte, next)| {
                let depth = open.len() - 1;
                match byte {
                    b'(' | b'[' => open.push([false; 2]),
                    b')' | b']' if depth > 0 => drop(open.pop()),
                    b',' | b';' | b'=' => open[depth] = [false; 2],
                    b'<' | b'>' if next == byte => open[depth][0] = true,
                    b'&' | b'|' | b'^' => open[depth][1] = true,
                    _ => {}
                }
                open.last() == Some(&[true; 2])
            })
        })
    }

    #[test]
    fn ambiguous_shifts_are_noticed() {
        assert!(ambiguous_shift("let a = b >> 8u & 0xffu;").is_some());
        assert!(ambiguous_shift("let a = f(b | c[d] << 8u);").is_some());
        assert!(ambiguous_shift("let a = (b >> 8u) & 0xffu;").is_none());
    }

    fn check(name: &str, parts: &[&str]) {
        let source = source(parts);
        assert_eq!(ambiguous_shift(&source), None, "{name}");
        let module = naga::front::wgsl::parse_str(&source)
            .unwrap_or_else(|error| panic!("{name}: {}", error.emit_to_string(&source)));
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::default())
            .validate(&module)
            .unwrap_or_else(|error| panic!("{name}: {}", error.emit_to_string(&source)));
    }

    #[test]
    fn every_pass_and_style_is_valid_wgsl() {
        for (name, parts) in [
            ("mesh", &[GRAIN, MESH][..]),
            ("atoms", &[ATOMS]),
            ("light", &[SCREEN, LIGHT]),
            ("blur", &[SCREEN, BLUR]),
            ("finish", &[SCREEN, FINISH]),
        ] {
            check(name, parts);
        }
        for style in STYLES {
            check(style.id, &[SCREEN, SHADE, style.wgsl]);
        }
    }
}
