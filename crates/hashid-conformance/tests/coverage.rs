//! Conformance vector exemption hygiene checks backed purely by `fixtures/vectors.json`.

#![allow(
    clippy::expect_used,
    reason = "test code — a terse panic on a broken invariant beats Result plumbing"
)]

use std::collections::BTreeSet;

use hashid_conformance::{rule_references, suite, Suite};

#[test]
fn nothing_is_exempted_that_a_vector_already_pins() {
    let suite: &Suite = suite();
    let referenced: &BTreeSet<String> = rule_references();
    let redundant: Vec<&String> = suite
        .uncovered_rules
        .keys()
        .filter(|rule: &&String| referenced.contains(*rule))
        .collect();
    assert!(
        redundant.is_empty(),
        "these rules are listed as unpinnable but a vector pins them: {redundant:?}"
    );
}

#[test]
fn every_exemption_carries_a_reason() {
    let suite: &Suite = suite();
    for (rule, reason) in &suite.uncovered_rules {
        assert!(
            reason.len() > 20,
            "exemption for `{rule}` needs a reason, not `{reason}`"
        );
    }
}
