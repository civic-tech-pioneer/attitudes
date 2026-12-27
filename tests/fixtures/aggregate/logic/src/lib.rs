//! Live aggregate capability fixture, owned by design/TECHNICAL.md sections 4 and 7.
#![expect(unsafe_code, reason = "wit-bindgen generates component ABI exports")]
wit_bindgen::generate!({ path: "../wit", world: "aggregate-probe", generate_all });

#[expect(
    dead_code,
    reason = "the verbatim source includes oracle APIs not used by this fixture"
)]
mod attitudes_agg;

use std::collections::BTreeSet;
use std::task::{Context, Waker};

use attitudes_agg::{
    Aggregate, Attitude, Definition, Engine, Input, Lens, Output, Recompute, WorkItem,
};
use exports::mods::aggregate_probe::probe::Guest;
use mods::attitudes::api as host_api;
use serde_json::json;

mod api {
    use super::host_api;
    pub use host_api::SourceProvenance;
    pub async fn current(
        space: &str,
        kinds: &[String],
        subjects: Option<&[String]>,
    ) -> Result<Vec<host_api::Attitude>, String> {
        host_api::current(
            space.into(),
            kinds.to_vec(),
            subjects.map(<[String]>::to_vec),
        )
        .await
    }
    pub async fn get(id: &str) -> Result<Option<host_api::SubjectRecord>, String> {
        host_api::get(id.into()).await
    }
    pub async fn declare(reads: &[String], writes: &[String]) -> Result<(), String> {
        host_api::declare(reads.to_vec(), writes.to_vec()).await
    }
    pub async fn declare_role(
        name: &str,
        profile: &str,
        worklist: &str,
        item_kind: &str,
        output_kind: &str,
        basis: &str,
        mode: &str,
    ) -> Result<(), String> {
        host_api::declare_role(
            name.into(),
            profile.into(),
            worklist.into(),
            item_kind.into(),
            output_kind.into(),
            basis.into(),
            mode.into(),
        )
        .await
    }
    pub async fn subject(
        space: &str,
        kind: &str,
        title: &str,
        body: &str,
        refs: &[String],
    ) -> Result<String, String> {
        host_api::subject(
            space.into(),
            kind.into(),
            title.into(),
            body.into(),
            refs.to_vec(),
        )
        .await
    }
    pub async fn state(
        space: &str,
        subject: &str,
        kind: &str,
        value: &[u8],
        basis: &str,
        prov: &SourceProvenance,
        voice: &str,
    ) -> Result<String, String> {
        host_api::state(
            space.into(),
            subject.into(),
            kind.into(),
            value.to_vec(),
            basis.into(),
            prov.clone(),
            voice.into(),
        )
        .await
    }
    pub async fn role_turn(
        space: &str,
        name: &str,
        item: &str,
        ttl: u64,
    ) -> Result<String, host_api::RoleFailure> {
        host_api::role_turn(space.into(), name.into(), item.into(), ttl).await
    }
    pub async fn role_turn_detailed(
        space: &str,
        name: &str,
        item: &str,
        ttl: u64,
    ) -> Result<String, host_api::RoleFailureDetailed> {
        host_api::role_turn_detailed(space.into(), name.into(), item.into(), ttl).await
    }
}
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

