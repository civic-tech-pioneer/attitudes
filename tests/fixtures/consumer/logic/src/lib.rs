//! Live capability side of the C1 conformance contract, owned by design/TECHNICAL.md section 7.
#![expect(unsafe_code, reason = "wit-bindgen generates component ABI exports")]
wit_bindgen::generate!({ path: "../wit", world: "attitudes-consumer", generate_all });
use exports::mods::attitudes_consumer::probe::{Guest, SetEntry, SetResult};
use mods::attitudes::{api as host_api, sharing as host_sharing};
use watane::host::{refusal, state};
// Borrowed-argument adapters preserve the probe's original contract assertions.
mod api {
    use super::host_api;
    pub use host_api::{Attitude, ClaimRecord, HistoryEntry, SourceProvenance, SubjectRecord};
    pub async fn declare(reads: &[String], writes: &[String]) -> Result<(), String> {
        host_api::declare(reads.to_vec(), writes.to_vec()).await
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
    pub async fn get(id: &str) -> Result<Option<SubjectRecord>, String> {
        host_api::get(id.into()).await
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
    pub async fn draft(
        space: &str,
        subject: &str,
        kind: &str,
        value: &[u8],
        basis: &str,
        prov: &SourceProvenance,
        voice: &str,
    ) -> Result<String, String> {
        host_api::draft(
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
    pub async fn retract(
        space: &str,
        subject: &str,
        kind: &str,
        voice: &str,
    ) -> Result<(), String> {
        host_api::retract(space.into(), subject.into(), kind.into(), voice.into()).await
    }
    pub async fn current(
        space: &str,
        kinds: &[String],
        subjects: Option<&[String]>,
    ) -> Result<Vec<Attitude>, String> {
        host_api::current(
            space.into(),
            kinds.to_vec(),
            subjects.map(<[String]>::to_vec),
        )
        .await
    }
    pub async fn history(
        space: &str,
        kinds: &[String],
        subjects: Option<&[String]>,
    ) -> Result<Vec<HistoryEntry>, String> {
        host_api::history(
            space.into(),
            kinds.to_vec(),
            subjects.map(<[String]>::to_vec),
        )
        .await
    }
    pub async fn drafts(space: &str) -> Result<Vec<Attitude>, String> {
        host_api::drafts(space.into()).await
    }
    pub async fn claim(space: &str, worklist: &str, item: &str, ttl: u64) -> Result<(), String> {
        host_api::claim(space.into(), worklist.into(), item.into(), ttl).await
    }
    pub async fn claims(space: &str) -> Result<Vec<ClaimRecord>, String> {
        host_api::claims(space.into()).await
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
    pub async fn relay_role(
        space: &str,
        name: &str,
        item: &str,
        value: &[u8],
        request: &str,
    ) -> Result<String, String> {
        host_api::relay_role(
            space.into(),
            name.into(),
            item.into(),
            value.to_vec(),
            request.into(),
        )
        .await
    }
    pub async fn relay_role_labelled(
        space: &str,
        name: &str,
        item: &str,
        value: &[u8],
        request: &str,
        label: &str,
    ) -> Result<String, String> {
        host_api::relay_role_labelled(
            space.into(),
            name.into(),
            item.into(),
            value.to_vec(),
            request.into(),
            label.into(),
        )
        .await
    }
    pub async fn replay(
        space: &str,
        name: &str,
        item: &str,
        value: &[u8],
    ) -> Result<String, String> {
        host_api::replay(space.into(), name.into(), item.into(), value.to_vec()).await
    }
}
mod sharing {
    use super::{api, host_sharing};
    pub use host_sharing::{ShareChange, ShareStatement};
    pub async fn spaces() -> Result<Vec<String>, String> {
        host_sharing::spaces().await
    }
    pub async fn pending(space: &str, kinds: &[String]) -> Result<Vec<api::Attitude>, String> {
        host_sharing::pending(space.into(), kinds.to_vec()).await
    }
    pub async fn share(
        space: &str,
        changes: &[ShareChange],
    ) -> Result<host_sharing::SharedBatch, String> {
        host_sharing::share(space.into(), changes.to_vec()).await
    }
}
impl exports::mods::attitudes::changes::Guest for Consumer {
    async fn changed() -> Result<(), refusal::Code> {
        state::put("changed-count", (read_count() + 1).to_string().as_bytes())
            .map_err(|_| refusal::Code::Internal)
    }
}
fn read_count() -> u64 {
    state::get("changed-count")
        .ok()
        .flatten()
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
    async fn s646_replace(
        space: String,
        within: String,
        kinds: Vec<String>,
        entries: Vec<SetEntry>,
        named_mod: Option<String>,
    ) -> SetResult {
        let entries = entries
            .into_iter()
            .map(|entry| host_api::ReplacementEntry {
                subject: entry.subject,
                kind: entry.kind,
                value: entry.value,
                basis: entry.basis,
                prov: api::SourceProvenance {
                    source: entry.source,
                },
            })
            .collect();
        match host_api::replace_agent_set(space, within, kinds, entries, named_mod).await {
            Ok(result) => SetResult {
                ids: result.ids,
                stated: result.stated,
                retracted: result.retracted,
                unchanged: result.unchanged,
                error: None,
            },
            Err(error) => SetResult {
                ids: Vec::new(),
                stated: 0,
                retracted: 0,
                unchanged: 0,
                error: Some(error),
            },
        }
    }
    async fn s626_source_refusal(space: String, subject: String) -> Vec<String> {
        let mut results = Vec::new();
        for voice in ["self", "agent"] {
            let result = host_api::state_as(
                space.clone(),
                subject.clone(),
                SCORE.into(),
                vec![1],
                "opinion".into(),
                api::SourceProvenance {
                    source: "agent-assisted:a:7".into(),
                },
                voice.into(),
                None,
            )
            .await;
            results.push(result.unwrap_or_else(|error| format!("error:{error}")));
        }
        results
    }

    async fn s626_state_as(
        space: String,
        subject: String,
        voice: String,
        named_mod: Option<String>,
        value: Vec<u8>,
    ) -> String {
        host_api::state_as(
            space,
            subject,
            SCORE.into(),
            value,
            "opinion".into(),
            api::SourceProvenance {
                source: "s626 direct".into(),
            },
            voice,
            named_mod,
        )
        .await
        .unwrap_or_else(|error| format!("error:{error}"))
    }

    async fn s626_retract_as(
        space: String,
        subject: String,
        voice: String,
        named_mod: Option<String>,
    ) -> String {
        host_api::retract_as(space, subject, SCORE.into(), voice, named_mod)
            .await
            .map_or_else(|error| format!("error:{error}"), |()| "ok".into())
    }

    async fn s626_attributions(space: String, ids: Vec<String>) -> Vec<String> {
        match host_api::attributions(space, ids).await {
            Ok(rows) => rows
                .into_iter()
                .map(|row| {
                    format!(
                        "{}|{}|{}",
                        row.id,
                        row.stated_by,
                        row.named_mod.unwrap_or_default()
                    )
                })
                .collect(),
            Err(error) => vec![format!("error:{error}")],
        }
    }
    async fn c1_spaces(
        marker: Option<String>,
    ) -> exports::mods::attitudes_consumer::probe::ChangeSet {
        match host_api::changed_spaces(marker).await {
            Ok(changes) => exports::mods::attitudes_consumer::probe::ChangeSet {
                marker: changes.marker,
                spaces: changes.spaces,
                reread_all: changes.reread_all,
                error: None,
            },
            Err(error) => exports::mods::attitudes_consumer::probe::ChangeSet {
                marker: String::new(),
                spaces: Vec::new(),
                reread_all: true,
                error: Some(error),
            },
        }
    }
    async fn c10_spaces() -> Vec<String> {
        sharing::spaces()
            .await
            .unwrap_or_else(|code| vec![format!("error:{code}")])
    }
    async fn c10_pending(space: String, kinds: Vec<String>) -> Vec<String> {
        match sharing::pending(&space, &kinds).await {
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
    async fn c10_current(space: String, kinds: Vec<String>) -> Vec<String> {
        match api::current(&space, &kinds, None).await {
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
    async fn c10_share(space: String, subject: String, kind: String, value: Vec<u8>) -> String {
        let changes = vec![sharing::ShareChange::State(sharing::ShareStatement {
            subject,
            kind,
            value,
            basis: "opinion".into(),
            source: "consumer C10 probe".into(),
        })];
        match sharing::share(&space, &changes).await {
            Ok(batch) => format!("ok:{}:{}:{}", batch.seq, batch.bytes, batch.written),
            Err(code) => format!("error:{code}"),
        }
    }
    async fn ping() -> bool {
        true
    }
    async fn changed_count() -> u64 {
        read_count()
    }
    async fn declare() -> bool {
        api::declare(
            &[ITEM.into(), COMPARE.into(), SCORE.into(), WORK.into()],
            &[ITEM.into(), COMPARE.into(), SCORE.into(), WORK.into()],
        )
        .await
        .is_ok()
    }
    async fn denial_code(space: String) -> String {
        api::subject(&space, ITEM, "denied", "", &[])
            .await
            .err()
            .unwrap_or_default()
    }
    async fn undeclared_kind(space: String) -> bool {
        api::subject(
            &space,
            "local/attitudes-consumer#subject.secret",
            "secret",
            "",
            &[],
        )
        .await
        .is_err()
    }
    async fn voice_refusals(space: String, subject: String) -> Vec<String> {
        let prov = api::SourceProvenance {
            source: "voice refusal".into(),
        };
        vec![
            api::state(&space, &subject, SCORE, &[1], "opinion", &prov, "self")
                .await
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
            .await
            .err()
            .unwrap_or_default(),
            api::draft(&space, &subject, SCORE, &[1], "opinion", &prov, "self")
                .await
                .err()
                .unwrap_or_default(),
            api::retract(&space, &subject, SCORE, "self")
                .await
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
            .await
            .err()
            .unwrap_or_default(),
        ]
    }
    async fn refusal_codes(space: String, subject: String) -> Vec<String> {
        let prov = api::SourceProvenance {
            source: "refusal check".into(),
        };
        vec![
            api::subject(&space, ITEM, "X", "", &[])
                .await
                .err()
                .unwrap_or_default(),
            api::get(&subject).await.err().unwrap_or_default(),
            api::state(
                &space,
                &subject,
                SCORE,
                &[1],
                "opinion",
                &prov,
                "agent:local/attitudes-consumer",
            )
            .await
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
            .await
            .err()
            .unwrap_or_default(),
            api::retract(&space, &subject, SCORE, "agent:local/attitudes-consumer")
                .await
                .err()
                .unwrap_or_default(),
            api::current(
                &space,
                &[SCORE.into()],
                Some(std::slice::from_ref(&subject)),
            )
            .await
            .err()
            .unwrap_or_default(),
            api::drafts(&space).await.err().unwrap_or_default(),
            api::claim(&space, WORK, &subject, 1000)
                .await
                .err()
                .unwrap_or_default(),
            api::claims(&space).await.err().unwrap_or_default(),
            api::history(
                &space,
                &[SCORE.into()],
                Some(std::slice::from_ref(&subject)),
            )
            .await
            .err()
            .unwrap_or_default(),
        ]
    }
    async fn denied(space: String) -> bool {
        api::subject(&space, ITEM, "denied", "", &[]).await.is_err()
            && api::current(&space, &[SCORE.into()], None).await.is_err()
            && api::drafts(&space).await.is_err()
            && api::claims(&space).await.is_err()
    }
    async fn run() -> bool {
        let Ok(first) = api::subject(SPACE, ITEM, "A", "", &[]).await else {
            return false;
        };
        let Ok(second) = api::subject(SPACE, ITEM, "B", "", &[]).await else {
            return false;
        };
        let Ok(pair) = api::subject(
            SPACE,
            COMPARE,
            "A then B",
            "",
            &[first.clone(), second.clone()],
        )
        .await
        else {
            return false;
        };
        let Ok(Some(found)) = api::get(&pair).await else {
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
        )
        .await
        else {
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
        )
        .await
        else {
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
        )
        .await
        else {
            return false;
        };
        let Ok(current) = api::current(SPACE, &[SCORE.into()], None).await else {
            return false;
        };
        let by_pair = matches!(api::current(SPACE, &[SCORE.into()], Some(std::slice::from_ref(&pair))).await, Ok(rows) if rows.len() == 1);
        let by_first = matches!(api::current(SPACE, &[SCORE.into()], Some(std::slice::from_ref(&first))).await, Ok(rows) if rows.is_empty());
        let Ok(pending) = api::drafts(SPACE).await else {
            return false;
        };
        let Ok(()) = api::claim(SPACE, WORK, &pair, 60_000).await else {
            return false;
        };
        let Ok(claims) = api::claims(SPACE).await else {
            return false;
        };
        let Ok(()) = api::retract(SPACE, &pair, SCORE, "agent:local/attitudes-consumer").await
        else {
            return false;
        };
        let Ok(after) = api::current(SPACE, &[SCORE.into()], None).await else {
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
    async fn leak_blocked(space: String) -> bool {
        matches!(api::current(&space, &[SCORE.into()], None).await, Ok(rows) if rows.is_empty())
            && matches!(api::drafts(&space).await, Ok(rows) if rows.is_empty())
            && matches!(api::history(&space, &[SCORE.into()], None).await, Ok(rows) if rows.is_empty())
    }
    async fn history_check(space: String) -> Vec<String> {
        match api::history(&space, &[SCORE.into()], None).await {
            Ok(rows) => rows.into_iter().map(|row| row.status).collect(),
            Err(code) => vec![format!("error:{code}")],
        }
    }
    async fn history_foreign(space: String) -> String {
        api::history(&space, &["local/other#rating.score".into()], None)
            .await
            .err()
            .unwrap_or_default()
    }
    async fn role_declare() -> bool {
        api::declare_role("judge", "jev", WORK, ITEM, SCORE, "assessment", "stated")
            .await
            .is_ok()
    }
    async fn relay(space: String, item: String, request: String) -> String {
        api::relay_role(&space, "judge", &item, &[7], &request)
            .await
            .unwrap_or_else(|code| format!("error:{code}"))
    }
    async fn relay_labelled(space: String, item: String, request: String, label: String) -> String {
        api::relay_role_labelled(&space, "judge", &item, &[7], &request, &label)
            .await
            .unwrap_or_else(|code| format!("error:{code}"))
    }
    async fn replay(space: String, name: String, item: String) -> String {
        api::replay(&space, &name, &item, &[8])
            .await
            .unwrap_or_else(|code| format!("error:{code}"))
    }
    async fn make_item(space: String) -> String {
        api::subject(&space, ITEM, "demo item", "", &[])
            .await
            .unwrap_or_else(|code| format!("error:{code}"))
    }
    async fn subject_leak(space: String) -> bool {
        let Ok(item) = api::subject(&space, ITEM, "hidden subject", "", &[]).await else {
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
        )
        .await
        else {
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
        )
        .await
        else {
            return false;
        };
        true
    }
}
export!(Consumer);
