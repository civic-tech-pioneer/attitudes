//! Live aggregate capability fixture, owned by design/TECHNICAL.md sections 4 and 7.
#![expect(unsafe_code, reason = "wit-bindgen generates component ABI exports")]
wit_bindgen::generate!({ path: "../wit", world: "aggregate-probe", generate_all });

#[expect(
    dead_code,
    reason = "the verbatim source includes oracle APIs not used by this fixture"
)]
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
const WORK: &str = "local/aggregate-probe#rating.todo";

fn rating(input: Input<'_>) -> Output {
    Output::Value(json!(input.attitudes.len()))
}

fn todo(input: Input<'_>) -> Output {
    Output::Worklist(
        if input.inputs["rating"].output == Output::Value(json!(0)) {
            vec![WorkItem {
                subject: "unrated".into(),
                need: "rating".into(),
                reason: "no current rating".into(),
                priority: 1000,
            }]
        } else {
            vec![]
        },
    )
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

    fn role_declare() -> bool {
        api::declare(
            &[ITEM.into(), WORK.into(), SCORE.into()],
            &[ITEM.into(), WORK.into(), SCORE.into()],
        )
        .is_ok()
            && api::declare_role(
                "rater",
                "fixture-rater",
                WORK,
                ITEM,
                SCORE,
                "assessment",
                "stated",
            )
            .is_ok()
    }

    fn role_item(space: String) -> String {
        api::subject(&space, ITEM, "Fixture role item", "Rate this fixture.", &[])
            .unwrap_or_else(|e| format!("error:{e}"))
    }

    fn role_run(space: String, item: String) -> String {
        api::run_role(&space, "rater", &item, 60_000).unwrap_or_else(|e| format!("error:{e}"))
    }

    fn role_complete(space: String, item: String) -> String {
        api::complete_role(&space, "rater", &item).unwrap_or_else(|e| format!("error:{e}"))
    }

    fn role_current(space: String, item: String) -> String {
        match api::current(&space, &[SCORE.into()], Some(&[item])) {
            Ok(rows) => json!(rows.iter().map(|r| json!({"value":r.value,"source":r.prov.source,"voice":r.voice,"state":r.state,"basis":r.basis})).collect::<Vec<_>>()).to_string(),
            Err(e) => format!("error:{e}"),
        }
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
        let (
            Output::Value(before_score),
            Output::Worklist(before_work),
            Output::Value(after_score),
            Output::Worklist(after_work),
        ) = (before.0, before.1, after.0, after.1)
        else {
            return "unexpected aggregate output".into();
        };
        json!({"before-rating": before_score, "before-worklist": before_work.len(),
               "after-rating": after_score, "after-worklist": after_work.len(),
               "sources": after.2})
        .to_string()
    }
}
export!(Probe);
