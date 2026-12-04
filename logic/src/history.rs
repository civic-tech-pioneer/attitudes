//! The checked history read of a capability's own kinds, owned by design/TECHNICAL.md section 7.
use serde_json::{Value, json};

/// Every log entry of the caller's own `kinds` in `space`, oldest first, each
/// with its status: `current`, `superseded`, `retracted` (a stated entry a
/// retraction ended), `retraction` (the marker), `pending`, `confirmed` or
/// `declined` (drafts). The read checks and omissions are those of `current`.
pub fn history(
    data: &Value,
    identity: &str,
    space: &str,
    kinds: &[String],
    subjects: Option<&[String]>,
) -> Result<Vec<(Value, &'static str)>, String> {
    if identity != "page"
        && kinds.iter().any(|kind| {
            kind.split_once('#')
                .is_none_or(|(owner, _)| owner != identity)
        })
    {
        return Err("kind_not_owned".into());
    }
    crate::access::require(data, identity, space, kinds, false)?;
    let all = data["subjects"].as_array().ok_or("corrupt_store")?;
    for id in subjects.unwrap_or_default() {
        let subject = all
            .iter()
            .find(|entry| entry["id"] == *id)
            .ok_or("subject_missing")?;
        if subject["space"] != space {
            return Err("subject_missing".into());
        }
        let kind = subject["kind"].as_str().ok_or("corrupt_store")?;
        crate::access::require(data, identity, space, &[kind.to_string()], false)?;
    }
    let logs = data["logs"].as_array().ok_or("corrupt_store")?;
    let chosen: Vec<&Value> = logs
        .iter()
        .filter(|entry| {
            crate::visible(data, identity, space, entry)
                && entry["kind"]
                    .as_str()
                    .is_some_and(|kind| kinds.iter().any(|k| k == kind))
                && subjects.is_none_or(|selected| {
                    entry["subject"]
                        .as_str()
                        .is_some_and(|subject| selected.iter().any(|s| s == subject))
                })
        })
        .collect();
    let key = |entry: &Value| {
        (
            entry["author"].clone(),
            entry["voice"].clone(),
            entry["subject"].clone(),
            entry["kind"].clone(),
        )
    };
    let mut out = Vec::with_capacity(chosen.len());
    for (index, entry) in chosen.iter().enumerate() {
        let status = match entry["state"].as_str().ok_or("corrupt_store")? {
            "stated" => {
                let own = key(entry);
                match chosen[index + 1..].iter().find(|later| {
                    key(later) == own
                        && matches!(later["state"].as_str(), Some("stated" | "retracted"))
                }) {
                    None => "current",
                    Some(later) if later["state"] == "retracted" => "retracted",
                    Some(_) => "superseded",
                }
            }
            "retracted" => "retraction",
            "draft" => "pending",
            "resolved" => {
                let source = format!(
                    "agent-assisted:{}",
                    entry["id"].as_str().ok_or("corrupt_store")?
                );
                // Only the draft's own stated copy, written after it in the
                // same space for the same subject and kind, confirms it.
                let at = logs
                    .iter()
                    .position(|e| std::ptr::eq(e, *entry))
                    .ok_or("corrupt_store")?;
                if logs[at + 1..].iter().any(|later| {
                    later["prov"]["source"] == source.as_str()
                        && later["state"] == "stated"
                        && later["author"] == "self"
                        && later["space"] == entry["space"]
                        && later["subject"] == entry["subject"]
                        && later["kind"] == entry["kind"]
                }) {
                    "confirmed"
                } else {
                    "declined"
                }
            }
            _ => return Err("corrupt_store".into()),
        };
        let mut entry = (*entry).clone();
        if status == "retraction" && entry.get("basis").is_none() {
            // A retraction marker stores no basis; C1 returns it empty.
            entry["basis"] = json!("");
        }
        out.push((entry, status));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ME: &str = "local/rating";
    const SCORE: &str = "local/rating#rating.score";
    const ITEM: &str = "local/rating#rating.item";

    fn entry(id: u64, subject: &str, voice: &str, state: &str, source: &str) -> Value {
        json!({"id": format!("a:{id}"), "space": "demo", "author": "self", "voice": voice,
            "subject": subject, "kind": SCORE, "value": [id], "basis": "opinion",
            "prov": {"capability": ME, "space": "demo", "source": source},
            "seq": id, "state": state})
    }

    /// A store in the shape every release so far wrote: no field this slice adds.
    fn store(logs: Vec<Value>) -> Value {
        json!({"next": 100, "claims": [],
            "subjects": [
                {"id": "local/rating#rating.item:1", "space": "demo", "kind": ITEM, "title": "A", "body": "", "refs": [], "origin": {"capability": ME, "space": "demo"}},
                {"id": "local/rating#rating.item:2", "space": "elsewhere", "kind": ITEM, "title": "B", "body": "", "refs": [], "origin": {"capability": ME, "space": "elsewhere"}},
                {"id": "local/other#thing:3", "space": "demo", "kind": "local/other#thing.x", "title": "C", "body": "", "refs": [], "origin": {"capability": "local/other", "space": "demo"}}
            ],
            "logs": logs,
            "declarations": {ME: {"reads": [SCORE, ITEM], "writes": [SCORE]}},
            "approvals": {ME: {"demo": {"reads": [SCORE, ITEM], "writes": [SCORE]}}}})
    }

    fn statuses(
        data: &Value,
        subjects: Option<&[String]>,
    ) -> Result<Vec<(String, &'static str)>, String> {
        Ok(history(data, ME, "demo", &[SCORE.into()], subjects)?
            .into_iter()
            .map(|(entry, status)| (entry["id"].as_str().unwrap().to_string(), status))
            .collect())
    }

    const ONE: &str = "local/rating#rating.item:1";
    const AGENT: &str = "agent:local/rating";

    #[test]
    fn s273_1_ac1_superseded_retracted_and_current() {
        // F-APP-2 (part: the history; the row's other fields are in ui-src/src/inside.test.ts): the history of an object's attitudes marks each entry superseded, retracted or current.
        let data = store(vec![
            entry(1, ONE, AGENT, "stated", "p"),
            entry(2, ONE, "self", "stated", "p"),
            entry(3, ONE, AGENT, "draft", "p"),
            entry(4, ONE, AGENT, "stated", "p"),
            entry(5, ONE, AGENT, "retracted", "retraction"),
        ]);
        let mut bare = data.clone();
        bare["logs"][4].as_object_mut().unwrap().remove("basis");
        let read = history(&bare, ME, "demo", &[SCORE.into()], None).unwrap();
        assert_eq!(read[4].0["basis"], "");
        assert_eq!(
            statuses(&data, None),
            Ok(vec![
                ("a:1".into(), "superseded"),
                ("a:2".into(), "current"),
                ("a:3".into(), "pending"),
                ("a:4".into(), "retracted"),
                ("a:5".into(), "retraction"),
            ])
        );
    }

    #[test]
    fn s273_1_ac1_draft_does_not_supersede() {
        let data = store(vec![
            entry(1, ONE, AGENT, "stated", "p"),
            entry(2, ONE, AGENT, "draft", "p"),
        ]);
        assert_eq!(
            statuses(&data, None),
            Ok(vec![("a:1".into(), "current"), ("a:2".into(), "pending")])
        );
    }

    #[test]
    fn s273_1_ac2_confirmed_and_declined_drafts() {
        let data = store(vec![
            entry(1, ONE, AGENT, "resolved", "p"),
            entry(2, ONE, AGENT, "resolved", "p"),
            entry(3, ONE, "self", "stated", "agent-assisted:a:1"),
        ]);
        assert_eq!(
            statuses(&data, None),
            Ok(vec![
                ("a:1".into(), "confirmed"),
                ("a:2".into(), "declined"),
                ("a:3".into(), "current"),
            ])
        );
    }

    #[test]
    fn s273_r1_f1_1_matching_source_elsewhere_does_not_confirm() {
        let mut other = entry(
            2,
            "local/rating#rating.item:2",
            "self",
            "stated",
            "agent-assisted:a:1",
        );
        other["space"] = json!("elsewhere");
        other["prov"]["space"] = json!("elsewhere");
        let data = store(vec![entry(1, ONE, AGENT, "resolved", "p"), other]);
        assert_eq!(statuses(&data, None), Ok(vec![("a:1".into(), "declined")]));
    }

    #[test]
    fn s273_1_ac3_other_identity_kinds_and_grants_are_refused() {
        let data = store(vec![]);
        for kinds in [
            vec!["local/other#rating.score".to_string()],
            vec![SCORE.into(), "local/rating-2#rating.score".into()],
            vec!["rating.score".into()],
        ] {
            assert_eq!(
                history(&data, ME, "demo", &kinds, None),
                Err("kind_not_owned".into())
            );
        }
        assert_eq!(
            history(&data, ME, "elsewhere", &[SCORE.into()], None),
            Err("not_granted".into())
        );
        assert_eq!(
            history(
                &data,
                "local/new",
                "demo",
                &["local/new#rating.x".into()],
                None
            ),
            Err("not_declared".into())
        );
        assert_eq!(
            history(
                &data,
                "page",
                "demo",
                &["local/other#rating.score".into()],
                None
            ),
            Ok(vec![])
        );
    }

    #[test]
    fn s273_1_ac4_unreadable_entries_are_left_out() {
        let mut data = store(vec![
            entry(1, ONE, AGENT, "stated", "p"),
            entry(2, "local/other#thing:3", AGENT, "stated", "p"),
        ]);
        assert_eq!(statuses(&data, None), Ok(vec![("a:1".into(), "current")]));
        data["approvals"][ME]["demo"]["reads"] = json!([SCORE]);
        assert_eq!(statuses(&data, None), Ok(vec![]));
    }

    #[test]
    fn s273_1_ac4_subject_filter_is_checked() {
        let data = store(vec![entry(1, ONE, AGENT, "stated", "p")]);
        assert_eq!(
            statuses(&data, Some(&[ONE.into()])),
            Ok(vec![("a:1".into(), "current")])
        );
        for (id, error) in [
            ("missing:9", "subject_missing"),
            ("local/rating#rating.item:2", "subject_missing"),
            ("local/other#thing:3", "not_declared"),
        ] {
            assert_eq!(statuses(&data, Some(&[id.into()])), Err(error.into()));
        }
    }

    #[test]
    fn s273_1_ac5_pre_slice_store_reads_unchanged() {
        let data = store(vec![
            entry(1, ONE, AGENT, "stated", "p"),
            entry(2, ONE, AGENT, "stated", "p"),
        ]);
        let before = data.clone();
        let read = history(&data, ME, "demo", &[SCORE.into()], None).unwrap();
        assert_eq!(read[1].0, before["logs"][1]);
        assert_eq!(data, before);
    }
}
