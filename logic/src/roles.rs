//! Role declarations and response checks, owned by design/TECHNICAL.md sections 5 and 7.
use serde_json::{Value, json};

fn slug(value: &str) -> bool {
    value.len() <= 64
        && value
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

#[expect(
    clippy::too_many_arguments,
    reason = "C1 role declaration fields and store identity"
)]
pub fn declare(
    data: &mut Value,
    identity: &str,
    name: &str,
    profile: &str,
    worklist: &str,
    item_kind: &str,
    output_kind: &str,
    basis: &str,
    mode: &str,
) -> Result<(), String> {
    if !slug(name)
        || !slug(profile)
        || !matches!(basis, "opinion" | "assessment")
        || !matches!(mode, "stated" | "draft")
        || worklist.is_empty()
        || item_kind.is_empty()
        || output_kind.is_empty()
    {
        return Err("invalid_role".into());
    }
    let declaration = &data["declarations"][identity];
    let reads = declaration["reads"].as_array().ok_or("not_declared")?;
    let writes = declaration["writes"].as_array().ok_or("not_declared")?;
    if !reads.iter().any(|v| v == worklist)
        || !reads.iter().any(|v| v == item_kind)
        || !writes.iter().any(|v| v == worklist)
        || !writes.iter().any(|v| v == output_kind)
    {
        return Err("not_declared".into());
    }
    let updated = json!({"profile":profile,"worklist":worklist,"item_kind":item_kind,
        "output_kind":output_kind,"basis":basis,"mode":mode});
    if data["roles"][identity][name].is_object()
        && data["roles"][identity][name] != updated
        && let Some(spaces) = data["role_enabled"][identity].as_object_mut()
    {
        for enabled in spaces.values_mut() {
            if let Some(roles) = enabled.as_object_mut() {
                roles.remove(name);
            }
        }
    }
    data["roles"][identity][name] = updated;
    Ok(())
}

pub fn enabled<'a>(
    data: &'a Value,
    identity: &str,
    space: &str,
    name: &str,
) -> Result<&'a Value, String> {
    let role = &data["roles"][identity][name];
    if !role.is_object() {
        return Err("role_missing".into());
    }
    if data["role_enabled"][identity][space][name] != true {
        return Err("role_disabled".into());
    }
    Ok(role)
}

pub fn disable(data: &mut Value, identity: &str, space: &str, name: &str) {
    data["role_enabled"][identity][space][name] = json!(false);
    if let Some(claims) = data["claims"].as_array_mut() {
        claims.retain(|claim| {
            claim["holder"] != identity || claim["space"] != space || claim["role"] != name
        });
    }
}

pub fn remove(data: &mut Value, identity: &str) {
    if let Some(roles) = data["roles"].as_object_mut() {
        roles.remove(identity);
    }
    if let Some(enabled) = data["role_enabled"].as_object_mut() {
        enabled.remove(identity);
    }
    release_claims(data, identity, None);
}

pub fn withdraw(data: &mut Value, identity: &str, space: &str) {
    if let Some(spaces) = data["role_enabled"][identity].as_object_mut() {
        spaces.remove(space);
    }
    release_claims(data, identity, Some(space));
}

fn release_claims(data: &mut Value, identity: &str, space: Option<&str>) {
    if let Some(claims) = data["claims"].as_array_mut() {
        claims.retain(|claim| {
            claim["holder"] != identity || space.is_some_and(|name| claim["space"] != name)
        });
    }
}

