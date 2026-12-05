//! Live capability side of the C1 conformance contract, owned by design/TECHNICAL.md section 7.
#![expect(unsafe_code, reason = "wit-bindgen generates component ABI exports")]
wit_bindgen::generate!({ path: "../wit", world: "attitudes-consumer", generate_all });
use exports::mods::attitudes_consumer::probe::Guest;
use mods::attitudes::{api, sharing};
use watane::host::state;
impl exports::mods::attitudes::changes::Guest for Consumer {
    fn changed() {
        state::put("changed-count", (read_count() + 1).to_string().as_bytes());
    }
}
fn read_count() -> u64 {
    state::get("changed-count")
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}
struct Consumer;
const ITEM: &str = "local/attitudes-consumer#subject.item";
const COMPARE: &str = "local/attitudes-consumer#subject.comparison";
const SCORE: &str = "local/attitudes-consumer#rating.score";
const WORK: &str = "local/attitudes-consumer#rating.todo";
const SPACE: &str = "s236-conformance";
impl Guest for Consumer {
    fn c10_spaces() -> Vec<String> {
        sharing::spaces().unwrap_or_else(|code| vec![format!("error:{code}")])
    }
    fn c10_pending(space: String, kinds: Vec<String>) -> Vec<String> {
        match sharing::pending(&space, &kinds) {
            Ok(rows) => rows
                .into_iter()
                .map(|row| {
                    format!(
                        "{}:{}:{}",
                        row.subject,
                        row.kind,
                        row.value.first().copied().unwrap_or(0)
                    )
                })
                .collect(),
            Err(code) => vec![format!("error:{code}")],
        }
    }
    fn c10_current(space: String, kinds: Vec<String>) -> Vec<String> {
        match api::current(&space, &kinds, None) {
            Ok(rows) => rows
                .into_iter()
                .map(|row| {
                    format!(
                        "{}:{}:{}",
                        row.subject,
                        row.kind,
                        row.value.first().copied().unwrap_or(0)
                    )
                })
                .collect(),
            Err(code) => vec![format!("error:{code}")],
        }
    }
    fn c10_share(space: String, subject: String, kind: String, value: Vec<u8>) -> String {
        let changes = vec![sharing::ShareChange::State(sharing::ShareStatement {
            subject,
            kind,
            value,
            basis: "opinion".into(),
            source: "consumer C10 probe".into(),
        })];
        match sharing::share(&space, &changes) {
            Ok(batch) => format!("ok:{}:{}:{}", batch.seq, batch.bytes, batch.written),
            Err(code) => format!("error:{code}"),
        }
    }
    fn ping() -> bool {
        true
    }
    fn changed_count() -> u64 {
        read_count()
    }
    fn declare() -> bool {
        api::declare(
            &[ITEM.into(), COMPARE.into(), SCORE.into(), WORK.into()],
            &[ITEM.into(), COMPARE.into(), SCORE.into(), WORK.into()],
        )
        .is_ok()
    }
    fn denial_code(space: String) -> String {
        api::subject(&space, ITEM, "denied", "", &[])
            .err()
            .unwrap_or_default()
    }
    fn undeclared_kind(space: String) -> bool {
        api::subject(
            &space,
            "local/attitudes-consumer#subject.secret",
            "secret",
            "",
            &[],
        )
        .is_err()
    }
    fn voice_refusals(space: String, subject: String) -> Vec<String> {
        let prov = api::SourceProvenance {
            source: "voice refusal".into(),
        };
        vec![
            api::state(&space, &subject, SCORE, &[1], "opinion", &prov, "self")
                .err()
                .unwrap_or_default(),
            api::state(
                &space,
                &subject,
                SCORE,
                &[1],
                "opinion",
                &prov,
                "agent:local/other",
            )
            .err()
            .unwrap_or_default(),
            api::draft(&space, &subject, SCORE, &[1], "opinion", &prov, "self")
                .err()
                .unwrap_or_default(),
            api::retract(&space, &subject, SCORE, "self")
                .err()
                .unwrap_or_default(),
            api::state(
                &space,
                &subject,
                SCORE,
                &[1],
                "invalid",
                &prov,
                "agent:local/attitudes-consumer",
            )
            .err()
            .unwrap_or_default(),
        ]
    }
    fn refusal_codes(space: String, subject: String) -> Vec<String> {
        let prov = api::SourceProvenance {
            source: "refusal check".into(),
        };
        vec![
            api::subject(&space, ITEM, "X", "", &[])
                .err()
                .unwrap_or_default(),
            api::get(&subject).err().unwrap_or_default(),
            api::state(
                &space,
                &subject,
                SCORE,
                &[1],
                "opinion",
                &prov,
                "agent:local/attitudes-consumer",
            )
            .err()
            .unwrap_or_default(),
            api::draft(
                &space,
                &subject,
                SCORE,
                &[1],
                "opinion",
                &prov,
                "agent:local/attitudes-consumer",
            )
            .err()
            .unwrap_or_default(),
            api::retract(&space, &subject, SCORE, "agent:local/attitudes-consumer")
                .err()
                .unwrap_or_default(),
            api::current(&space, &[SCORE.into()], Some(&[subject.clone()]))
                .err()
                .unwrap_or_default(),
            api::drafts(&space).err().unwrap_or_default(),
            api::claim(&space, WORK, &subject, 1000)
                .err()
                .unwrap_or_default(),
            api::claims(&space).err().unwrap_or_default(),
            api::history(
                &space,
                &[SCORE.into()],
                Some(std::slice::from_ref(&subject)),
            )
            .err()
            .unwrap_or_default(),
        ]
    }
    fn denied(space: String) -> bool {
        api::subject(&space, ITEM, "denied", "", &[]).is_err()
            && api::current(&space, &[SCORE.into()], None).is_err()
            && api::drafts(&space).is_err()
            && api::claims(&space).is_err()
    }
    fn run() -> bool {
        let Ok(first) = api::subject(SPACE, ITEM, "A", "", &[]) else {
            return false;
        };
        let Ok(second) = api::subject(SPACE, ITEM, "B", "", &[]) else {
            return false;
        };
        let Ok(pair) = api::subject(
            SPACE,
            COMPARE,
            "A then B",
            "",
            &[first.clone(), second.clone()],
        ) else {
            return false;
        };
        let Ok(Some(found)) = api::get(&pair) else {
            return false;
        };
        let prov = api::SourceProvenance {
            source: "probe".into(),
        };
        let Ok(attitude) = api::state(
            SPACE,
            &pair,
            SCORE,
            &[42],
            "assessment",
            &prov,
            "agent:local/attitudes-consumer",
        ) else {
            return false;
        };
        let Ok(replacement) = api::state(
            SPACE,
            &pair,
            SCORE,
            &[44],
            "assessment",
            &prov,
            "agent:local/attitudes-consumer",
        ) else {
            return false;
        };
        let Ok(draft) = api::draft(
            SPACE,
            &pair,
            SCORE,
            &[43],
            "opinion",
            &prov,
            "agent:local/attitudes-consumer",
        ) else {
            return false;
        };
        let Ok(current) = api::current(SPACE, &[SCORE.into()], None) else {
            return false;
        };
        let by_pair = matches!(api::current(SPACE, &[SCORE.into()], Some(&[pair.clone()])), Ok(rows) if rows.len() == 1);
        let by_first = matches!(api::current(SPACE, &[SCORE.into()], Some(&[first.clone()])), Ok(rows) if rows.is_empty());
        let Ok(pending) = api::drafts(SPACE) else {
            return false;
        };
        let Ok(()) = api::claim(SPACE, WORK, &pair, 60_000) else {
            return false;
        };
        let Ok(claims) = api::claims(SPACE) else {
            return false;
        };
        let Ok(()) = api::retract(SPACE, &pair, SCORE, "agent:local/attitudes-consumer") else {
            return false;
        };
        let Ok(after) = api::current(SPACE, &[SCORE.into()], None) else {
            return false;
        };
        found.refs == [first, second]
            && found.origin.capability == "local/attitudes-consumer"
            && !attitude.is_empty()
            && !replacement.is_empty()
            && !draft.is_empty()
            && current.len() == 1
            && current[0].value == [44]
            && current[0].prov.capability == "local/attitudes-consumer"
            && current[0].prov.source == "probe"
            && by_pair
            && by_first
            && current[0].prov.space == SPACE
            && current[0].basis == "assessment"
            && pending[0].basis == "opinion"
            && pending.len() == 1
            && claims.len() == 1
            && after.is_empty()
    }
    fn leak_blocked(space: String) -> bool {
        matches!(api::current(&space, &[SCORE.into()], None), Ok(rows) if rows.is_empty())
            && matches!(api::drafts(&space), Ok(rows) if rows.is_empty())
            && matches!(api::history(&space, &[SCORE.into()], None), Ok(rows) if rows.is_empty())
    }
    fn history_check(space: String) -> Vec<String> {
        match api::history(&space, &[SCORE.into()], None) {
            Ok(rows) => rows.into_iter().map(|row| row.status).collect(),
            Err(code) => vec![format!("error:{code}")],
        }
    }
    fn history_foreign(space: String) -> String {
        api::history(&space, &["local/other#rating.score".into()], None)
            .err()
            .unwrap_or_default()
    }
    fn role_declare() -> bool {
        api::declare_role("judge", "jev", WORK, ITEM, SCORE, "assessment", "stated").is_ok()
    }
    fn relay(space: String, item: String, request: String) -> String {
        api::relay_role(&space, "judge", &item, &[7], &request)
            .unwrap_or_else(|code| format!("error:{code}"))
    }
    fn replay(space: String, name: String, item: String) -> String {
        api::replay(&space, &name, &item, &[8]).unwrap_or_else(|code| format!("error:{code}"))
    }
    fn make_item(space: String) -> String {
        api::subject(&space, ITEM, "demo item", "", &[])
            .unwrap_or_else(|code| format!("error:{code}"))
    }
    fn subject_leak(space: String) -> bool {
        let Ok(item) = api::subject(&space, ITEM, "hidden subject", "", &[]) else {
            return false;
        };
        let prov = api::SourceProvenance {
            source: "leak check".into(),
        };
        // This fixture is approved for both kinds, so inspect after the runner narrows subject read approval.
        let Ok(_) = api::state(
            &space,
            &item,
            SCORE,
            &[9],
            "opinion",
            &prov,
            "agent:local/attitudes-consumer",
        ) else {
            return false;
        };
        let Ok(_) = api::draft(
            &space,
            &item,
            SCORE,
            &[8],
            "opinion",
            &prov,
            "agent:local/attitudes-consumer",
        ) else {
            return false;
        };
        true
    }
}
export!(Consumer);