async fn compute(subject: &str) -> Option<(Output, Output, usize)> {
    let rows = api::current(SPACE, &[SCORE.into()], Some(&[subject.into()]))
        .await
        .ok()?;
    let subject_type = api::get(subject).await.ok()??.kind;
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
    async fn ping() -> bool {
        true
    }
    async fn declare() -> bool {
        api::declare(&[ITEM.into(), SCORE.into()], &[ITEM.into(), SCORE.into()])
            .await
            .is_ok()
    }

    async fn role_declare() -> bool {
        api::declare(
            &[ITEM.into(), WORK.into(), SCORE.into()],
            &[ITEM.into(), WORK.into(), SCORE.into()],
        )
        .await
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
            .await
            .is_ok()
    }

    async fn role_declare_second() -> bool {
        api::declare_role(
            "rater-second",
            "fixture-rater-second",
            WORK,
            ITEM,
            SCORE,
            "assessment",
            "stated",
        )
        .await
        .is_ok()
    }

    async fn role_item(space: String) -> String {
        api::subject(&space, ITEM, "Fixture role item", "Rate this fixture.", &[])
            .await
            .unwrap_or_else(|e| format!("error:{e}"))
    }

    async fn role_turn(space: String, item: String) -> String {
        api::role_turn(&space, "rater", &item, 60_000)
            .await
            .unwrap_or_else(|e| {
                format!(
                    "error:{}",
                    match e {
                        host_api::RoleFailure::Refused => "refused",
                        host_api::RoleFailure::Unavailable => "unavailable",
                        host_api::RoleFailure::Failed => "failed",
                    }
                )
            })
    }

    async fn role_turn_detailed(space: String, item: String) -> String {
        api::role_turn_detailed(&space, "rater", &item, 60_000)
            .await
            .unwrap_or_else(|error| {
                format!(
                    "error:{}",
                    match error {
                        host_api::RoleFailureDetailed::Refused => "refused",
                        host_api::RoleFailureDetailed::Unavailable => "unavailable",
                        host_api::RoleFailureDetailed::ClaimHeld => "claim-held",
                        host_api::RoleFailureDetailed::SessionLimit => "session-limit",
                        host_api::RoleFailureDetailed::Failed => "failed",
                    }
                )
            })
    }

    async fn role_turn_second(space: String, item: String) -> String {
        api::role_turn(&space, "rater-second", &item, 60_000)
            .await
            .unwrap_or_else(|error| format!("error:{error:?}"))
    }

    async fn role_cap_held(space: String) -> String {
        // S540 AC2 / F-WRK-4: one tool call holds 64 imported turns while
        // checking detailed and legacy cap responses beyond MCP's 32-call limit.
        let mut items = Vec::new();
        for _ in 0..66 {
            let Ok(item) =
                api::subject(&space, ITEM, "Fixture role item", "Rate this fixture.", &[]).await
            else {
                return "item-failed".into();
            };
            items.push(item);
        }
        let mut turns: Vec<_> = items[..65]
            .iter()
            .map(|item| Box::pin(api::role_turn_detailed(&space, "rater", item, 60_000)))
            .collect();
        let refused = std::future::poll_fn(|cx| {
            for (index, turn) in turns.iter_mut().enumerate().take(64) {
                if let std::task::Poll::Ready(done) = turn.as_mut().poll(cx) {
                    return std::task::Poll::Ready(match done {
                        Err(host_api::RoleFailureDetailed::SessionLimit) => Ok(index),
                        other => Err(format!("early-completion:{other:?}")),
                    });
                }
            }
            match turns[64].as_mut().poll(cx) {
                std::task::Poll::Ready(Err(host_api::RoleFailureDetailed::SessionLimit)) => {
                    std::task::Poll::Ready(Ok(64))
                }
                std::task::Poll::Ready(other) => {
                    std::task::Poll::Ready(Err(format!("wrong-result:{other:?}")))
                }
                std::task::Poll::Pending => std::task::Poll::Pending,
            }
        })
        .await;
        let refused = match refused {
            Ok(index) => index,
            Err(problem) => return problem,
        };
        if !matches!(
            api::role_turn(&space, "rater", &items[65], 60_000).await,
            Err(host_api::RoleFailure::Unavailable)
        ) {
            return "wrong-legacy".into();
        }
        match host_api::claims(space.clone()).await {
            Ok(claims)
                if claims
                    .iter()
                    .all(|claim| claim.item != items[refused] && claim.item != items[65]) =>
            {
                "session-limit".into()
            }
            _ => "refused-claim-left".into(),
        }
    }

    async fn turn_dropped(space: String, item: String) -> String {
        // S500 AC1 / F-AGT-1: the consumer drops a pending imported call.
        let mut turn = Box::pin(api::role_turn(&space, "rater", &item, 60_000));
        let mut context = Context::from_waker(Waker::noop());
        if turn.as_mut().poll(&mut context).is_ready() {
            return "ready".into();
        }
        let mut claimed = false;
        for _ in 0..100 {
            if host_api::claims(space.clone()).await.is_ok_and(|claims| {
                claims
                    .iter()
                    .any(|claim| claim.item == item && claim.holder == "local/aggregate-probe")
            }) {
                claimed = true;
                break;
            }
        }
        if !claimed {
            return "no-claim".into();
        }
        drop(turn);
        "dropped".into()
    }

    async fn role_current(space: String, item: String) -> String {
        match api::current(&space, &[SCORE.into()], Some(&[item])).await {
            Ok(rows) => json!(rows.iter().map(|r| json!({"value":r.value,"source":r.prov.source,"voice":r.voice,"state":r.state,"basis":r.basis})).collect::<Vec<_>>()).to_string(),
            Err(e) => format!("error:{e}"),
        }
    }

    async fn run() -> String {
        let Ok(subject) = api::subject(SPACE, ITEM, "Item", "", &[]).await else {
            return "subject failed".into();
        };
        let Some(before) = compute(&subject).await else {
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
        .await
        .is_err()
        {
            return "state failed".into();
        }
        let Some(after) = compute(&subject).await else {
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
