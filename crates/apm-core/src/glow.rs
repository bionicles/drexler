//! What colour a glowing gas has: hydrogen shines in a few narrow lines, and not like a hot body.

/// The visible lines of hydrogen, given off when an atom falls to its second level: the wavelength, nm; the level it falls from; the
/// energy of that, eV; and how often it does so, per second. From the tables of NIST.
const BALMER: [(f64, f64, f64, f64); 4] = [
    (656.28, 3.0, 12.0875, 4.41e7),
    (486.13, 4.0, 12.7485, 8.42e6),
    (434.05, 5.0, 13.0545, 2.53e6),
    (410.17, 6.0, 13.2207, 9.73e5),
];

/// How strongly the three kinds of cones, as in the standard of 1931, answer to a wavelength, nm: the fits of Wyman, Sloan and
/// Shirley (2013).
fn eye(wavelength: f64) -> [f64; 3] {
    let bump = |middle: f64, below: f64, above: f64| {
        let off = (wavelength - middle) * if wavelength < middle { below } else { above };
        (-0.5 * off * off).exp()
    };
    [
        1.056 * bump(599.8, 0.0264, 0.0323) + 0.362 * bump(442.0, 0.0624, 0.0374)
            - 0.065 * bump(501.1, 0.0490, 0.0382),
        0.821 * bump(568.8, 0.0213, 0.0247) + 0.286 * bump(530.9, 0.0613, 0.0322),
        1.217 * bump(437.0, 0.0845, 0.0278) + 0.681 * bump(459.0, 0.0385, 0.0725),
    ]
}

/// Red, green and blue of light that is made of these wavelengths, nm, with their strengths. The strongest is one. What no screen can
/// show is made paler until it can.
pub fn colour(lines: impl IntoIterator<Item = (f64, f64)>) -> [f64; 3] {
    let [x, y, z] = lines.into_iter().fold([0.0; 3], |sum, (wavelength, strength)| {
        let seen = eye(wavelength);
        [0, 1, 2].map(|i| sum[i] + strength * seen[i])
    });
    let screen = [
        3.2406 * x - 1.5372 * y - 0.4986 * z,
        -0.9689 * x + 1.8758 * y + 0.0415 * z,
        0.0557 * x - 0.2040 * y + 1.0570 * z,
    ];
    let paler = screen.iter().fold(0.0_f64, |low, &value| low.min(value));
    let most = screen.iter().fold(0.0_f64, |high, &value| high.max(value - paler));
    screen.map(|value| (value - paler) / most)
}

/// The light of hydrogen atoms whose electrons are as excited as at `kelvin`.
pub fn hydrogen(kelvin: f64) -> [f64; 3] {
    let lines = BALMER.map(|(wavelength, level, energy, rate)| {
        let excited = 2.0 * level * level * (-(energy - BALMER[0].2) / (8.617e-5 * kelvin)).exp();
        (wavelength, excited * rate / wavelength)
    });
    colour(lines)
}

/// The light of a body that hot.
pub fn hot_body(kelvin: f64) -> [f64; 3] {
    colour((380..=780).step_by(5).map(|wavelength| {
        let wavelength = f64::from(wavelength);
        (wavelength, wavelength.powi(-5) / ((1.4388e7 / (wavelength * kelvin)).exp() - 1.0))
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hydrogen_is_pink_and_walls_are_orange() {
        // However excited it is, more blue than green: pink.
        for kelvin in [4000.0, 6000.0, 8000.0, 12_000.0] {
            let [red, green, blue] = hydrogen(kelvin);
            assert!(red == 1.0 && blue > 0.15 && blue > 3.0 * green, "{red} {green} {blue}");
        }
        // Hot bodies are the other way round.
        for kelvin in [1100.0, 1500.0, 2000.0] {
            let [red, green, blue] = hot_body(kelvin);
            assert!(red == 1.0 && green > 2.0 * blue, "{red} {green} {blue}");
        }
        // The light of the sun is almost white.
        assert!(hot_body(5800.0).into_iter().all(|value| value > 0.8));
    }
}
