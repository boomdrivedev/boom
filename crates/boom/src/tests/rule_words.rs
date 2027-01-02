//! `boom propose` takes a rule of any length, with any details.

use super::support;

use support::Place;

#[test]
fn a_rule_of_three_sentences_with_details_is_taken() {
    let place = Place::new();
    place.made();
    let statement = "Each loaf is fresh. The oven starts at dawn. A baker looks at it.";
    let details = "The baker takes the old loaves away.\n\nBreaks the rule:\n- an old loaf\n";
    let file = place.file("fresh.md", details);
    let args = ["propose", "invariant", "fresh", statement, "--body", &file];
    let answer = place.json(&[&args[..], &["--provenance", "run-1"]].concat());
    let version = answer["version"].as_str().unwrap();
    let shown = place.show(&format!("fresh@{version}"));
    assert_eq!(shown["statement"], statement, "{shown}");
    assert_eq!(shown["body"], details, "{shown}");
}
