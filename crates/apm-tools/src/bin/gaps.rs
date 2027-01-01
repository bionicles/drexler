//! Writes `docs/GAPS.md` from the ledger in `apm-core`, the same one the app shows.

use apm_core::gaps::{Evidence, GAPS};

/// The generated page.
const PAGE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/GAPS.md");

const INTRODUCTION: &str = "\
# What's real?

<!-- Generated from crates/apm-core/src/gaps.rs by `just gaps`. Edit that file, not this one. -->

Everything the simulation shows, how well supported it is, and what would settle it. The app has the same
list under “What's real?”. C-numbers refer to the [claims table](source/radical-abundance-ch10-paraphrase.md#claims-table).

";

/// What each level of evidence means.
const fn meaning(evidence: Evidence) -> &'static str {
    match evidence {
        Evidence::Demonstrated => "done in a laboratory or in industry",
        Evidence::Calculated => "follows from established physics, and a test in this repository reproduces it",
        Evidence::Simulated => "simulated here with a published model that has known limits",
        Evidence::Assumed => "a design choice of ours: plausible, but nobody has built it",
        Evidence::Open => "unknown: it needs research before anyone could build it",
    }
}

fn page() -> String {
    use Evidence::{Assumed, Calculated, Demonstrated, Open, Simulated};
    let used = |evidence: &Evidence| GAPS.iter().filter(|gap| gap.evidence == *evidence).count();
    let levels: String = [Demonstrated, Calculated, Simulated, Assumed, Open]
        .iter()
        .filter(|evidence| used(evidence) > 0)
        .map(|evidence| format!("- **{evidence:?}** ({}): {}.\n", used(evidence), meaning(*evidence)))
        .collect();
    let mut page = format!("{INTRODUCTION}{levels}");
    let mut chapter = "";
    for gap in GAPS {
        if gap.chapter != chapter {
            chapter = gap.chapter;
            page += &format!("\n## {chapter}\n");
        }
        page += &format!(
            "\n### {}\n\n**{:?}.** {}\n\n- **Missing:** {}\n- **Closes with:** {}\n",
            gap.title,
            gap.evidence,
            (gap.shown)(),
            gap.missing,
            gap.closes_with
        );
    }
    page
}

fn main() -> std::io::Result<()> {
    std::fs::write(PAGE, page())
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_app_and_page_give_the_same_figures() {
        let app = serde_json::to_value(super::GAPS).unwrap();
        let page = super::page();
        for entry in app.as_array().unwrap() {
            assert!(page.contains(entry["shown"].as_str().unwrap()), "{}", entry["title"]);
        }
    }

    #[test]
    fn the_page_is_up_to_date() {
        assert_eq!(std::fs::read_to_string(super::PAGE).unwrap(), super::page(), "run `just gaps`");
    }
}