/// The text a role's session receives (TECHNICAL 5): the item subject's
/// stored type, title and body, and the type and title of each subject its
/// refs name. Nothing else from the store goes in.
pub fn ask(
    data: &Value,
    identity: &str,
    space: &str,
    item_kind: &str,
    item: &str,
) -> Result<String, String> {
    let subjects = data["subjects"].as_array().ok_or("corrupt_store")?;
    let find = |id: &Value| {
        subjects
            .iter()
            .find(|s| s["id"] == *id && s["space"] == space)
    };
    let subject = find(&json!(item))
        .filter(|s| s["kind"] == item_kind)
        .ok_or("subject_missing")?;
    let text = |s: &Value, key: &str| -> Result<String, String> {
        Ok(s[key].as_str().ok_or("corrupt_store")?.to_string())
    };
    let mut refs = Vec::new();
    for reference in subject["refs"].as_array().ok_or("corrupt_store")? {
        let named = find(reference).ok_or("reference_missing")?;
        let kind = text(named, "kind")?;
        crate::access::require(data, identity, space, std::slice::from_ref(&kind), false)?;
        refs.push(json!({"type": kind, "title": text(named, "title")?}));
    }
    Ok(
        json!({"type": text(subject, "kind")?, "title": text(subject, "title")?,
        "body": text(subject, "body")?, "refs": refs})
        .to_string(),
    )
}

/// Parse the one-call C5 answer, preserving scripted byte arrays and text answers.
pub fn parse_role_answer(answer: &str) -> Result<Vec<u8>, String> {
    let bytes: Vec<u8> =
        serde_json::from_str(answer).unwrap_or_else(|_| answer.trim().as_bytes().to_vec());
    if bytes.is_empty() {
        return Err("invalid_response".into());
    }
    if bytes.len() > 4096 {
        return Err("value_too_large".into());
    }
    Ok(bytes)
}

