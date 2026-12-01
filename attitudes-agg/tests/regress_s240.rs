//! External engine and oracle regressions, owned by design/TECHNICAL.md section 4.
use std::collections::{BTreeMap, BTreeSet};

use attitudes_agg::{
    Aggregate, Attitude, Definition, Engine, Input, Lens, Output, Recompute, ResultValue, oracle,
    seeded_log,
};
use serde_json::json;

fn count(input: Input<'_>) -> Output {
    Output::Value(json!(input.attitudes.len()))
}

struct Blind;
impl Engine for Blind {
    fn evaluate(
        &self,
        definition: &Definition,
        _: &[Attitude],
        lens: &Lens,
    ) -> BTreeMap<String, ResultValue> {
        Recompute.evaluate(definition, &[], lens)
    }
}

#[test]
fn regress_s240_own_engine_reads_definition() {
    let definition = Definition::new(vec![Aggregate {
        name: "count".into(),
        version: 1,
        reads: BTreeSet::from(["local/tally#rating.score".into()]),
        subject_types: BTreeSet::from(["local/tally#subject.item".into()]),
        dependencies: vec![],
        compute: count,
    }])
    .expect("valid definition");
    assert_eq!(definition.order(), &["count"]);
    assert_eq!(
        definition.aggregate("count").expect("count exists").version,
        1
    );
}

#[test]
fn regress_s240_oracle_reaches_consumer_subject_type() {
    let kind = "local/tally#rating.score";
    let definition = Definition::new(vec![Aggregate {
        name: "count".into(),
        version: 1,
        reads: BTreeSet::from([kind.to_owned()]),
        subject_types: BTreeSet::from(["local/tally#subject.item".to_owned()]),
        dependencies: vec![],
        compute: count,
    }])
    .expect("valid definition");
    assert!(
        oracle(
            &Blind,
            &definition,
            &seeded_log(7, 50, kind, "local/tally#subject.item"),
            &Lens::default()
        )
        .is_err()
    );
}
