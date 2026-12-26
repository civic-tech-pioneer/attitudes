//! Capability declarations and participant grants, owned by design/TECHNICAL.md sections 3 and 7.
use serde_json::{Value, json};

fn list(value: &Value) -> Option<Vec<String>> {
    value
        .as_array()?
        .iter()
        .map(|item| item.as_str().map(str::to_string))
        .collect()
}

pub(crate) fn valid_kind(kind: &str) -> bool {
    kind.split_once('#').is_some_and(|(owner, display)| {
        !owner.is_empty()
            && !display.is_empty()
            && display.contains('.')
            && !display.contains('#')
            && !kind.contains(':')
            && !kind
                .chars()
                .any(|ch| ch.is_control() || format_character(ch))
    })
}

pub fn format_character(ch: char) -> bool {
    matches!(ch as u32,
        0x00ad | 0x061c | 0x06dd | 0x070f | 0x08e2 | 0x180e | 0xfeff | 0x110bd | 0x110cd | 0xe0001
        | 0x0600..=0x0605 | 0x0890..=0x0891 | 0x200b..=0x200f | 0x202a..=0x202e
        | 0x2060..=0x2064 | 0x2066..=0x206f | 0xfff9..=0xfffb | 0x13430..=0x13440
        | 0x1bca0..=0x1bca3 | 0x1d173..=0x1d17a | 0xe0020..=0xe007f)
}

pub fn declare(
    data: &mut Value,
    identity: &str,
    reads: Vec<String>,
    writes: Vec<String>,
) -> Result<(), String> {
    let declaration = checked_declaration(identity, reads, writes)?;
    let reads = list(&declaration["reads"]).ok_or("corrupt_store")?;
    let writes = list(&declaration["writes"]).ok_or("corrupt_store")?;
    if let Some(spaces) = data["approvals"][identity].as_object_mut() {
        for approval in spaces.values_mut() {
            for (operation, allowed) in [("reads", &reads), ("writes", &writes)] {
                let old = list(&approval[operation]).ok_or("corrupt_store")?;
                approval[operation] = json!(
                    old.into_iter()
                        .filter(|kind| allowed.contains(kind))
                        .collect::<Vec<_>>()
                );
            }
        }
    }
    data["declarations"][identity] = declaration;
    Ok(())
}

pub fn checked_declaration(
    identity: &str,
    reads: Vec<String>,
    writes: Vec<String>,
) -> Result<Value, String> {
    if reads.len() + writes.len() > 128 || reads.iter().chain(&writes).any(|kind| kind.len() > 256)
    {
        return Err("declaration_too_large".into());
    }
    if identity
        .split_once('/')
        .is_none_or(|(publisher, slug)| publisher.is_empty() || slug.is_empty())
    {
        return Err("caller_not_mod".into());
    }
    if reads.iter().chain(&writes).any(|kind| !valid_kind(kind)) {
        return Err("invalid_kind".into());
    }
    if writes.iter().any(|kind| {
        kind.split_once('#')
            .is_none_or(|(owner, _)| owner != identity)
    }) {
        return Err("kind_not_owned".into());
    }
    let mut reads = reads;
    let mut writes = writes;
    reads.sort();
    reads.dedup();
    writes.sort();
    writes.dedup();
    Ok(json!({"reads": reads, "writes": writes}))
}

pub fn approve(
    data: &mut Value,
    identity: &str,
    space: &str,
    reads: Vec<String>,
    writes: Vec<String>,
) -> Result<(), String> {
    if space.is_empty() || identity.is_empty() {
        return Err("invalid_grant".into());
    }
    let declaration = &data["declarations"][identity];
    let declared_reads = list(&declaration["reads"]).ok_or("declaration_missing")?;
    let declared_writes = list(&declaration["writes"]).ok_or("declaration_missing")?;
    if !reads.iter().all(|kind| declared_reads.contains(kind))
        || !writes.iter().all(|kind| declared_writes.contains(kind))
    {
        return Err("not_declared".into());
    }
    let mut reads = reads;
    let mut writes = writes;
    reads.sort();
    reads.dedup();
    writes.sort();
    writes.dedup();
    let previous = &data["approvals"][identity][space];
    let had_writes = if previous.is_null() {
        false
    } else {
        !list(&previous["writes"]).ok_or("corrupt_store")?.is_empty()
    };
    let self_state = !writes.is_empty() && (!had_writes || previous["self_state"] == true);
    data["approvals"][identity][space] =
        json!({"reads": reads, "writes": writes, "self_state": self_state});
    Ok(())
}

