//! Live aggregate capability fixture, owned by design/TECHNICAL.md sections 4 and 7.
#![expect(unsafe_code, reason = "wit-bindgen generates component ABI exports")]
wit_bindgen::generate!({ path: "../wit", world: "aggregate-probe", generate_all });

mod attitudes_agg;

use std::collections::BTreeSet;

use attitudes_agg::{
    Aggregate, Attitude, Definition, Engine, Input, Lens, Output, Recompute, WorkItem,
};
use exports::mods::aggregate_probe::probe::Guest;
use mods::attitudes::api;
use serde_json::json;

const SPACE: &str = "s240-aggregate-fixture";
const ITEM: &str = "local/aggregate-probe#subject.item";
const SCORE: &str = "local/aggregate-probe#rating.score";

fn rating(input: Input<'_>) -> Output {
    Output::Value(json!(input.attitudes.len()))
}

fn todo(input: Input<'_>) -> Output {
    Output::Worklist(if input.attitudes.is_empty() {
        vec![WorkItem {
            subject: "unrated".into(),
            need: "rating".into(),
            reason: "no current rating".into(),
            priority: 1.0,
        }]
    } else {
        vec![]
    })
}

fn compute(subject: &str) -> Option<(Output, Output, usize)> {
    let rows = api::current(SPACE, &[SCORE.into()], Some(&[subject.into()])).ok()?;
    let subject_type = api::get(subject).ok()??.kind;
    let current: Vec<Attitude> = rows
        .into_iter()
        .map(|row| Attitude {
            id: row.id,
            author: row.author,
            voice: row.voice,
            basis: row.basis,
            subject: row.subject,
            subject_type: subject_type.clone(),
            kind: row.kind,
            value: row.value,
        })
        .collect();
    let definition = Definition::new(vec![
        Aggregate {
            name: "rating".into(),
            version: 1,
            reads: BTreeSet::from([SCORE.into()]),
            subject_types: BTreeSet::from([ITEM.into()]),
            dependencies: vec![],
            compute: rating,
        },
        Aggregate {
            name: "todo".into(),
            version: 1,
            reads: BTreeSet::from([SCORE.into()]),
            subject_types: BTreeSet::from([ITEM.into()]),
            dependencies: vec!["rating".into()],
            compute: todo,
        },
    ])
    .ok()?;
    let results = Recompute.evaluate(&definition, &current, &Lens::default());
    Some((
        results["rating"].output.clone(),
        results["todo"].output.clone(),
        results["rating"].attitude_ids.len(),
    ))
}

struct Probe;
impl Guest for Probe {
    fn ping() -> bool {
        true
    }
    fn declare() -> bool {
        api::declare(&[ITEM.into(), SCORE.into()], &[ITEM.into(), SCORE.into()]).is_ok()
    }

    fn run() -> String {
        let Ok(subject) = api::subject(SPACE, ITEM, "Item", "", &[]) else {
            return "subject failed".into();
        };
        let Some(before) = compute(&subject) else {
            return "before failed".into();
        };
        let prov = api::SourceProvenance {
            source: "aggregate fixture".into(),
        };
        if api::state(
            SPACE,
            &subject,
            SCORE,
            &[42],
            "opinion",
            &prov,
            "agent:local/aggregate-probe",
        )
        .is_err()
        {
            return "state failed".into();
        }
        let Some(after) = compute(&subject) else {
            return "after failed".into();
        };
        let count = |output: Output| match output {
            Output::Value(value) => value.as_u64().unwrap_or_default(),
            _ => 0,
        };
        let work = |output: Output| match output {
            Output::Worklist(items) => items.len(),
            _ => 0,
        };
        json!({"before-rating": count(before.0), "before-worklist": work(before.1),
               "after-rating": count(after.0), "after-worklist": work(after.1),
               "sources": after.2})
        .to_string()
    }
}
export!(Probe);
