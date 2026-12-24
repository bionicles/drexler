//! Numbers as people write them, for generated pages.

/// Dollars, as people write them. Two digits are more than these estimates are worth.
pub fn dollars(sum: f64) -> String {
    if sum < 1e6 {
        let size = 10_f64.powf((sum.max(1.0).log10().floor() - 1.0).max(0.0));
        return format!("${}", grouped((sum / size).round() * size));
    }
    let value = sum / 1e6;
    let digits = usize::from(value < 9.95);
    let rounded = if value >= 100.0 { (value / 10.0).round() * 10.0 } else { value };
    format!("${rounded:.digits$} million")
}

/// From a lowest to a highest sum.
pub fn between([low, high]: [f64; 2]) -> String {
    format!("{} to {}", dollars(low), dollars(high))
}

/// A share.
pub fn percent(share: f64) -> String {
    match share {
        share if share > 0.99 => "over 99 %".into(),
        share if share < 0.01 => "under 1 %".into(),
        _ => format!("{:.0} %", 100.0 * share),
    }
}

/// A whole number with commas.
pub fn grouped(value: f64) -> String {
    let digits = format!("{value:.0}");
    let comma = |i: usize| if i > 0 && (digits.len() - i).is_multiple_of(3) { "," } else { "" };
    digits.char_indices().map(|(i, digit)| format!("{}{digit}", comma(i))).collect()
}

/// A number without needless zeros.
pub fn number(value: f64) -> String {
    match value.abs() {
        size if size >= 1e6 => format!("{} million", value / 1e6),
        size if size >= 1e3 => grouped(value),
        size if size >= 1e-3 => format!("{value}"),
        size => {
            let power = size.log10().floor();
            let digits = (value / 10_f64.powf(power) * 10.0).round() / 10.0;
            format!("{digits} × 10{}", superscript(power as i32))
        }
    }
}

/// Odds of one in so many, with one digit that counts.
pub fn one_in(chance: f64) -> String {
    let size = 10_f64.powf(chance.recip().log10().floor());
    number((chance.recip() / size).round() * size)
}

fn superscript(power: i32) -> String {
    let digit = |c: char| match c {
        '-' => '⁻',
        '1' => '¹',
        '2' => '²',
        '3' => '³',
        c => char::from_u32('⁰' as u32 + c.to_digit(10).expect("a digit")).expect("exists"),
    };
    power.to_string().chars().map(digit).collect()
}