pub fn allow_self_state(data: &mut Value, identity: &str, space: &str) -> Result<(), String> {
    let approval = &mut data["approvals"][identity][space];
    if list(&approval["writes"]).ok_or("not_granted")?.is_empty() {
        return Err("not_granted".into());
    }
    approval["self_state"] = json!(true);
    Ok(())
}

pub fn require_self_state(
    data: &Value,
    identity: &str,
    space: &str,
    kind: &str,
) -> Result<(), String> {
    require(data, identity, space, &[kind.to_string()], true)?;
    if data["approvals"][identity][space]["self_state"] == true {
        Ok(())
    } else {
        Err("self_state_not_granted".into())
    }
}

pub fn require(
    data: &Value,
    identity: &str,
    space: &str,
    kinds: &[String],
    write: bool,
) -> Result<(), String> {
    if identity == "page" {
        return Ok(());
    }
    let operation = if write { "writes" } else { "reads" };
    let declared = list(&data["declarations"][identity][operation]).ok_or("not_declared")?;
    if kinds.iter().any(|kind| !declared.contains(kind)) {
        return Err("not_declared".into());
    }
    let approved = list(&data["approvals"][identity][space][operation]).ok_or("not_granted")?;
    if kinds.iter().all(|kind| approved.contains(kind)) {
        Ok(())
    } else {
        Err("not_granted".into())
    }
}

pub fn can_read(data: &Value, identity: &str, space: &str, kind: &str) -> bool {
    require(data, identity, space, &[kind.to_string()], false).is_ok()
}