#[cfg(test)]
pub fn parse_answer(entries: &[String]) -> Result<Vec<u8>, String> {
    let mut answer = None;
    let mut complete = false;
    for line in entries {
        let entry: Value = serde_json::from_str(line).map_err(|_| "invalid_response")?;
        if entry["kind"] == "message" && entry["body"]["role"] == "agent" {
            let blocks = entry["body"]["content"]
                .as_array()
                .ok_or("invalid_response")?;
            if blocks.len() != 1 || blocks[0]["type"] != "text" {
                return Err("invalid_response".into());
            }
            let text = blocks[0]["text"].as_str().ok_or("invalid_response")?;
            // A JSON byte array (scripted and recorded answers), else the agent's own text.
            let bytes: Vec<u8> =
                serde_json::from_str(text).unwrap_or_else(|_| text.trim().as_bytes().to_vec());
            if bytes.is_empty() {
                return Err("invalid_response".into());
            }
            if bytes.len() > 4096 {
                return Err("value_too_large".into());
            }
            answer = Some(bytes);
        }
        if entry["kind"] == "turn"
            && entry["body"]["state"] == "idle"
            && entry["body"]["stop"]["kind"] == "completed"
        {
            complete = true;
        }
    }
    if !complete {
        return Err("session_incomplete".into());
    }
    answer.ok_or_else(|| "invalid_response".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> Value {
        json!({
            "declarations":{"local/ranking":{"reads":["local/ranking#pair","local/ranking#entry"],"writes":[]}},
            "approvals":{"local/ranking":{"demo":{"reads":["local/ranking#pair","local/ranking#entry"],"writes":[]}}},
            "subjects":[
                {"id":"local/ranking#entry:1","space":"demo","kind":"local/ranking#entry","title":"Bike lanes","body":"secret entry body","refs":[]},
                {"id":"local/ranking#entry:2","space":"demo","kind":"local/ranking#entry","title":"More trees","body":"","refs":[]},
                {"id":"local/ranking#pair:3","space":"demo","kind":"local/ranking#pair","title":"Which helps more?","body":"Criterion: safety","refs":["local/ranking#entry:1","local/ranking#entry:2"]},
                {"id":"local/other#thing:4","space":"demo","kind":"local/other#thing","title":"Foreign","body":"","refs":[]},
                {"id":"local/ranking#pair:5","space":"elsewhere","kind":"local/ranking#pair","title":"Away","body":"","refs":[]},
                {"id":"local/ranking#pair:6","space":"demo","kind":"local/ranking#pair","title":"Reaches out","body":"","refs":["local/other#thing:4"]}
            ],
            "logs":[{"id":"a:7","space":"demo","subject":"local/ranking#entry:1","kind":"local/ranking#score","voice":"alice","author":"self","value":[99],"prov":{"source":"secret-source"}}],
            "claims":[{"space":"demo","item":"local/ranking#pair:3","holder":"bob","session":"secret-session"}]
        })
    }

    #[test]
    fn s493_ac1_one_call_answer_bytes_and_failures() {
        assert_eq!(parse_role_answer("[42]"), Ok(vec![42]));
        assert_eq!(parse_role_answer("  hello  "), Ok(b"hello".to_vec()));
        assert_eq!(parse_role_answer("  "), Err("invalid_response".into()));
        assert_eq!(
            parse_role_answer(&"x".repeat(4097)),
            Err("value_too_large".into())
        );
    }

    #[test]
    fn s250_ac1_ask_is_the_item_text() {
        let data = json!({"subjects":[{"id":"k:1","space":"demo","kind":"k","title":"T","body":"B","refs":[]}]});
        assert_eq!(
            ask(&data, "page", "demo", "k", "k:1"),
            Ok(r#"{"body":"B","refs":[],"title":"T","type":"k"}"#.into())
        );
    }

    #[test]
    fn s250_ac2_ac3_pair_shows_both_titles_and_nothing_else() {
        let text = ask(
            &store(),
            "local/ranking",
            "demo",
            "local/ranking#pair",
            "local/ranking#pair:3",
        )
        .unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(&text).unwrap(),
            json!({"type":"local/ranking#pair","title":"Which helps more?","body":"Criterion: safety",
                "refs":[{"type":"local/ranking#entry","title":"Bike lanes"},
                        {"type":"local/ranking#entry","title":"More trees"}]})
        );
        for leak in ["99", "alice", "bob", "secret", "self", "entry:1", "pair:3"] {
            assert!(!text.contains(leak), "{leak} leaked into {text}");
        }
    }

    #[test]
    fn s250_ac4_item_of_another_kind_or_space_is_refused() {
        let data = store();
        for (kind, item) in [
            ("local/ranking#pair", "local/other#thing:4"),
            ("local/ranking#pair", "local/ranking#pair:5"),
            ("local/ranking#pair", "local/ranking#pair:404"),
            ("local/ranking#entry", "local/ranking#pair:3"),
        ] {
            assert_eq!(
                ask(&data, "local/ranking", "demo", kind, item),
                Err("subject_missing".into())
            );
        }
    }

    #[test]
    fn s250_ac5_unreadable_ref_is_refused() {
        assert_eq!(
            ask(
                &store(),
                "local/ranking",
                "demo",
                "local/ranking#pair",
                "local/ranking#pair:6"
            ),
            Err("not_declared".into())
        );
    }
    #[test]
    fn adv_s243_redeclare_keeps_enablement() {
        let mut data = json!({"declarations":{"local/rating":{"reads":["local/rating#rating.todo","local/rating#rating.item"],"writes":["local/rating#rating.todo","local/rating#rating.score"]}}});
        declare(
            &mut data,
            "local/rating",
            "rater",
            "careful",
            "local/rating#rating.todo",
            "local/rating#rating.item",
            "local/rating#rating.score",
            "assessment",
            "draft",
        )
        .unwrap();
        data["role_enabled"]["local/rating"]["demo"]["rater"] = json!(true);
        declare(
            &mut data,
            "local/rating",
            "rater",
            "anything",
            "local/rating#rating.todo",
            "local/rating#rating.item",
            "local/rating#rating.score",
            "opinion",
            "stated",
        )
        .unwrap();
        let role = enabled(&data, "local/rating", "demo", "rater").cloned();
        assert!(
            role.as_ref().is_err_and(|e| e == "role_disabled")
                || role
                    .as_ref()
                    .is_ok_and(|r| r["mode"] == "draft" && r["profile"] == "careful"),
            "{role:?}"
        );
    }

    #[test]
    fn adv_s243_role_name_spoofs_voice() {
        let mut data = json!({"declarations":{"local/rating":{"reads":["local/rating#rating.todo","local/rating#rating.item"],"writes":["local/rating#rating.todo","local/rating#rating.score"]}}});
        for name in [
            "rater\u{202e}kcom",
            "rater/claude-opus",
            "rater\nagent:other/x",
        ] {
            assert_eq!(
                declare(
                    &mut data,
                    "local/rating",
                    name,
                    "mock",
                    "local/rating#rating.todo",
                    "local/rating#rating.item",
                    "local/rating#rating.score",
                    "assessment",
                    "stated"
                ),
                Err("invalid_role".into())
            );
        }
    }
    #[test]
    fn s278_ac2_role_slugs_have_a_bounded_alphanumeric_start() {
        let mut data = json!({"declarations":{"local/rating":{"reads":["local/rating#rating.todo","local/rating#rating.item"],"writes":["local/rating#rating.todo","local/rating#rating.score"]}}});
        let edge = "x".repeat(64);
        assert_eq!(
            declare(
                &mut data,
                "local/rating",
                &edge,
                &edge,
                "local/rating#rating.todo",
                "local/rating#rating.item",
                "local/rating#rating.score",
                "assessment",
                "stated"
            ),
            Ok(())
        );
        for bad in ["-rater".to_string(), "x".repeat(65)] {
            assert_eq!(
                declare(
                    &mut data,
                    "local/rating",
                    &bad,
                    "mock",
                    "local/rating#rating.todo",
                    "local/rating#rating.item",
                    "local/rating#rating.score",
                    "assessment",
                    "stated"
                ),
                Err("invalid_role".into())
            );
            assert_eq!(
                declare(
                    &mut data,
                    "local/rating",
                    "rater",
                    &bad,
                    "local/rating#rating.todo",
                    "local/rating#rating.item",
                    "local/rating#rating.score",
                    "assessment",
                    "stated"
                ),
                Err("invalid_role".into())
            );
        }
    }
    #[test]
    fn ac1_role_requires_declared_kinds() {
        let mut data = json!({"declarations":{"local/rating":{"reads":["local/rating#rating.todo","local/rating#rating.item"],"writes":["local/rating#rating.todo","local/rating#rating.score"]}}});
        assert_eq!(
            declare(
                &mut data,
                "local/rating",
                "rater",
                "mock",
                "local/rating#rating.todo",
                "local/rating#rating.item",
                "local/rating#rating.score",
                "assessment",
                "stated"
            ),
            Ok(())
        );
        assert_eq!(
            declare(
                &mut data,
                "local/rating",
                "bad",
                "mock",
                "other#rating.todo",
                "local/rating#rating.item",
                "local/rating#rating.score",
                "assessment",
                "stated"
            ),
            Err("not_declared".into())
        );
        data["declarations"]["local/rating"]["writes"] = json!(["local/rating#rating.score"]);
        assert_eq!(
            declare(
                &mut data,
                "local/rating",
                "rater",
                "mock",
                "local/rating#rating.todo",
                "local/rating#rating.item",
                "local/rating#rating.score",
                "assessment",
                "stated"
            ),
            Err("not_declared".into())
        );
    }
    #[test]
    fn adv_s243_complete_after_owner_disable() {
        let mut data = json!({"roles":{"local/rating":{"rater":{},"other":{}}},
            "role_enabled":{"local/rating":{"demo":{"rater":true,"other":true},"elsewhere":{"rater":true}}},
            "claims":[{"space":"demo","holder":"local/rating","role":"rater"},
                      {"space":"demo","holder":"local/rating","role":"other"},
                      {"space":"elsewhere","holder":"local/rating","role":"rater"}]});
        disable(&mut data, "local/rating", "demo", "rater");
        assert_eq!(
            enabled(&data, "local/rating", "demo", "rater"),
            Err("role_disabled".into())
        );
        assert_eq!(data["claims"].as_array().unwrap().len(), 2);
        assert!(
            data["claims"]
                .as_array()
                .unwrap()
                .iter()
                .all(|c| c["space"] != "demo" || c["role"] != "rater")
        );
        assert_eq!(
            enabled(&data, "local/rating", "demo", "other"),
            Ok(&json!({}))
        );
        assert_eq!(
            enabled(&data, "local/rating", "elsewhere", "rater"),
            Ok(&json!({}))
        );
    }

    #[test]
    fn ac4_disabled_role_is_refused() {
        // F-WRK-4: a role runs in a space only after the participant enabled it there.
        let mut data = json!({"roles":{"local/rating":{"rater":{}}},"role_enabled":{}});
        assert_eq!(
            enabled(&data, "local/rating", "s", "rater"),
            Err("role_disabled".into())
        );
        data["role_enabled"]["local/rating"]["s"]["rater"] = json!(true);
        assert_eq!(enabled(&data, "local/rating", "s", "rater"), Ok(&json!({})));
    }
    #[test]
    fn ac4_invalid_agent_answer_is_refused() {
        assert_eq!(parse_answer(&[json!({"kind":"message","body":{"role":"agent","content":[{"type":"text","text":"  "}]}}).to_string(),json!({"kind":"turn","body":{"state":"idle","stop":{"kind":"completed"}}}).to_string()]), Err("invalid_response".into()));
    }

    #[test]
    fn plain_text_agent_answer_is_the_value() {
        let completed =
            json!({"kind":"turn","body":{"state":"idle","stop":{"kind":"completed"}}}).to_string();
        let message = |text: &str| {
            json!({"kind":"message","body":{"role":"agent","content":[{"type":"text","text":text}]}})
                .to_string()
        };
        assert_eq!(
            parse_answer(&[message(" 8\n"), completed.clone()]),
            Ok(b"8".to_vec())
        );
        assert_eq!(
            parse_answer(&[message(r#"{"proposals":[]}"#), completed]),
            Ok(br#"{"proposals":[]}"#.to_vec())
        );
    }

    #[test]
    fn p1_2_agent_answer_refusals() {
        let message = |blocks: Value| {
            json!({"kind":"message","body":{"role":"agent","content":blocks}}).to_string()
        };
        let completed =
            json!({"kind":"turn","body":{"state":"idle","stop":{"kind":"completed"}}}).to_string();
        assert_eq!(
            parse_answer(&[message(json!([{"type":"text","text":"[1]"}]))]),
            Err("session_incomplete".into())
        );
        assert_eq!(
            parse_answer(&[
                message(json!([{"type":"text","text":"[1]"},{"type":"text","text":"[2]"}])),
                completed.clone()
            ]),
            Err("invalid_response".into())
        );
        let oversized = serde_json::to_string(&vec![1_u8; 4097]).unwrap();
        assert_eq!(
            parse_answer(&[
                message(json!([{"type":"text","text":oversized}])),
                completed
            ]),
            Err("value_too_large".into())
        );
    }

    #[test]
    fn ac1_completed_agent_answer_yields_value() {
        let entries = [
            json!({"kind":"message","body":{"role":"agent","content":[{"type":"text","text":"[42]"}]}}).to_string(),
            json!({"kind":"turn","body":{"state":"idle","stop":{"kind":"completed"}}}).to_string(),
        ];
        assert_eq!(parse_answer(&entries), Ok(vec![42]));
    }

    #[test]
    fn ac4_removed_capability_cannot_resurrect_role_enablement() {
        let mut data = json!({"roles":{"local/rating":{"rater":{}}},"role_enabled":{"local/rating":{"demo":{"rater":true}}}});
        remove(&mut data, "local/rating");
        assert_eq!(
            enabled(&data, "local/rating", "demo", "rater"),
            Err("role_missing".into())
        );
        data["roles"]["local/rating"]["rater"] = json!({});
        assert_eq!(
            enabled(&data, "local/rating", "demo", "rater"),
            Err("role_disabled".into())
        );
    }

    #[test]
    fn ac4_withdrawn_space_cannot_resurrect_role_enablement() {
        let mut data = json!({"roles":{"local/rating":{"rater":{}}},"role_enabled":{"local/rating":{"demo":{"rater":true},"other":{"rater":true}}},"claims":[{"space":"demo","holder":"local/rating"},{"space":"other","holder":"local/rating"}]});
        withdraw(&mut data, "local/rating", "demo");
        assert_eq!(data["claims"].as_array().unwrap().len(), 1);
        assert_eq!(data["claims"][0]["space"], "other");
        assert_eq!(
            enabled(&data, "local/rating", "demo", "rater"),
            Err("role_disabled".into())
        );
        assert_eq!(
            enabled(&data, "local/rating", "other", "rater"),
            Ok(&json!({}))
        );
    }
}
