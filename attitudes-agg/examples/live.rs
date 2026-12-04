//! Real C1 current-row integration check, owned by design/TECHNICAL.md sections 4 and 7.
use std::collections::BTreeSet;
use std::fs;

use attitudes_agg::{
    Aggregate, Attitude, Definition, Engine, Input, Lens, Output, Recompute, WorkItem,
};
use serde_json::{Value, json};

fn rating(input: Input<'_>) -> Output {
    Output::Value(json!(input.attitudes.len()))
}

fn worklist(input: Input<'_>) -> Output {
    let rated = input.inputs["rating"].output == Output::Value(json!(1));
    Output::Worklist(if rated {
        vec![]
    } else {
        vec![WorkItem {
            subject: "item:live".into(),
            need: "rating".into(),
            reason: "unrated".into(),
            priority: 1000,
        }]
    })
}

fn rows(snapshot: &Value) -> Result<Vec<Attitude>, String> {
    let subject_type = snapshot["subject_type"]
        .as_str()
        .ok_or("missing subject type")?;
    snapshot["current"]
        .as_array()
        .ok_or("missing current")?
        .iter()
        .map(|row| {
            let field = |key| {
                row[key]
                    .as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| format!("missing {key}"))
            };
            let value = row["value"]
                .as_array()
                .ok_or("missing value")?
                .iter()
                .map(|byte| {
                    byte.as_u64()
                        .and_then(|n| u8::try_from(n).ok())
                        .ok_or("invalid byte".to_owned())
                })
                .collect::<Result<Vec<_>, _>>()?;
            Ok(Attitude {
                id: field("id")?,
                author: field("author")?,
                voice: field("voice")?,
                basis: field("basis")?,
                subject: field("subject")?,
                subject_type: subject_type.into(),
                kind: field("kind")?,
                value,
            })
        })
        .collect()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("missing snapshot path")?;
    let snapshots: Value = serde_json::from_slice(&fs::read(path)?)?;
    let kind = snapshots["kind"].as_str().ok_or("missing kind")?;
    let subject_type = snapshots["before"]["subject_type"]
        .as_str()
        .ok_or("missing subject type")?;
    let definition = Definition::new(vec![
        Aggregate {
            name: "rating".into(),
            version: 1,
            reads: BTreeSet::from([kind.into()]),
            subject_types: BTreeSet::from([subject_type.into()]),
            dependencies: vec![],
            compute: rating,
        },
        Aggregate {
            name: "worklist".into(),
            version: 1,
            reads: BTreeSet::from([kind.into()]),
            subject_types: BTreeSet::from([subject_type.into()]),
            dependencies: vec!["rating".into()],
            compute: worklist,
        },
    ])?;
    let lens = Lens::default();
    let before = Recompute.evaluate(&definition, &rows(&snapshots["before"])?, &lens);
    let after = Recompute.evaluate(&definition, &rows(&snapshots["after"])?, &lens);
    assert_eq!(before["rating"].output, Output::Value(json!(0)));
    assert_eq!(after["rating"].output, Output::Value(json!(1)));
    // F-WRK-1 (the item's fields): a worklist item names the subject, what is needed, why and a priority.
    assert_eq!(
        before["worklist"].output,
        Output::Worklist(vec![WorkItem {
            subject: "item:live".into(),
            need: "rating".into(),
            reason: "unrated".into(),
            priority: 1000,
        }])
    );
    assert_eq!(after["worklist"].output, Output::Worklist(vec![]));
    assert_eq!(after["rating"].attitude_ids.len(), 1);
    // F-AGG-4 (first sentence): a row of another capability's kind, or on another subject type, is not counted.
    let mut mixed = rows(&snapshots["after"])?;
    let mut foreign_kind = mixed[0].clone();
    foreign_kind.id = "a:foreign-kind".into();
    foreign_kind.kind = "local/other#rating.score".into();
    let mut foreign_type = mixed[0].clone();
    foreign_type.id = "a:foreign-type".into();
    foreign_type.subject_type = "local/other#subject.item".into();
    mixed.extend([foreign_kind, foreign_type]);
    let read = Recompute.evaluate(&definition, &mixed, &lens);
    assert_eq!(read["rating"].output, Output::Value(json!(1)));
    assert_eq!(read["rating"].attitude_ids, after["rating"].attitude_ids);
    println!("live aggregate and worklist changed from real C1 current rows");
    Ok(())
}