pub fn remove(data: &mut Value, identity: &str) -> Result<(), String> {
    if data["declarations"]
        .as_object_mut()
        .ok_or("corrupt_store")?
        .remove(identity)
        .is_none()
    {
        return Err("declaration_missing".into());
    }
    data["approvals"]
        .as_object_mut()
        .ok_or("corrupt_store")?
        .remove(identity);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn data() -> Value {
        json!({"declarations": {}, "approvals": {}})
    }
    const RATING: &str = "alice/rating#rating.score";

    #[test]
    fn ac1_missing_declaration_and_approval_deny() {
        let data = data();
        assert_eq!(
            require(&data, "alice/rating", "s", &[RATING.into()], true),
            Err("not_declared".into())
        );
    }
    #[test]
    fn ac1_agents_cannot_declare_as_capabilities() {
        let mut data = data();
        assert_eq!(
            declare(&mut data, "agent:rater", vec![], vec![]),
            Err("caller_not_mod".into())
        );
    }
    #[test]
    fn ac2_declaration_proposes_and_grants_nothing() {
        let mut data = data();
        assert_eq!(
            declare(
                &mut data,
                "alice/rating",
                vec![RATING.into()],
                vec![RATING.into()]
            ),
            Ok(())
        );
        assert_eq!(
            require(&data, "alice/rating", "s", &[RATING.into()], true),
            Err("not_granted".into())
        );
    }
    #[test]
    fn ac2_undeclared_kind_reports_not_declared_even_with_an_approval() {
        let mut data = data();
        declare(
            &mut data,
            "alice/rating",
            vec![RATING.into()],
            vec![RATING.into()],
        )
        .unwrap();
        approve(
            &mut data,
            "alice/rating",
            "s",
            vec![RATING.into()],
            vec![RATING.into()],
        )
        .unwrap();
        let other = "alice/rating#rating.other".to_string();
        assert_eq!(
            require(
                &data,
                "alice/rating",
                "s",
                std::slice::from_ref(&other),
                false
            ),
            Err("not_declared".into())
        );
        assert_eq!(
            require(&data, "alice/rating", "s", &[RATING.into(), other], true),
            Err("not_declared".into())
        );
    }
    #[test]
    fn f_saf_1_ac3_approval_is_exact_space_identity_and_operation() {
        // F-SAF-1: approval is scoped to an exact space, identity, and operation.
        let mut data = data();
        assert_eq!(
            declare(
                &mut data,
                "alice/rating",
                vec![RATING.into()],
                vec![RATING.into()]
            ),
            Ok(())
        );
        assert_eq!(
            approve(&mut data, "alice/rating", "s", vec![RATING.into()], vec![]),
            Ok(())
        );
        assert_eq!(
            require(&data, "alice/rating", "s", &[RATING.into()], false),
            Ok(())
        );
        assert_eq!(
            require(&data, "alice/rating", "s", &[RATING.into()], true),
            Err("not_granted".into())
        );
        assert!(require(&data, "alice/rating", "other", &[RATING.into()], false).is_err());
        assert!(require(&data, "bob/rating", "s", &[RATING.into()], false).is_err());
    }
    #[test]
    fn ac4_widening_declaration_does_not_widen_approval() {
        let mut data = data();
        assert_eq!(
            declare(&mut data, "alice/rating", vec![], vec![RATING.into()]),
            Ok(())
        );
        assert_eq!(
            approve(&mut data, "alice/rating", "s", vec![], vec![RATING.into()]),
            Ok(())
        );
        let other = "alice/rating#rating.reason".to_string();
        assert_eq!(
            declare(
                &mut data,
                "alice/rating",
                vec![],
                vec![RATING.into(), other.clone()]
            ),
            Ok(())
        );
        assert!(require(&data, "alice/rating", "s", &[other], true).is_err());
    }
    #[test]
    fn ac5_publisher_owns_write_kind_and_cannot_spoof() {
        let mut data = data();
        assert_eq!(
            declare(&mut data, "bob/rating", vec![], vec![RATING.into()]),
            Err("kind_not_owned".into())
        );
    }
    #[test]
    fn ac4_removed_kind_does_not_resurrect_after_redeclaration() {
        let mut data = data();
        assert_eq!(
            declare(&mut data, "alice/rating", vec![], vec![RATING.into()]),
            Ok(())
        );
        assert_eq!(
            approve(&mut data, "alice/rating", "s", vec![], vec![RATING.into()]),
            Ok(())
        );
        assert_eq!(declare(&mut data, "alice/rating", vec![], vec![]), Ok(()));
        assert_eq!(
            declare(&mut data, "alice/rating", vec![], vec![RATING.into()]),
            Ok(())
        );
        assert!(require(&data, "alice/rating", "s", &[RATING.into()], true).is_err());
    }
    #[test]
    fn ac6_withdrawal_denies_next_call() {
        let mut data = data();
        assert_eq!(
            declare(&mut data, "alice/rating", vec![], vec![RATING.into()]),
            Ok(())
        );
        assert_eq!(
            approve(&mut data, "alice/rating", "s", vec![], vec![RATING.into()]),
            Ok(())
        );
        data["approvals"]["alice/rating"] = json!({});
        assert!(require(&data, "alice/rating", "s", &[RATING.into()], true).is_err());
    }

    #[test]
    fn s626_ac4_old_grant_requires_new_self_state_consent() {
        // F-AGT-6 / F-SAF-1: the previous release stored only reads and writes.
        let mut data = data();
        declare(&mut data, "alice/rating", vec![], vec![RATING.into()]).unwrap();
        data["approvals"]["alice/rating"]["s"] = json!({"reads": [], "writes": [RATING]});
        assert_eq!(
            require(&data, "alice/rating", "s", &[RATING.into()], true),
            Ok(())
        );
        assert_eq!(
            require_self_state(&data, "alice/rating", "s", RATING),
            Err("self_state_not_granted".into())
        );
        allow_self_state(&mut data, "alice/rating", "s").unwrap();
        assert_eq!(
            require_self_state(&data, "alice/rating", "s", RATING),
            Ok(())
        );
        data["approvals"]["alice/rating"]
            .as_object_mut()
            .unwrap()
            .remove("s");
        assert_eq!(
            require_self_state(&data, "alice/rating", "s", RATING),
            Err("not_granted".into())
        );
    }

    #[test]
    fn s626_d1_1_reapproval_cannot_silently_upgrade_an_old_write_grant() {
        // F-AGT-6: the notice is absent when a write was already approved.
        let more = "alice/rating#rating.extra";
        let mut data = data();
        declare(
            &mut data,
            "alice/rating",
            vec![],
            vec![RATING.into(), more.into()],
        )
        .unwrap();
        data["approvals"]["alice/rating"]["s"] = json!({"reads": [], "writes": [RATING]});
        for writes in [vec![RATING.into()], vec![RATING.into(), more.into()]] {
            approve(&mut data, "alice/rating", "s", vec![], writes).unwrap();
            assert_eq!(
                require_self_state(&data, "alice/rating", "s", RATING),
                Err("self_state_not_granted".into())
            );
        }
        allow_self_state(&mut data, "alice/rating", "s").unwrap();
        approve(&mut data, "alice/rating", "s", vec![], vec![RATING.into()]).unwrap();
        assert_eq!(
            require_self_state(&data, "alice/rating", "s", RATING),
            Ok(())
        );
        approve(&mut data, "alice/rating", "s", vec![], vec![]).unwrap();
        assert_eq!(
            require_self_state(&data, "alice/rating", "s", RATING),
            Err("not_granted".into())
        );
        approve(&mut data, "alice/rating", "s", vec![], vec![RATING.into()]).unwrap();
        assert_eq!(
            require_self_state(&data, "alice/rating", "s", RATING),
            Ok(())
        );
    }

    #[test]
    fn s626_d1_1_first_write_approval_grants_self_state() {
        // F-AGT-6: the notice is shown before the first approved write.
        let mut data = data();
        declare(&mut data, "alice/rating", vec![], vec![RATING.into()]).unwrap();
        approve(&mut data, "alice/rating", "s", vec![], vec![RATING.into()]).unwrap();
        assert_eq!(
            require_self_state(&data, "alice/rating", "s", RATING),
            Ok(())
        );
    }

    #[test]
    fn f1_4_declaration_cannot_fill_the_store() {
        let mut data = data();
        let kinds = (0..4_150)
            .map(|index| format!("alice/rating#rating.k{index}.{}", "x".repeat(1_000)))
            .collect();
        assert_eq!(
            declare(&mut data, "alice/rating", kinds, vec![]),
            Err("declaration_too_large".into())
        );
        assert!(
            data["declarations"]
                .as_object()
                .is_some_and(serde_json::Map::is_empty)
        );
    }

    #[test]
    fn f1_4_owner_removal_revokes_all_spaces() {
        let mut data = data();
        declare(&mut data, "alice/rating", vec![RATING.into()], vec![]).unwrap();
        approve(&mut data, "alice/rating", "s", vec![RATING.into()], vec![]).unwrap();
        remove(&mut data, "alice/rating").unwrap();
        assert_eq!(
            require(&data, "alice/rating", "s", &[RATING.into()], false),
            Err("not_declared".into())
        );
        assert!(data["approvals"]["alice/rating"].is_null());
    }

    #[test]
    fn adv_s236_declaration_json_escapes_bounded() {
        let mut data = data();
        let kinds: Vec<String> = (0..128)
            .map(|i| {
                let b = format!("a/b{i:03}#x.");
                format!("{b}{}", "\u{1}".repeat(256 - b.len()))
            })
            .collect();
        assert_eq!(
            declare(&mut data, "local/atk", kinds, vec![]),
            Err("invalid_kind".into())
        );
        assert!(serde_json::to_vec(&data).map_or(0, |b| b.len()) <= 2 * 128 * 256);
    }

    #[test]
    fn d001_cross_capability_read_needs_approval() {
        let mut data = data();
        let kind = "bob/delib#delib.claim".to_string();
        assert_eq!(
            declare(&mut data, "alice/rating", vec![kind.clone()], vec![]),
            Ok(())
        );
        assert_eq!(
            require(
                &data,
                "alice/rating",
                "s",
                std::slice::from_ref(&kind),
                false
            ),
            Err("not_granted".into())
        );
        assert_eq!(
            approve(&mut data, "alice/rating", "s", vec![kind.clone()], vec![]),
            Ok(())
        );
        assert_eq!(require(&data, "alice/rating", "s", &[kind], false), Ok(()));
    }

    #[test]
    fn declaration_bounds_exact_edges() {
        let mut data = data();
        let kind = format!(
            "alice/rating#rating.{}",
            "x".repeat(256 - "alice/rating#rating.".len())
        );
        assert_eq!(kind.len(), 256);
        assert_eq!(
            declare(&mut data, "alice/rating", vec![kind.clone()], vec![]),
            Ok(())
        );
        assert_eq!(
            declare(&mut data, "alice/rating", vec![format!("{kind}x")], vec![]),
            Err("declaration_too_large".into())
        );
        let kinds: Vec<String> = (0..128)
            .map(|i| format!("alice/rating#rating.k{i}"))
            .collect();
        assert_eq!(
            declare(&mut data, "alice/rating", kinds.clone(), vec![]),
            Ok(())
        );
        let mut too_many = kinds;
        too_many.push("alice/rating#rating.extra".into());
        assert_eq!(
            declare(&mut data, "alice/rating", too_many, vec![]),
            Err("declaration_too_large".into())
        );
    }

    #[test]
    fn format_characters_are_invalid_kinds() {
        for ch in ['\u{1}', '\u{200b}', '\u{2066}'] {
            let mut data = data();
            assert_eq!(
                declare(
                    &mut data,
                    "alice/rating",
                    vec![format!("alice/rating#rating.{ch}x")],
                    vec![]
                ),
                Err("invalid_kind".into())
            );
        }
    }
}
