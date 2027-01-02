//! The attitudes mod entry points, owned by design/TECHNICAL.md sections 1–3 and 7.
#![expect(unsafe_code, reason = "wit-bindgen generates component ABI exports")]
wit_bindgen::generate!({ path: "../wit", world: "attitudes", generate_all });

mod access;
mod history;
mod roles;
#[cfg(test)]
mod s622_fixture;
#[cfg(test)]
mod s626_fixture;
mod sharing;

use api::RoleFailureDetailed as RoleFailure;
use exports::mods::attitudes::{api, owner, sharing as sharing_api};
use mods::agent::sessions;
use mods::attitudes::changes;
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::{LazyLock, Mutex};
use watane::host::{
    caller as host_caller, followed_keys, followed_read, identity_sign, picked_folder, state,
};

// A missing authenticated caller cannot acquire a page or capability grant.
mod caller {
    pub fn identity() -> String {
        super::host_caller::identity().unwrap_or_default()
    }
    pub fn who() -> String {
        super::host_caller::who().unwrap_or_default()
    }
}

struct Mod;

type Data = Value;
const MAX_CLAIM_TTL_MS: u64 = 3_600_000;

struct RoleTurns {
    instance: String,
    live: BTreeSet<String>,
}

// Every role turn in a host instance dies with that instance. The key set is
// authoritative for role claims made by this instance; older stored claims
// have no live turn here, even if a clock-derived instance nonce repeats.
static ROLE_TURNS: LazyLock<Mutex<RoleTurns>> = LazyLock::new(|| {
    Mutex::new(RoleTurns {
        instance: format!(
            "{:x}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ),
        live: BTreeSet::new(),
    })
});

fn role_instance() -> Result<String, RoleFailure> {
    ROLE_TURNS
        .lock()
        .map(|turns| turns.instance.clone())
        .map_err(|_| RoleFailure::Failed)
}

struct LiveRoleTurn(String);

impl LiveRoleTurn {
    fn new(key: String) -> Result<Self, RoleFailure> {
        ROLE_TURNS
            .lock()
            .map_err(|_| RoleFailure::Failed)?
            .live
            .insert(key.clone());
        Ok(Self(key))
    }
}

impl Drop for LiveRoleTurn {
    fn drop(&mut self) {
        if let Ok(mut turns) = ROLE_TURNS.lock() {
            turns.live.remove(&self.0);
        }
    }
}

fn shared_meta(data: &Data, space: &str) -> Result<Data, String> {
    let meta = &data["shared_spaces"][space];
    if !meta.is_object() {
        return Err("not_shared".into());
    }
    Ok(meta.clone())
}

fn own_public_key() -> Result<String, String> {
    identity_sign::own_public_key().map_err(|error| match error {
        identity_sign::Error::NoIdentity | identity_sign::Error::NoApp => "no_identity".into(),
        identity_sign::Error::OwnHeadUnconfirmed => "own_head_unconfirmed".into(),
        identity_sign::Error::Compromised => "compromised".into(),
        _ => "sign_unavailable".into(),
    })
}

fn followed_list() -> Result<Vec<followed_keys::FollowedKey>, String> {
    followed_keys::list().map_err(|_| "followed_unavailable".into())
}

fn validate_proposed_members(
    proposed: &[String],
    followed: &[followed_keys::FollowedKey],
) -> Result<(), String> {
    for key in proposed {
        let entry = followed
            .iter()
            .find(|entry| &entry.key == key)
            .ok_or("member_not_followed")?;
        if entry.compromised {
            return Err("compromised".into());
        }
    }
    Ok(())
}

/// Uses the first followed entry for a key, as fetch and author checks do (TECHNICAL 8.4).
fn followed_compromised(key: &str, followed: &[followed_keys::FollowedKey]) -> bool {
    followed
        .iter()
        .find(|entry| entry.key == key)
        .is_some_and(|entry| entry.compromised)
}

/// Keeps only members whose followed key is not marked compromised (TECHNICAL 8.3).
fn safe_roster(members: &[String], followed: &[followed_keys::FollowedKey]) -> Vec<String> {
    members
        .iter()
        .filter(|key| !followed_compromised(key, followed))
        .cloned()
        .collect()
}

fn check_publish_roster(
    members: &[String],
    followed: &[followed_keys::FollowedKey],
) -> Result<(), String> {
    if members
        .iter()
        .any(|key| followed_compromised(key, followed))
    {
        return Err("compromised".into());
    }
    Ok(())
}

fn signed_reload_with(
    proposed: &[String],
    retained: &[String],
    load: &dyn Fn() -> Result<Data, String>,
    followed: &dyn Fn() -> Result<Vec<followed_keys::FollowedKey>, String>,
) -> Result<Data, String> {
    let latest = load()?;
    if !proposed.is_empty() || !retained.is_empty() {
        let current = followed()?;
        validate_proposed_members(proposed, &current).map_err(|error| {
            if matches!(error.as_str(), "member_not_followed" | "compromised") {
                "state_conflict".into()
            } else {
                error
            }
        })?;
        if retained
            .iter()
            .any(|key| followed_compromised(key, &current))
        {
            return Err("state_conflict".into());
        }
    }
    Ok(latest)
}

fn batch_key(space: &str, author: &str) -> String {
    format!("{}:{author}", keyed("attitudes-v2-batch:", space))
}

fn held_file(space: &str, author: &str) -> Result<Option<(sharing::Batch, Vec<u8>)>, String> {
    held_file_with(&host_get, space, author)
}

fn held_file_with(
    get: &StateReader<'_>,
    space: &str,
    author: &str,
) -> Result<Option<(sharing::Batch, Vec<u8>)>, String> {
    let Some(bytes) = get(&batch_key(space, author))? else {
        return Ok(None);
    };
    let file = sharing::decode_file(&bytes).map_err(str::to_string)?;
    let batch = sharing::decode_payload(&file.payload).map_err(str::to_string)?;
    Ok(Some((batch, bytes)))
}

async fn sign_batch(batch: &sharing::Batch) -> Result<Vec<u8>, String> {
    let payload = sharing::encode_payload(batch).map_err(str::to_string)?;
    let signed = identity_sign::sign(sharing::BATCH_PURPOSE.to_string(), payload.clone())
        .await
        .map_err(|error| -> String {
            match error {
                identity_sign::Error::Refused => "refused".into(),
                identity_sign::Error::NoIdentity | identity_sign::Error::NoApp => {
                    "no_identity".into()
                }
                identity_sign::Error::OwnHeadUnconfirmed => "own_head_unconfirmed".into(),
                identity_sign::Error::Compromised => "compromised".into(),
                _ => "sign_unavailable".into(),
            }
        })?;
    sharing::verify(&batch.author, &signed.asker, &payload, &signed.signature)
        .map_err(str::to_string)?;
    sharing::encode_file(&sharing::File {
        asker: signed.asker,
        signature: signed.signature,
        payload,
    })
    .map_err(str::to_string)
}

fn batch_path(space: &str) -> Result<String, String> {
    let suffix = space.strip_prefix("shared:").ok_or("not_shared")?;
    Ok(format!("attitudes/{suffix}.batch"))
}

fn publish_bytes(space: &str, bytes: &[u8]) -> bool {
    batch_path(space).is_ok_and(|path| picked_folder::write(&path, bytes).is_ok())
}

fn shared_readable(data: &Data, space: &str) -> Result<(), String> {
    shared_readable_for(data, space, &caller::identity())
}

fn shared_readable_for(data: &Data, space: &str, identity: &str) -> Result<(), String> {
    if identity == "page" {
        return Ok(());
    }
    let reads = access_list_or_empty(&data["approvals"][&identity][space]["reads"])?;
    if reads.is_empty() {
        return Err("not_granted".into());
    }
    Ok(())
}

/// A held batch may supply subjects only while its maker still counts in the space (8.5).
fn shared_maker_visible(meta: &Data, maker: &str) -> bool {
    (meta["convener"] == maker
        || meta["members"]
            .as_array()
            .is_some_and(|members| members.iter().any(|key| key == maker)))
        && meta["last_check"][maker]["state"] != "excluded"
}

fn seen_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |time| {
            u64::try_from(time.as_millis()).unwrap_or(u64::MAX)
        })
}

fn member_info(space: &str, meta: &Data) -> Result<sharing_api::SpaceInfo, String> {
    member_info_with(&host_get, space, meta)
}

fn member_info_with(
    get: &StateReader<'_>,
    space: &str,
    meta: &Data,
) -> Result<sharing_api::SpaceInfo, String> {
    let mut held = std::collections::BTreeMap::new();
    for key in
        std::iter::once(owned(meta, "convener")?).chain(access_list_or_empty(&meta["members"])?)
    {
        if let Some((batch, _)) = held_file_with(get, space, &key)? {
            held.insert(key, batch.seq);
        }
    }
    space_info(space, meta, &held)
}

/// A space's members as the page shows them (TECHNICAL 8.5, F-SHR-7): the convener first, each
/// with its held batch's `seq` (from `held`) and its last check's state, reason and `seen`. Pure,
/// so the rows are pinned by unit tests.
fn space_info(
    space: &str,
    meta: &Data,
    held: &std::collections::BTreeMap<String, u64>,
) -> Result<sharing_api::SpaceInfo, String> {
    let own = meta["own_key"].as_str().ok_or("corrupt_store")?;
    let convener = meta["convener"].as_str().ok_or("corrupt_store")?;
    let mut keys = vec![convener.to_string()];
    keys.extend(access_list_or_empty(&meta["members"])?);
    let mut members = Vec::new();
    for key in keys {
        let seq = held.get(&key).copied();
        let reason = meta["last_check"][&key]["reason"]
            .as_str()
            .map(str::to_string);
        let state = match (seq.is_some(), meta["last_check"][&key]["state"].as_str()) {
            (_, Some("excluded")) => sharing_api::MemberState::Excluded,
            (true, Some("silent")) => sharing_api::MemberState::Silent,
            (true, _) => sharing_api::MemberState::Shared,
            (false, _) => sharing_api::MemberState::Missing,
        };
        members.push(sharing_api::Member {
            key: key.clone(),
            convener: key == convener,
            this_home: key == own,
            state,
            seq,
            seen: meta["last_check"][&key]["seen"].as_u64(),
            reason,
        });
    }
    Ok(sharing_api::SpaceInfo {
        space: space.into(),
        title: meta["title"].as_str().ok_or("corrupt_store")?.into(),
        convener: convener.into(),
        asker: meta["asker"].as_str().map(str::to_string),
        joined: meta["joined"] == true,
        members,
    })
}

fn shared_subject_visible(
    access: &Data,
    identity: &str,
    space: &str,
    subject_kind: Option<&str>,
) -> bool {
    subject_kind.is_some_and(|kind| access::can_read(access, identity, space, kind))
}

fn shared_current(
    space: &str,
    kinds: &[String],
    subjects: Option<&[String]>,
) -> Result<Vec<api::Attitude>, String> {
    authorize(space, kinds, false)?;
    let data = load()?;
    let meta = shared_meta(&data, space)?;
    let mut keys = vec![owned(&meta, "convener")?];
    keys.extend(access_list_or_empty(&meta["members"])?);
    let mut batches = std::collections::BTreeMap::new();
    for key in keys {
        if meta["last_check"][&key]["state"] != "excluded"
            && let Some((batch, _)) = held_file(space, &key)?
        {
            batches.insert(key, batch);
        }
    }
    Ok(shared_rows(
        space,
        kinds,
        subjects,
        batches,
        &read_access()?,
        &caller::identity(),
    ))
}

/// The rows of a shared read: each held batch's attitudes of the asked kinds whose subject the
/// caller may read (TECHNICAL 8.5, 10). Pure, so its visibility filter is pinned by unit tests.
fn shared_rows(
    space: &str,
    kinds: &[String],
    subjects: Option<&[String]>,
    batches: std::collections::BTreeMap<String, sharing::Batch>,
    access: &Data,
    identity: &str,
) -> Vec<api::Attitude> {
    let mut subjects_by_id = std::collections::BTreeMap::new();
    for batch in batches.values() {
        for subject in &batch.subjects {
            subjects_by_id.insert(subject.id.clone(), subject.kind.clone());
        }
    }
    let mut out = Vec::new();
    for (key, batch) in batches {
        for (index, item) in batch.attitudes.iter().enumerate() {
            if !kinds.contains(&item.kind)
                || subjects.is_some_and(|selection| !selection.contains(&item.subject))
            {
                continue;
            }
            if !shared_subject_visible(
                access,
                identity,
                space,
                subjects_by_id.get(&item.subject).map(String::as_str),
            ) {
                continue;
            }
            out.push(api::Attitude {
                id: format!("{key}/{}/{}", batch.seq, index),
                space: space.into(),
                author: key.clone(),
                voice: item.voice.clone(),
                subject: item.subject.clone(),
                kind: item.kind.clone(),
                value: item.value.clone(),
                basis: if item.basis == 0 {
                    "opinion"
                } else {
                    "assessment"
                }
                .into(),
                prov: api::Provenance {
                    capability: item.capability.clone(),
                    space: space.into(),
                    source: item.source.clone(),
                },
                seq: batch.seq,
                state: "stated".into(),
            });
        }
    }
    out.sort_by(|a, b| {
        (&a.author, &a.voice, &a.subject, &a.kind).cmp(&(&b.author, &b.voice, &b.subject, &b.kind))
    });
    out
}

/// The local `self` attitudes of the asked kinds that differ from this member's newest batch,
/// on subjects the caller may read; an unresolvable subject is skipped (TECHNICAL 8.3, 10).
/// Pure, so its visibility filter is pinned by unit tests.
fn pending_rows(
    data: &Data,
    space: &str,
    kinds: &[String],
    previous: Option<&sharing::Batch>,
    access: &Data,
    identity: &str,
    subject_kind: &dyn Fn(&str) -> Option<String>,
) -> Result<Vec<api::Attitude>, String> {
    let mut found = std::collections::BTreeSet::new();
    let mut out = Vec::new();
    for entry in array(data, "logs")?.iter().rev() {
        if entry["space"] != space || entry["voice"] != "self" || entry["author"] != "self" {
            continue;
        }
        let kind = owned(entry, "kind")?;
        if !kinds.contains(&kind) {
            continue;
        }
        let subject = owned(entry, "subject")?;
        if !found.insert((subject.clone(), kind.clone())) {
            continue;
        }
        if !shared_subject_visible(access, identity, space, subject_kind(&subject).as_deref()) {
            continue;
        }
        let held = previous.and_then(|batch| {
            batch
                .attitudes
                .iter()
                .find(|item| item.subject == subject && item.kind == kind)
        });
        if entry["state"] == "stated"
            && held.is_none_or(|old| old.value != bytes(entry, "value").unwrap_or_default())
        {
            out.push(api_attitude(entry)?);
        }
    }
    Ok(out)
}

/// The most bytes a fetched batch file may have (TECHNICAL 8.4).
const MAX_FETCH_BYTES: usize = 66_000;

/// Whether refresh may ask watane for this member's file: only a followed key that is not
/// compromised and has a location (TECHNICAL 8.4). Every other member gets no request.
fn fetch_plan(key: &str, followed: &[followed_keys::FollowedKey]) -> Result<(), String> {
    let entry = followed
        .iter()
        .find(|entry| entry.key == key)
        .ok_or("not_followed")?;
    if entry.compromised {
        return Err("compromised".into());
    }
    if entry.location.is_none() {
        return Err("no_location".into());
    }
    Ok(())
}

/// Maps one `followed-read` answer to the file's bytes or the member's reason (TECHNICAL 8.4,
/// 8.5; watane host 6.14).
fn fetch_outcome(
    answer: Result<followed_read::Response, followed_read::Error>,
) -> Result<Vec<u8>, String> {
    let response = answer.map_err(|error| {
        match error {
            followed_read::Error::NotEligible => "not_eligible",
            followed_read::Error::NoApp | followed_read::Error::Unavailable => "unavailable",
            followed_read::Error::InvalidBase => "invalid_location",
            followed_read::Error::TooLarge => "too_large",
            followed_read::Error::InvalidPath
            | followed_read::Error::Timeout
            | followed_read::Error::Failed
            | followed_read::Error::Refused(_) => "unreachable",
        }
        .to_string()
    })?;
    match response.status {
        200 if response.body.len() > MAX_FETCH_BYTES => Err("too_large".into()),
        200 => Ok(response.body),
        404 | 410 => Err("not_found".into()),
        _ => Err("unreachable".into()),
    }
}

/// Reads a member's batch file beneath the base the person followed, then checks it (8.4).
async fn fetch_member(space: &str, key: &str, trust: &[(String, bool)]) -> Result<(), String> {
    let bytes = fetch_outcome(followed_read::get(key, &batch_path(space)?))?;
    ingest(space.into(), bytes, Some(key), trust)
        .await
        .map(|_| ())
}

fn exclusion_target<'a>(expected_author: Option<&'a str>, author: &'a str) -> &'a str {
    expected_author.unwrap_or(author)
}

fn blamed<'a>(expected_author: Option<&'a str>, author: &'a str, code: &str) -> Option<&'a str> {
    expected_author.or_else(|| matches!(code, "equivocation" | "compromised").then_some(author))
}

/// Records a failed check against the member it blames, if any (TECHNICAL 8.4): an unverified
/// offer blames nobody it names. Returns whether `data` changed. Pure but for `held`.
fn record_failure(
    data: &mut Data,
    space: &str,
    expected_author: Option<&str>,
    author: &str,
    code: &str,
    held: &dyn Fn(&str) -> Result<bool, String>,
) -> Result<bool, String> {
    let Some(target) = blamed(expected_author, author, code) else {
        return Ok(false);
    };
    let held = held(target)?;
    record_check(data, space, target, code, held);
    Ok(true)
}

fn record_check(data: &mut Data, space: &str, key: &str, code: &str, held: bool) {
    let prior = &data["shared_spaces"][space]["last_check"][key];
    if prior["state"] == "excluded" {
        return;
    }
    let seen = prior["seen"].clone();
    let state_name = if matches!(code, "equivocation" | "compromised") {
        "excluded"
    } else if held {
        "silent"
    } else {
        "missing"
    };
    data["shared_spaces"][space]["last_check"][key] =
        json!({"state":state_name,"reason":code,"seen":seen});
}

fn refresh_write_with(
    get: &StateReader<'_>,
    put: &StateWriter<'_>,
    space: &str,
    outcomes: &[(String, Result<(), String>)],
    readable: &dyn Fn(Data) -> Result<Data, String>,
) -> Result<Result<sharing_api::SpaceInfo, String>, String> {
    let mut data = readable(load_with(get)?)?;
    shared_meta(&data, space)?;
    let mut local_failure = false;
    let mut excluded_held_batch = false;
    for (key, outcome) in outcomes {
        if let Err(code) = outcome {
            // Exhausted local retries are a home failure, not a member's status.
            if code == "state_unavailable" {
                local_failure = true;
                continue;
            }
            let held = held_file_with(get, space, key)?.is_some();
            let was_excluded =
                data["shared_spaces"][space]["last_check"][key]["state"] == "excluded";
            record_check(&mut data, space, key, code, held);
            excluded_held_batch |= held
                && !was_excluded
                && data["shared_spaces"][space]["last_check"][key]["state"] == "excluded";
        }
    }
    if excluded_held_batch {
        bump_space(&mut data, space)?;
    }
    save_with(&data, put)?;
    if local_failure {
        return Ok(Err("state_unavailable".into()));
    }
    Ok(member_info_with(get, space, &shared_meta(&data, space)?))
}

async fn ingest(
    space: String,
    bytes: Vec<u8>,
    expected_author: Option<&str>,
    followed: &[(String, bool)],
) -> Result<String, String> {
    let write = || {
        ingest_write_with(
            &host_get,
            &|key, bytes| state::put(key, bytes).map_err(|_| "state_unavailable".into()),
            &space,
            &bytes,
            expected_author,
            followed,
        )
    };
    let outcome = retry_write_with(&write, &state::commit)?;
    match outcome {
        Ok(status) => {
            if status == "accepted" {
                let _ = changes::changed().await;
            }
            Ok(status)
        }
        Err(code) => {
            if matches!(code.as_str(), "equivocation" | "compromised") {
                let file = sharing::decode_file(&bytes).map_err(str::to_string)?;
                let candidate = sharing::decode_payload(&file.payload).map_err(str::to_string)?;
                let key = expected_author.unwrap_or(&candidate.author);
                let data = load()?;
                if data["shared_spaces"][&space]["last_check"][key]["state"] == "excluded"
                    && held_file_with(&host_get, &space, key)?.is_some()
                {
                    let _ = changes::changed().await;
                }
            }
            Err(code)
        }
    }
}

// Re-read both the space metadata and held batch on each conflict attempt.
fn ingest_write_with(
    get: &StateReader<'_>,
    put: &StateWriter<'_>,
    space: &str,
    bytes: &[u8],
    expected_author: Option<&str>,
    followed: &[(String, bool)],
) -> Result<Result<String, String>, String> {
    let mut data = load_with(get)?;
    let meta = shared_meta(&data, space)?;
    let file = sharing::decode_file(bytes).map_err(str::to_string)?;
    let candidate = sharing::decode_payload(&file.payload).map_err(str::to_string)?;
    let author = &candidate.author;
    let own = meta["own_key"].as_str().ok_or("corrupt_store")?;
    let mut members = access_list_or_empty(&meta["members"])?;
    let convener = owned(&meta, "convener")?;
    if !members.contains(&convener) {
        members.push(convener);
    }
    if meta["last_check"][exclusion_target(expected_author, author)]["state"] == "excluded" {
        return Err("excluded".into());
    }
    let prior = held_file_with(get, space, author)?;
    let held = prior
        .as_ref()
        .map(|(batch, file)| sharing::Held { batch, bytes: file });
    let known_asker = meta["asker"].as_str();
    let checked = match sharing::check_candidate(
        space,
        known_asker,
        own,
        expected_author,
        &members,
        followed,
        held,
        bytes,
    ) {
        Ok(batch) => batch,
        Err("unchanged") => {
            data["shared_spaces"][space]["last_check"][author]["state"] = json!("shared");
            data["shared_spaces"][space]["last_check"][author]["reason"] = json!(null);
            save_with(&data, put)?;
            return Ok(Ok("unchanged".into()));
        }
        Err(code) => {
            let target = exclusion_target(expected_author, author);
            let was_excluded =
                data["shared_spaces"][space]["last_check"][target]["state"] == "excluded";
            if record_failure(&mut data, space, expected_author, author, code, &|key| {
                Ok(held_file_with(get, space, key)?.is_some())
            })? {
                if !was_excluded
                    && data["shared_spaces"][space]["last_check"][target]["state"] == "excluded"
                    && held_file_with(get, space, target)?.is_some()
                {
                    bump_space(&mut data, space)?;
                }
                save_with(&data, put)?;
            }
            return Ok(Err(code.into()));
        }
    };
    if author == meta["convener"].as_str().ok_or("corrupt_store")? {
        let (title, roster) = checked.roster.as_ref().ok_or("form")?;
        data["shared_spaces"][space]["title"] = json!(title);
        data["shared_spaces"][space]["members"] = json!(roster);
        data["shared_spaces"][space]["asker"] = json!(file.asker);
        if roster.contains(&own.to_string()) {
            data["shared_spaces"][space]["joined"] = json!(true);
        }
    }
    put(&batch_key(space, author), bytes)?;
    data["shared_spaces"][space]["last_check"][author] =
        json!({"state":"shared","reason":null,"seen":seen_ms()});
    // Held member batches change C1 reads even when the local attitude shard is unchanged.
    bump_space(&mut data, space)?;
    save_with(&data, put)?;
    Ok(Ok("accepted".into()))
}

fn host_get(key: &str) -> Result<Option<Vec<u8>>, String> {
    state::get(key).map_err(|_| "state_unavailable".into())
}

fn load() -> Result<Data, String> {
    load_with(&host_get)
}

// Keep every subject and space host key at most 1024 bytes, including its
// h:/d: tag. Long names carry a fixed-size digest and a readable prefix.
fn keyed(prefix: &str, value: &str) -> String {
    let encoded: String = value.bytes().map(|byte| format!("{byte:02x}")).collect();
    if prefix.len() + 2 + encoded.len() <= 1024 {
        return format!("{prefix}h:{encoded}");
    }
    // Two independent FNV-1a streams make a 128-bit suffix. The prefix also
    // distinguishes names with different beginnings.
    let mut first = 0xcbf29ce484222325_u64;
    let mut second = 0x84222325cbf29ce4_u64;
    for byte in value.bytes() {
        first = (first ^ u64::from(byte)).wrapping_mul(0x100000001b3);
        second = (second ^ u64::from(byte)).wrapping_mul(0x100000001b3);
    }
    format!("{prefix}d:{}{first:016x}{second:016x}", &encoded[..480])
}

fn decode_state(bytes: &[u8]) -> Result<Data, String> {
    serde_json::from_slice(bytes).map_err(|_| "corrupt_store".into())
}

fn space_metadata(data: &Data, space: &str) -> Data {
    let mut enabled = serde_json::Map::new();
    if let Some(identities) = data["role_enabled"].as_object() {
        for (identity, spaces) in identities {
            if let Some(roles) = spaces.get(space) {
                enabled.insert(identity.clone(), roles.clone());
            }
        }
    }
    json!({"role_enabled":enabled,"demo":data["demo_spaces"][space],
        "shared":data["shared_spaces"][space]})
}

fn merge_space_metadata(data: &mut Data, space: &str, meta: &Data) {
    if let Some(enabled) = meta["role_enabled"].as_object() {
        for (identity, roles) in enabled {
            data["role_enabled"][identity][space] = roles.clone();
        }
    }
    if !meta["demo"].is_null() {
        data["demo_spaces"][space] = meta["demo"].clone();
    }
    if !meta["shared"].is_null() {
        data["shared_spaces"][space] = meta["shared"].clone();
    }
}

fn metadata_spaces(data: &Data) -> BTreeSet<String> {
    let mut spaces = BTreeSet::new();
    for field in ["demo_spaces", "shared_spaces"] {
        if let Some(entries) = data[field].as_object() {
            spaces.extend(entries.keys().cloned());
        }
    }
    if let Some(identities) = data["role_enabled"].as_object() {
        for entries in identities.values() {
            if let Some(entries) = entries.as_object() {
                spaces.extend(entries.keys().cloned());
            }
        }
    }
    spaces
}

type StateReader<'a> = dyn Fn(&str) -> Result<Option<Vec<u8>>, String> + 'a;
type StateWriter<'a> = dyn Fn(&str, &[u8]) -> Result<(), String> + 'a;

fn stage_encoded(encoded: Vec<(String, Vec<u8>)>, put: &StateWriter<'_>) -> Result<(), String> {
    if encoded
        .iter()
        .any(|(_, bytes)| bytes.len() > 4 * 1024 * 1024)
    {
        return Err("state_unavailable".into());
    }
    for (key, bytes) in encoded {
        put(&key, &bytes)?;
    }
    Ok(())
}

fn checked_layout(access: &Data, index: &Data) -> Result<bool, String> {
    match (
        access["grant_keys"].is_array(),
        index["meta_keys"].is_array(),
    ) {
        (true, true) => Ok(true),
        (false, false) => Ok(false),
        _ => Err("corrupt_store".into()),
    }
}

fn load_with(get: &StateReader<'_>) -> Result<Data, String> {
    if let (Some(access), Some(index)) = (get("attitudes-v2-access")?, get("attitudes-v2-index")?) {
        let mut data = decode_state(&access)?;
        let index = decode_state(&index)?;
        let new_layout = checked_layout(&data, &index)?;
        if let Some(identities) = data["grant_keys"].as_array().cloned() {
            data["approvals"] = json!({});
            for identity in &identities {
                let identity = identity.as_str().ok_or("corrupt_store")?;
                let bytes =
                    get(&keyed("attitudes-v2-grants:", identity))?.ok_or("corrupt_store")?;
                data["approvals"][identity] = decode_state(&bytes)?;
            }
        }
        if new_layout && let Some(spaces) = index["meta_keys"].as_array() {
            let spaces: Vec<String> = spaces
                .iter()
                .map(|space| {
                    space
                        .as_str()
                        .map(str::to_string)
                        .ok_or("corrupt_store".into())
                })
                .collect::<Result<_, String>>()?;
            for space in spaces {
                let bytes = get(&keyed("attitudes-v2-meta:", &space))?.ok_or("corrupt_store")?;
                merge_space_metadata(&mut data, &space, &decode_state(&bytes)?);
            }
        }
        data["space_keys"] = index["space_keys"].clone();
        data["space_revisions"] = index["space_revisions"].clone();
        data["marker_epoch"] = index["marker_epoch"].clone();
        data["meta_keys"] = index["meta_keys"].clone();
        let spaces: Vec<String> = data["space_keys"]
            .as_array()
            .ok_or("corrupt_store")?
            .iter()
            .map(|value| {
                value
                    .as_str()
                    .map(str::to_string)
                    .ok_or("corrupt_store".into())
            })
            .collect::<Result<_, String>>()?;
        for space in spaces {
            if let Some(bytes) = get(&keyed("attitudes-v2-space:", &space))? {
                let shard = decode_state(&bytes)?;
                for field in ["subjects", "logs", "claims"] {
                    array_mut(&mut data, field)?.extend(array(&shard, field)?.iter().cloned());
                }
            }
        }
        return Ok(data);
    }
    match get("attitudes-v1")? {
        None => Ok(
            json!({"next": 1, "subjects": [], "logs": [], "claims": [], "declarations": {}, "approvals": {}}),
        ),
        Some(bytes) => decode_state(&bytes),
    }
}

fn decoded_access_with_identity(
    bytes: &[u8],
    get: &StateReader<'_>,
    identity: &str,
) -> Result<Data, String> {
    let mut data = decode_state(bytes)?;
    let index = decode_state(&get("attitudes-v2-index")?.ok_or("corrupt_store")?)?;
    if checked_layout(&data, &index)? {
        let keys = data["grant_keys"].as_array().ok_or("corrupt_store")?;
        let listed = keys.iter().any(|entry| entry == identity);
        data["approvals"] = json!({});
        if listed {
            let bytes = get(&keyed("attitudes-v2-grants:", identity))?.ok_or("corrupt_store")?;
            data["approvals"][identity] = decode_state(&bytes)?;
        }
    }
    data["space_keys"] = index["space_keys"].clone();
    data["space_revisions"] = index["space_revisions"].clone();
    data["marker_epoch"] = index["marker_epoch"].clone();
    data["meta_keys"] = index["meta_keys"].clone();
    Ok(data)
}

fn read_access_with_identity(get: &StateReader<'_>, identity: &str) -> Result<Data, String> {
    match get("attitudes-v2-access")? {
        Some(bytes) => decoded_access_with_identity(&bytes, get, identity),
        None => load_with(get), // pre-slice homes use v1 until their first write
    }
}

fn include_identity_grants(
    data: &mut Data,
    get: &StateReader<'_>,
    identity: &str,
) -> Result<(), String> {
    if data["grant_keys"].is_array() {
        let grants = read_access_with_identity(get, identity)?;
        data["approvals"][identity] = grants["approvals"][identity].clone();
    }
    Ok(())
}

fn read_access() -> Result<Data, String> {
    read_access_with_identity(&host_get, &caller::identity())
}

fn read_subject_with(get: &StateReader<'_>, id: &str) -> Result<Option<Data>, String> {
    if let Some(bytes) = get(&keyed("attitudes-v2-subject:", id))? {
        let subject = decode_state(&bytes)?;
        return if subject["id"] == id {
            Ok(Some(subject))
        } else {
            Err("corrupt_store".into())
        };
    }
    if get("attitudes-v2-access")?.is_some() {
        return Ok(None);
    }
    Ok(array(&load_with(get)?, "subjects")?
        .iter()
        .find(|s| s["id"] == id)
        .cloned())
}

fn read_subject(id: &str) -> Result<Option<Data>, String> {
    read_subject_with(&host_get, id)
}

fn include_space_metadata(
    data: &mut Data,
    get: &StateReader<'_>,
    space: &str,
) -> Result<(), String> {
    if data["grant_keys"].is_array()
        && data["meta_keys"]
            .as_array()
            .is_some_and(|spaces| spaces.iter().any(|entry| entry == space))
    {
        let bytes = get(&keyed("attitudes-v2-meta:", space))?.ok_or("corrupt_store")?;
        merge_space_metadata(data, space, &decode_state(&bytes)?);
    }
    Ok(())
}

fn read_space_checked_with(
    get: &StateReader<'_>,
    space: &str,
    identity: &str,
    kinds: &[String],
    write: bool,
    role: Option<&str>,
) -> Result<Data, String> {
    let mut data = read_access_with_identity(get, identity)?;
    if let Some(name) = role {
        include_space_metadata(&mut data, get, space)?;
        roles::enabled(&data, identity, space, name)?;
    }
    access::require(&data, identity, space, kinds, write)?;
    if !data["space_keys"].is_array() {
        for field in ["subjects", "logs", "claims"] {
            array_mut(&mut data, field)?.retain(|entry| entry["space"] == space);
        }
        return Ok(data);
    }
    let shard = get(&keyed("attitudes-v2-space:", space))?;
    if let Some(bytes) = shard {
        let shard = decode_state(&bytes)?;
        for field in ["subjects", "logs", "claims"] {
            data[field] = shard[field].clone();
        }
    } else {
        for field in ["subjects", "logs", "claims"] {
            data[field] = json!([]);
        }
    }
    if role.is_none() {
        include_space_metadata(&mut data, get, space)?;
    }
    array_mut(&mut data, "subjects")?.retain(|subject| subject["space"] == space);
    array_mut(&mut data, "logs")?.retain(|entry| entry["space"] == space);
    array_mut(&mut data, "claims")?.retain(|claim| claim["space"] == space);
    Ok(data)
}

fn read_space_with(get: &StateReader<'_>, space: &str, identity: &str) -> Result<Data, String> {
    read_space_checked_with(get, space, identity, &[], false, None)
}

fn read_space(space: &str) -> Result<Data, String> {
    read_space_with(&host_get, space, &caller::identity())
}

fn require_role_grants(
    data: &Data,
    identity: &str,
    space: &str,
    role: &Data,
) -> Result<(), String> {
    access::require(
        data,
        identity,
        space,
        &[owned(role, "worklist")?, owned(role, "item_kind")?],
        false,
    )?;
    access::require(
        data,
        identity,
        space,
        &[owned(role, "worklist")?, owned(role, "output_kind")?],
        true,
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "C1 role attribution and log fields"
)]
fn role_attitude_with_label(
    data: &mut Data,
    space: &str,
    identity: &str,
    name: &str,
    item: &str,
    role: &Data,
    value: Vec<u8>,
    source: &str,
    label: Option<&str>,
) -> Result<String, String> {
    let kind = str_field(role, "output_kind")?.to_string();
    let basis = str_field(role, "basis")?.to_string();
    let mode = str_field(role, "mode")?;
    if space.starts_with("shared:") && mode == "stated" {
        return Err("agent_voice_not_shared".into());
    }
    require_role_grants(data, identity, space, role)?;
    if subject_kind(data, space, item)? != str_field(role, "item_kind")? {
        return Err("subject_missing".into());
    }
    if value.len() > 4096 {
        return Err("value_too_large".into());
    }
    let seq = next(data)?;
    let id = format!("a:{seq}");
    let mut voice = format!("agent:{identity}/{name}/{}", str_field(role, "profile")?);
    if let Some(label) = label {
        voice.push_str("/judge/");
        voice.push_str(label);
    }
    array_mut(data, "logs")?.push(json!({"id":id,"space":space,"author":"self","voice":voice,
        "subject":item,"kind":kind,"value":value,"basis":basis,
        "prov":{"capability":identity,"space":space,"source":source},"seq":seq,"state":mode,
        "drafted_at": if mode == "draft" { now_ms().ok() } else { None }}));
    Ok(id)
}

#[expect(
    clippy::too_many_arguments,
    reason = "C1 role statement fields and store"
)]
fn role_attitude(
    data: &mut Data,
    space: &str,
    identity: &str,
    name: &str,
    item: &str,
    role: &Data,
    value: Vec<u8>,
    source: &str,
) -> Result<String, String> {
    role_attitude_with_label(data, space, identity, name, item, role, value, source, None)
}

/// A verdict relayed from another capability, stated in the caller's own
/// enabled role voice with the relay's request id in provenance (TECHNICAL 7).
fn relay(
    data: &mut Data,
    identity: &str,
    space: &str,
    name: &str,
    item: &str,
    value: Vec<u8>,
    request: &str,
) -> Result<String, String> {
    if request.is_empty()
        || request.len() > 256
        || request
            .chars()
            .any(|ch| ch.is_control() || access::format_character(ch))
    {
        return Err("invalid_request".into());
    }
    let role = roles::enabled(data, identity, space, name)?.clone();
    role_attitude(
        data,
        space,
        identity,
        name,
        item,
        &role,
        value,
        &format!("relay:{request}"),
    )
}

/// A checked relay with a caller-provided judge label in its role voice (TECHNICAL 5).
#[expect(clippy::too_many_arguments, reason = "C1 labelled relay fields")]
fn relay_labelled(
    data: &mut Data,
    identity: &str,
    space: &str,
    name: &str,
    item: &str,
    value: Vec<u8>,
    request: &str,
    label: &str,
) -> Result<String, String> {
    if label.is_empty()
        || label.len() > 64
        || !label.as_bytes()[0].is_ascii_alphanumeric()
        || !label
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    {
        return Err("invalid_judge_label".into());
    }
    if request.is_empty()
        || request.len() > 256
        || request
            .chars()
            .any(|ch| ch.is_control() || access::format_character(ch))
    {
        return Err("invalid_request".into());
    }
    let role = roles::enabled(data, identity, space, name)?.clone();
    role_attitude_with_label(
        data,
        space,
        identity,
        name,
        item,
        &role,
        value,
        &format!("relay:{request}"),
        Some(label),
    )
}

/// A capability can seed its own item only while the space has no live log.
fn capability_replay(
    data: &mut Data,
    identity: &str,
    space: &str,
    name: &str,
    item: &str,
    value: Vec<u8>,
) -> Result<String, String> {
    let role = roles::enabled(data, identity, space, name)?.clone();
    require_role_grants(data, identity, space, &role)?;
    if array(data, "logs")?
        .iter()
        .any(|entry| entry["space"] == space && !recorded_role_attitude(entry))
    {
        return Err("live_attitudes_present".into());
    }
    let subject = array(data, "subjects")?
        .iter()
        .find(|subject| subject["id"] == item && subject["space"] == space)
        .ok_or("subject_missing")?;
    if subject["origin"]["capability"] != identity {
        return Err("item_not_owned".into());
    }
    role_attitude(data, space, identity, name, item, &role, value, "recorded")
}

fn recorded_role_attitude(entry: &Data) -> bool {
    let Some(identity) = entry["prov"]["capability"].as_str() else {
        return false;
    };
    entry["prov"]["source"] == "recorded"
        && entry["voice"].as_str().is_some_and(|voice| {
            voice
                .strip_prefix(&format!("agent:{identity}/"))
                .is_some_and(|rest| !rest.starts_with("for:"))
        })
}

fn shards(data: &Data) -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut out = vec![(
        "attitudes-v1".to_string(),
        serde_json::to_vec(data).map_err(|_| "encode_error")?,
    )];
    let mut access = data.clone();
    access["subjects"] = json!([]);
    access["logs"] = json!([]);
    access["claims"] = json!([]);
    access
        .as_object_mut()
        .ok_or("corrupt_store")?
        .remove("approvals");
    for field in ["role_enabled", "demo_spaces", "shared_spaces"] {
        access.as_object_mut().ok_or("corrupt_store")?.remove(field);
    }
    let grants = data["approvals"].as_object().ok_or("corrupt_store")?;
    access["grant_keys"] = json!(grants.keys().collect::<Vec<_>>());
    for (identity, approvals) in grants {
        out.push((
            keyed("attitudes-v2-grants:", identity),
            serde_json::to_vec(approvals).map_err(|_| "encode_error")?,
        ));
    }
    // Host state has no delete. Clear every removed identity's prior key so
    // later declarations cannot inherit approvals from a leftover value.
    for identity in data["grant_keys"].as_array().into_iter().flatten() {
        let identity = identity.as_str().ok_or("corrupt_store")?;
        if !grants.contains_key(identity) {
            out.push((keyed("attitudes-v2-grants:", identity), b"{}".to_vec()));
        }
    }
    access
        .as_object_mut()
        .ok_or("corrupt_store")?
        .remove("space_keys");
    access
        .as_object_mut()
        .ok_or("corrupt_store")?
        .remove("space_revisions");
    access
        .as_object_mut()
        .ok_or("corrupt_store")?
        .remove("marker_epoch");
    access
        .as_object_mut()
        .ok_or("corrupt_store")?
        .remove("meta_keys");
    let mut spaces: std::collections::BTreeMap<String, Data> = std::collections::BTreeMap::new();
    for subject in array(data, "subjects")? {
        let id = str_field(subject, "id")?;
        let space = str_field(subject, "space")?;
        out.push((
            keyed("attitudes-v2-subject:", id),
            serde_json::to_vec(subject).map_err(|_| "encode_error")?,
        ));
        spaces
            .entry(space.to_string())
            .or_insert_with(|| json!({"subjects":[], "logs":[], "claims":[]}))["subjects"]
            .as_array_mut()
            .ok_or("corrupt_store")?
            .push(subject.clone());
    }
    for field in ["logs", "claims"] {
        for entry in array(data, field)? {
            let space = str_field(entry, "space")?;
            spaces
                .entry(space.to_string())
                .or_insert_with(|| json!({"subjects":[], "logs":[], "claims":[]}))[field]
                .as_array_mut()
                .ok_or("corrupt_store")?
                .push(entry.clone());
        }
    }
    let meta_keys = metadata_spaces(data);
    for space in &meta_keys {
        out.push((
            keyed("attitudes-v2-meta:", space),
            serde_json::to_vec(&space_metadata(data, space)).map_err(|_| "encode_error")?,
        ));
    }
    for space in data["meta_keys"].as_array().into_iter().flatten() {
        let space = space.as_str().ok_or("corrupt_store")?;
        if !meta_keys.contains(space) {
            out.push((
                keyed("attitudes-v2-meta:", space),
                serde_json::to_vec(&json!({"role_enabled":{},"demo":null,"shared":null}))
                    .map_err(|_| "encode_error")?,
            ));
        }
    }
    let index = json!({"space_keys": spaces.keys().collect::<Vec<_>>(), "space_revisions": data["space_revisions"], "marker_epoch": data["marker_epoch"], "meta_keys":meta_keys});
    out.push((
        "attitudes-v2-index".to_string(),
        serde_json::to_vec(&index).map_err(|_| "encode_error")?,
    ));
    out.push((
        "attitudes-v2-access".to_string(),
        serde_json::to_vec(&access).map_err(|_| "encode_error")?,
    ));
    for (space, shard) in spaces {
        out.push((
            keyed("attitudes-v2-space:", &space),
            serde_json::to_vec(&shard).map_err(|_| "encode_error")?,
        ));
    }
    let mut keys = std::collections::BTreeSet::new();
    if out.iter().any(|(key, _)| !keys.insert(key)) {
        return Err("state_key_collision".into());
    }
    Ok(out)
}

fn save_with(data: &Data, put: &StateWriter<'_>) -> Result<(), String> {
    let mut updated = data.clone();
    let index_present = if cfg!(target_arch = "wasm32") && !cfg!(test) {
        host_get("attitudes-v2-index")?.is_some()
    } else {
        data["space_keys"].is_array()
    };
    refresh_marker_epoch(&mut updated, index_present);
    let mut spaces = BTreeSet::new();
    for field in ["subjects", "logs", "claims"] {
        for entry in array(data, field)? {
            spaces.insert(owned(entry, "space")?);
        }
    }
    let proposed_shards: std::collections::BTreeMap<_, _> = shards(data)?.into_iter().collect();
    let legacy_shards: Option<std::collections::BTreeMap<String, Vec<u8>>> =
        if cfg!(target_arch = "wasm32") && !cfg!(test) && !index_present {
            host_get("attitudes-v1")?
                .map(|bytes| Ok::<_, String>(shards(&decode_state(&bytes)?)?.into_iter().collect()))
                .transpose()?
        } else {
            None
        };
    for space in spaces {
        // The global save path is used by grant, sharing and role operations.
        // Only a changed space advances its subscriber revision. In the native
        // unit harness the host import is unavailable, so those tests use the
        // conservative fallback; on the real host this reads the transaction
        // snapshot before any attitude key is staged.
        if cfg!(target_arch = "wasm32") && !cfg!(test) {
            let key = keyed("attitudes-v2-space:", &space);
            let previous = host_get(&key)?;
            if same_space_shard(
                previous.as_ref(),
                legacy_shards.as_ref(),
                &proposed_shards,
                &key,
            ) {
                continue;
            }
        }
        bump_space(&mut updated, &space)?;
    }
    let encoded = shards(&updated)?;
    // The host voids the whole call on a size refusal. A previously
    // committed role claim then remains stored until a later claim
    // write prunes it. Its dead turn stops blocking a taker at once; otherwise
    // its TTL bounds how long it blocks. Reject before staging any key.
    stage_encoded(encoded, put)
}

#[cfg(target_arch = "wasm32")]
fn new_marker_epoch() -> String {
    // Both words come from the host's secure WASI source. A new index gets a
    // fresh draw, even when it is rebuilt in the same clock tick.
    let first = wasi::random::random::get_random_u64();
    let second = wasi::random::random::get_random_u64();
    format!("{first:016x}{second:016x}")
}

#[cfg(all(test, target_arch = "wasm32"))]
#[test]
fn s608_ac1_epoch_is_128_random_bits() {
    let first = new_marker_epoch();
    let second = new_marker_epoch();
    for epoch in [&first, &second] {
        assert_eq!(epoch.len(), 32, "{epoch}");
        assert!(
            epoch
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
            "{epoch}"
        );
        assert_ne!(
            epoch[..16],
            epoch[16..],
            "both words must be drawn: {epoch}"
        );
    }
    assert_ne!(first, second);
}

#[cfg(not(target_arch = "wasm32"))]
fn new_marker_epoch() -> String {
    // Native builds are only unit tests; never ship this predictable counter as a host epoch.
    use std::sync::atomic::{AtomicU64, Ordering};
    static TEST_EPOCH: AtomicU64 = AtomicU64::new(0);
    format!("test-{:016x}", TEST_EPOCH.fetch_add(1, Ordering::Relaxed))
}

fn refresh_marker_epoch(data: &mut Data, index_present: bool) {
    if !index_present || data["marker_epoch"].is_null() {
        data["marker_epoch"] = json!(new_marker_epoch());
    }
}

fn same_space_shard(
    previous: Option<&Vec<u8>>,
    legacy: Option<&std::collections::BTreeMap<String, Vec<u8>>>,
    proposed: &std::collections::BTreeMap<String, Vec<u8>>,
    key: &str,
) -> bool {
    previous.or_else(|| legacy.and_then(|shards| shards.get(key))) == proposed.get(key)
}

fn bump_space(data: &mut Data, space: &str) -> Result<(), String> {
    let previous = data["space_revisions"][space].as_u64().unwrap_or(0);
    data["space_revisions"][space] = json!(previous.checked_add(1).ok_or("id_exhausted")?);
    Ok(())
}

fn save_space_with(data: &Data, space: &str, put: &StateWriter<'_>) -> Result<(), String> {
    save_space_with_subjects(data, space, put, true)
}

fn save_space_with_subjects(
    data: &Data,
    space: &str,
    put: &StateWriter<'_>,
    stage_subjects: bool,
) -> Result<(), String> {
    let mut access = data.clone();
    for field in ["subjects", "logs", "claims"] {
        access[field] = json!([]);
    }
    access
        .as_object_mut()
        .ok_or("corrupt_store")?
        .remove("approvals");
    for field in ["role_enabled", "demo_spaces", "shared_spaces"] {
        access.as_object_mut().ok_or("corrupt_store")?.remove(field);
    }
    let mut spaces: BTreeSet<String> = data["space_keys"]
        .as_array()
        .ok_or("corrupt_store")?
        .iter()
        .map(|value| {
            value
                .as_str()
                .map(str::to_string)
                .ok_or("corrupt_store".into())
        })
        .collect::<Result<_, String>>()?;
    spaces.insert(space.to_string());
    access
        .as_object_mut()
        .ok_or("corrupt_store")?
        .remove("space_keys");
    access
        .as_object_mut()
        .ok_or("corrupt_store")?
        .remove("space_revisions");
    access
        .as_object_mut()
        .ok_or("corrupt_store")?
        .remove("marker_epoch");
    access
        .as_object_mut()
        .ok_or("corrupt_store")?
        .remove("meta_keys");
    let mut meta_keys: BTreeSet<String> = data["meta_keys"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|value| {
            value
                .as_str()
                .map(str::to_string)
                .ok_or("corrupt_store".into())
        })
        .collect::<Result<_, String>>()?;
    if metadata_spaces(data).contains(space) {
        meta_keys.insert(space.to_string());
    }
    let mut index = json!({"space_keys": spaces, "space_revisions": data["space_revisions"], "marker_epoch": data["marker_epoch"], "meta_keys":meta_keys});
    bump_space(&mut index, space)?;
    let shard = json!({"subjects":data["subjects"],"logs":data["logs"],"claims":data["claims"]});
    let mut encoded = vec![
        (
            "attitudes-v2-access".to_string(),
            serde_json::to_vec(&access).map_err(|_| "encode_error")?,
        ),
        (
            "attitudes-v2-index".to_string(),
            serde_json::to_vec(&index).map_err(|_| "encode_error")?,
        ),
        (
            keyed("attitudes-v2-space:", space),
            serde_json::to_vec(&shard).map_err(|_| "encode_error")?,
        ),
    ];
    if meta_keys.contains(space) {
        encoded.push((
            keyed("attitudes-v2-meta:", space),
            serde_json::to_vec(&space_metadata(data, space)).map_err(|_| "encode_error")?,
        ));
    }
    // A local write does not change approvals. Every writer stages the access
    // key, so a concurrent withdrawal conflicts and retries the grant check.
    if stage_subjects {
        for subject in array(data, "subjects")? {
            encoded.push((
                keyed("attitudes-v2-subject:", str_field(subject, "id")?),
                serde_json::to_vec(subject).map_err(|_| "encode_error")?,
            ));
        }
    }
    let mut keys = BTreeSet::new();
    if encoded.iter().any(|(key, _)| !keys.insert(key))
        || spaces
            .iter()
            .map(|name| keyed("attitudes-v2-space:", name))
            .collect::<BTreeSet<_>>()
            .len()
            != spaces.len()
    {
        return Err("state_key_collision".into());
    }
    if stage_subjects && cfg!(target_arch = "wasm32") && !cfg!(test) {
        check_existing_subject_keys(data, &host_get)?;
    }
    stage_encoded(encoded, put)
}

fn check_existing_subject_keys(data: &Data, get: &StateReader<'_>) -> Result<(), String> {
    for subject in array(data, "subjects")? {
        let key = keyed("attitudes-v2-subject:", str_field(subject, "id")?);
        if let Some(bytes) = get(&key)? {
            let existing = decode_state(&bytes)?;
            if existing["id"] != subject["id"] || existing["space"] != subject["space"] {
                return Err("state_key_collision".into());
            }
        }
    }
    Ok(())
}

fn read_write_space_with(
    get: &StateReader<'_>,
    space: &str,
    identity: &str,
) -> Result<Data, String> {
    read_write_space_checked_with(get, space, identity, &[], false, None)
}

fn read_write_role_space_with(
    get: &StateReader<'_>,
    space: &str,
    identity: &str,
    name: &str,
) -> Result<Data, String> {
    read_write_space_checked_with(get, space, identity, &[], false, Some(name))
}

fn read_write_space_checked_with(
    get: &StateReader<'_>,
    space: &str,
    identity: &str,
    kinds: &[String],
    write: bool,
    role: Option<&str>,
) -> Result<Data, String> {
    let data = read_space_checked_with(get, space, identity, kinds, write, role)?;
    if data["grant_keys"].is_array() {
        return Ok(data);
    }
    // Earlier v2 homes still keep every approval in the shared key. Migrate
    // the whole home so a local save cannot discard other identities' grants.
    load_with(get)
}

fn save_write_space_with(data: &Data, space: &str, put: &StateWriter<'_>) -> Result<(), String> {
    if data["space_keys"].is_array() && data["grant_keys"].is_array() {
        save_space_with(data, space, put)
    } else {
        save_with(data, put)
    }
}

fn save_statement_space_with(
    data: &Data,
    space: &str,
    put: &StateWriter<'_>,
) -> Result<(), String> {
    if data["space_keys"].is_array() && data["grant_keys"].is_array() {
        // A statement changes no subject. Preserve subject shards without
        // rereading or restaging each one in this transaction.
        save_space_with_subjects(data, space, put, false)
    } else {
        save_with(data, put)
    }
}

fn readable_revisions(data: &Data, identity: &str) -> Result<Data, String> {
    let mut visible = serde_json::Map::new();
    if identity == "page" {
        for space in data["space_keys"].as_array().into_iter().flatten() {
            let space = space.as_str().ok_or("corrupt_store")?;
            visible.insert(space.to_string(), json!({"revision": data["space_revisions"][space].as_u64().unwrap_or(0), "reads": ["page"]}));
        }
    } else if let Some(approvals) = data["approvals"][identity].as_object() {
        let declared = data["declarations"][identity]["reads"].as_array();
        for (space, grant) in approvals {
            let mut reads: Vec<String> = grant["reads"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .filter(|kind| {
                    declared.is_some_and(|kinds| kinds.iter().any(|entry| entry == kind))
                })
                .map(str::to_string)
                .collect();
            reads.sort();
            reads.dedup();
            if !reads.is_empty() {
                visible.insert(space.clone(), json!({"revision": data["space_revisions"][space].as_u64().unwrap_or(0), "reads": reads}));
            }
        }
    }
    Ok(Value::Object(visible))
}

fn changed_spaces_from(
    data: &Data,
    identity: &str,
    marker: Option<&str>,
) -> Result<api::ChangeSet, String> {
    let visible = readable_revisions(data, identity)?;
    let has_visible_revision = visible.as_object().is_some_and(|spaces| {
        spaces
            .values()
            .any(|entry| entry["revision"].as_u64().unwrap_or(0) > 0)
    });
    let current = if !has_visible_revision {
        json!({"version":1,"spaces":visible})
    } else {
        json!({"version":1,"epoch":data["marker_epoch"],"spaces":visible})
    };
    let encoded = serde_json::to_string(&current).map_err(|_| "encode_error")?;
    let old = marker.and_then(|marker| serde_json::from_str::<Data>(marker).ok());
    let known = old.as_ref().is_some_and(|old| {
        old["version"] == 1
            && old.get("epoch") == current.get("epoch")
            && old["spaces"].as_object().is_some_and(|entries| {
                entries.len() == visible.as_object().map_or(0, serde_json::Map::len)
                    && entries.iter().all(|(space, old_entry)| {
                        let new_entry = &visible[space];
                        let old_rev = old_entry["revision"].as_u64();
                        let new_rev = new_entry["revision"].as_u64();
                        old_entry["reads"] == new_entry["reads"]
                            && old_rev.zip(new_rev).is_some_and(|(old_rev, new_rev)| {
                                old_rev <= new_rev && new_rev - old_rev <= 256
                            })
                    })
            })
    });
    let reread_all = !known;
    let spaces = visible
        .as_object()
        .ok_or("corrupt_store")?
        .iter()
        .filter(|(space, new_entry)| {
            reread_all
                || old
                    .as_ref()
                    .is_some_and(|old| old["spaces"][space]["revision"] != new_entry["revision"])
        })
        .map(|(space, _)| space.clone())
        .collect();
    Ok(api::ChangeSet {
        marker: encoded,
        spaces,
        reread_all,
    })
}

// End the pre-prompt snapshot and reload before staging signed state. A
// conflict on the final commit is returned before the caller publishes.
#[expect(
    clippy::too_many_arguments,
    reason = "signed state and injected host seams"
)]
fn commit_signed_batch_with(
    base: &Data,
    signed: &Data,
    key: &str,
    bytes: &[u8],
    proposed_members: &[String],
    retained_members: &[String],
    reload: &dyn Fn() -> Result<Data, String>,
    followed: &dyn Fn() -> Result<Vec<followed_keys::FollowedKey>, String>,
    put: &StateWriter<'_>,
    commit: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    let latest = signed_reload_with(proposed_members, retained_members, reload, followed)?;
    let merged = rebase_signed_state(base, signed, &latest)?;
    save_with(&merged, put)?;
    put(key, bytes)?;
    commit()
}

fn rebase_signed_state(base: &Data, signed: &Data, latest: &Data) -> Result<Data, String> {
    // Only role claims may advance while a signed batch is pending. A change
    // to any other field may make the signed payload stale; ask again then.
    let without_claims = |data: &Data| {
        let mut copy = data.clone();
        copy["claims"] = json!([]);
        copy.as_object_mut()
            .ok_or("corrupt_store")?
            .remove("role_turn_seq");
        Ok::<Data, String>(copy)
    };
    if without_claims(base)? != without_claims(latest)? {
        return Err("state_conflict".into());
    }
    let mut merged = signed.clone();
    merged["claims"] = latest["claims"].clone();
    if let Some(seq) = latest.get("role_turn_seq") {
        merged["role_turn_seq"] = seq.clone();
    } else {
        merged
            .as_object_mut()
            .ok_or("corrupt_store")?
            .remove("role_turn_seq");
    }
    Ok(merged)
}

fn commit_signed_batch(
    base: &Data,
    signed: &Data,
    key: &str,
    bytes: &[u8],
    proposed_members: &[String],
    retained_members: &[String],
) -> Result<(), String> {
    commit_signed_batch_with(
        base,
        signed,
        key,
        bytes,
        proposed_members,
        retained_members,
        &|| {
            // No signed data is staged yet. End the pre-prompt transaction
            // so this load sees a claim committed during the signature.
            state::commit().map_err(|_| "state_unavailable")?;
            load()
        },
        &followed_list,
        &|key, bytes| state::put(key, bytes).map_err(|_| "state_unavailable".into()),
        &|| match state::commit() {
            Ok(()) => Ok(()),
            Err(state::StateError::Conflict) => Err("state_conflict".into()),
            Err(_) => Err("state_unavailable".into()),
        },
    )
}

fn save(data: &Data) -> Result<(), String> {
    save_with(data, &|key, bytes| {
        state::put(key, bytes).map_err(|_| "state_unavailable".into())
    })
}

fn declare_with(
    get: &StateReader<'_>,
    put: &StateWriter<'_>,
    identity: &str,
    reads: Vec<String>,
    writes: Vec<String>,
) -> Result<(), String> {
    let requested = access::checked_declaration(identity, reads.clone(), writes.clone())?;
    let stored = get("attitudes-v2-access")?;
    let new_layout = stored.as_ref().is_some_and(|bytes| {
        serde_json::from_slice::<Data>(bytes).is_ok_and(|data| data["grant_keys"].is_array())
    });
    if new_layout {
        let header = decode_state(stored.as_ref().ok_or("corrupt_store")?)?;
        if header["declarations"][identity] == requested {
            return Ok(());
        }
    }
    let mut data = if new_layout {
        decoded_access_with_identity(stored.as_ref().ok_or("corrupt_store")?, get, identity)?
    } else {
        load_with(get)?
    };
    access::declare(&mut data, identity, reads, writes)?;
    if new_layout {
        let approvals = data["approvals"][identity].clone();
        data.as_object_mut()
            .ok_or("corrupt_store")?
            .remove("approvals");
        let mut encoded = Vec::new();
        if !approvals.is_null() {
            let bytes = serde_json::to_vec(&approvals).map_err(|_| "encode_error")?;
            encoded.push((keyed("attitudes-v2-grants:", identity), bytes));
        }
        encoded.push((
            "attitudes-v2-access".to_string(),
            serde_json::to_vec(&data).map_err(|_| "encode_error")?,
        ));
        stage_encoded(encoded, put)
    } else {
        save_with(&data, put)
    }
}

// Watane drops a conflicted transaction. Re-run the entire operation against
// fresh state so its validation, generated IDs and access checks are current.
fn retry_write_with<T>(
    write: &dyn Fn() -> Result<T, String>,
    commit: &dyn Fn() -> Result<(), state::StateError>,
) -> Result<T, String> {
    for _ in 0..3 {
        let value = write()?;
        match commit() {
            Ok(()) => return Ok(value),
            Err(state::StateError::Conflict) => continue,
            Err(_) => return Err("state_unavailable".into()),
        }
    }
    Err("state_unavailable".into())
}

fn retry_changed_write_with<T>(
    write: &dyn Fn() -> Result<(T, bool), String>,
    commit: &dyn Fn() -> Result<(), state::StateError>,
) -> Result<(T, bool), String> {
    for _ in 0..3 {
        let value = write()?;
        if !value.1 {
            return Ok(value);
        }
        match commit() {
            Ok(()) => return Ok(value),
            Err(state::StateError::Conflict) => continue,
            Err(_) => return Err("state_unavailable".into()),
        }
    }
    Err("state_unavailable".into())
}

fn next(data: &mut Data) -> Result<u64, String> {
    let number = data["next"].as_u64().ok_or("corrupt_store")?;
    data["next"] = json!(number.checked_add(1).ok_or("id_exhausted")?);
    Ok(number)
}

fn next_role_turn(data: &mut Data) -> Result<u64, String> {
    let number = data["role_turn_seq"].as_u64().unwrap_or(0);
    let next = number.checked_add(1).ok_or("id_exhausted")?;
    data["role_turn_seq"] = json!(next);
    Ok(next)
}

fn array<'a>(data: &'a Data, key: &str) -> Result<&'a Vec<Data>, String> {
    data[key].as_array().ok_or_else(|| "corrupt_store".into())
}

fn array_mut<'a>(data: &'a mut Data, key: &str) -> Result<&'a mut Vec<Data>, String> {
    data[key]
        .as_array_mut()
        .ok_or_else(|| "corrupt_store".into())
}

fn str_field<'a>(data: &'a Data, key: &str) -> Result<&'a str, String> {
    data[key].as_str().ok_or_else(|| "corrupt_store".into())
}

fn owned(data: &Data, key: &str) -> Result<String, String> {
    Ok(str_field(data, key)?.to_string())
}

fn bytes(data: &Data, key: &str) -> Result<Vec<u8>, String> {
    data[key]
        .as_array()
        .ok_or("corrupt_store")?
        .iter()
        .map(|v| {
            v.as_u64()
                .and_then(|n| u8::try_from(n).ok())
                .ok_or("corrupt_store".into())
        })
        .collect()
}

fn api_attitude(entry: &Data) -> Result<api::Attitude, String> {
    Ok(api::Attitude {
        id: owned(entry, "id")?,
        space: owned(entry, "space")?,
        author: owned(entry, "author")?,
        voice: owned(entry, "voice")?,
        basis: owned(entry, "basis")?,
        subject: owned(entry, "subject")?,
        kind: owned(entry, "kind")?,
        value: bytes(entry, "value")?,
        prov: api::Provenance {
            capability: owned(&entry["prov"], "capability")?,
            space: owned(&entry["prov"], "space")?,
            source: owned(&entry["prov"], "source")?,
        },
        seq: entry["seq"].as_u64().ok_or("corrupt_store")?,
        state: owned(entry, "state")?,
    })
}

fn subject_kind(data: &Data, space: &str, id: &str) -> Result<String, String> {
    if let Some(item) = array(data, "subjects")?
        .iter()
        .find(|item| item["id"] == id)
    {
        if item["space"] != space {
            return Err("subject_missing".into());
        }
        return owned(item, "kind");
    }
    if space.starts_with("shared:") {
        let item = get_subject(id.into())?.ok_or("subject_missing")?;
        if item.space == space {
            return Ok(item.kind);
        }
    }
    Err("subject_missing".into())
}

fn authorize(space: &str, kinds: &[String], write: bool) -> Result<(), String> {
    access::require(&read_access()?, &caller::identity(), space, kinds, write)
}

fn now_ms() -> Result<u64, String> {
    let elapsed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| "clock_error")?;
    u64::try_from(elapsed.as_millis()).map_err(|_| "clock_error".into())
}

fn page_caller(who: &str, identity: &str) -> bool {
    who == "page" && identity == "page"
}

fn validate_voice(who: &str, identity: &str, voice: &str, draft: bool) -> Result<String, String> {
    if page_caller(who, identity) {
        return if !draft && voice == "self" {
            Ok("self".into())
        } else {
            Err("invalid_voice".into())
        };
    }
    let derived = if who
        .strip_prefix("mod:")
        .is_some_and(|local| !local.is_empty())
        && identity
            .split_once('/')
            .is_some_and(|(owner, slug)| !owner.is_empty() && !slug.is_empty())
    {
        format!("agent:{identity}")
    } else {
        return Err("invalid_voice".into());
    };
    if voice == derived {
        Ok(derived)
    } else {
        Err("invalid_voice".into())
    }
}

fn direct_voice(
    who: &str,
    identity: &str,
    choice: &str,
    named_mod: Option<&str>,
) -> Result<String, String> {
    if !who
        .strip_prefix("mod:")
        .is_some_and(|local| !local.is_empty())
        || !identity
            .split_once('/')
            .is_some_and(|(a, b)| !a.is_empty() && !b.is_empty() && !b.contains('/'))
    {
        return Err("invalid_voice".into());
    }
    if let Some(name) = named_mod
        && (name.len() > 256
            || !name.split_once('/').is_some_and(|(publisher, slug)| {
                [publisher, slug].into_iter().all(|part| {
                    let mut chars = part.chars();
                    chars.next().is_some_and(|ch| ch.is_ascii_alphanumeric())
                        && chars
                            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.'))
                })
            }))
    {
        return Err("invalid_named_mod".into());
    }
    match choice {
        "self" => Ok("self".into()),
        "agent" => Ok(named_mod.map_or_else(
            || format!("agent:{identity}"),
            |name| format!("agent:{identity}/for:{name}"),
        )),
        _ => Err("invalid_voice".into()),
    }
}

fn statement_attribution(entry: &Data) -> Result<api::StatementAttribution, String> {
    let confirmed_draft = entry["voice"] == "self"
        && entry["prov"]["source"]
            .as_str()
            .is_some_and(|source| source.starts_with("agent-assisted:"));
    Ok(api::StatementAttribution {
        id: owned(entry, "id")?,
        stated_by: if confirmed_draft {
            "page".into()
        } else {
            owned(&entry["prov"], "capability")?
        },
        named_mod: if confirmed_draft {
            None
        } else {
            entry["named_mod"].as_str().map(str::to_string)
        },
    })
}

fn current_agent_entries<'a>(
    data: &'a Data,
    space: &str,
    voice: &str,
) -> Result<std::collections::BTreeMap<(String, String), &'a Data>, String> {
    let mut seen = BTreeSet::new();
    let mut current = std::collections::BTreeMap::new();
    for row in array(data, "logs")?.iter().rev() {
        if row["space"] != space || row["author"] != "self" || row["voice"] != voice {
            continue;
        }
        let state = str_field(row, "state")?;
        if state != "stated" && state != "retracted" {
            continue;
        }
        let key = (owned(row, "subject")?, owned(row, "kind")?);
        if seen.insert(key.clone()) && state == "stated" {
            current.insert(key, row);
        }
    }
    Ok(current)
}

fn subject_in_first_ref(
    data: &Data,
    space: &str,
    subject: &str,
    within: &str,
) -> Result<bool, String> {
    let row = array(data, "subjects")?
        .iter()
        .find(|row| row["id"] == subject && row["space"] == space)
        .ok_or("subject_missing")?;
    Ok(row["refs"]
        .as_array()
        .ok_or("corrupt_store")?
        .first()
        .is_some_and(|reference| reference == within))
}

fn replace_agent_set_in_data(
    data: &mut Data,
    identity: &str,
    space: &str,
    within: &str,
    kinds: &[String],
    entries: &[api::ReplacementEntry],
    named_mod: Option<&str>,
) -> Result<(api::ReplacementResult, bool), String> {
    if entries.len() > 1024 {
        return Err("list_too_large".into());
    }
    let voice = direct_voice("mod:caller", identity, "agent", named_mod)?;
    let within_kind = subject_kind(data, space, within)?;
    access::require(data, identity, space, &[within_kind], false)?;
    let listed: BTreeSet<&str> = kinds.iter().map(String::as_str).collect();
    for kind in &listed {
        access::require(data, identity, space, &[(*kind).into()], true)?;
    }
    let mut supplied = BTreeSet::new();
    for entry in entries {
        if !listed.contains(entry.kind.as_str()) {
            return Err("kind_not_listed".into());
        }
        if !supplied.insert((entry.subject.as_str(), entry.kind.as_str())) {
            return Err("duplicate_entry".into());
        }
        if entry.basis != "opinion" && entry.basis != "assessment" {
            return Err("invalid_basis".into());
        }
        if entry.value.len() > 4096 {
            return Err("value_too_large".into());
        }
        if entry.prov.source.starts_with("agent-assisted:") {
            return Err("invalid_source".into());
        }
        access::require(
            data,
            identity,
            space,
            &[subject_kind(data, space, &entry.subject)?],
            false,
        )?;
        if !subject_in_first_ref(data, space, &entry.subject, within)? {
            return Err("subject_outside_scope".into());
        }
    }
    let current = current_agent_entries(data, space, &voice)?;
    let mut retract = Vec::new();
    for (subject, kind) in current.keys() {
        if listed.contains(kind.as_str()) && subject_in_first_ref(data, space, subject, within)? {
            access::require(
                data,
                identity,
                space,
                &[subject_kind(data, space, subject)?],
                false,
            )?;
            if !supplied.contains(&(subject.as_str(), kind.as_str())) {
                retract.push((subject.clone(), kind.clone()));
            }
        }
    }
    let mut ids = Vec::with_capacity(entries.len());
    let mut stated = 0u32;
    let mut unchanged = 0u32;
    let mut changes = Vec::new();
    for entry in entries {
        let key = (entry.subject.clone(), entry.kind.clone());
        if let Some(old) = current.get(&key)
            && old["value"] == json!(entry.value)
            && old["basis"] == entry.basis
            && old["prov"]["source"] == entry.prov.source
        {
            ids.push(owned(old, "id")?);
            unchanged += 1;
            continue;
        }
        changes.push(entry);
        stated += 1;
        ids.push(String::new());
    }
    let changed = !changes.is_empty() || !retract.is_empty();
    if changed {
        let count = u64::try_from(changes.len() + retract.len()).map_err(|_| "id_exhausted")?;
        data["next"]
            .as_u64()
            .ok_or("corrupt_store")?
            .checked_add(count)
            .ok_or("id_exhausted")?;
        for (index, entry) in entries.iter().enumerate() {
            if !ids[index].is_empty() {
                continue;
            }
            let seq = next(data)?;
            let id = format!("a:{seq}");
            array_mut(data, "logs")?.push(json!({"id":id,"space":space,"author":"self","named_mod":named_mod,
                "voice":voice,"subject":entry.subject,"kind":entry.kind,"value":entry.value,
                "basis":entry.basis,"prov":{"capability":identity,"space":space,"source":entry.prov.source},
                "seq":seq,"state":"stated"}));
            ids[index] = id;
        }
        for (subject, kind) in &retract {
            let seq = next(data)?;
            array_mut(data, "logs")?.push(
                json!({"id":format!("a:{seq}"),"space":space,"author":"self",
                "named_mod":named_mod,"voice":voice,"subject":subject,"kind":kind,"value":[],
                "prov":{"capability":identity,"space":space,"source":"retraction"},
                "seq":seq,"state":"retracted"}),
            );
        }
    }
    Ok((
        api::ReplacementResult {
            ids,
            stated,
            retracted: retract.len() as u32,
            unchanged,
        },
        changed,
    ))
}

#[expect(
    clippy::too_many_arguments,
    reason = "C1 set boundary and injected state seams"
)]
fn replace_agent_set_write_with(
    get: &StateReader<'_>,
    put: &StateWriter<'_>,
    identity: &str,
    space: &str,
    within: &str,
    kinds: &[String],
    entries: &[api::ReplacementEntry],
    named_mod: Option<&str>,
) -> Result<(api::ReplacementResult, bool), String> {
    let mut data = read_write_space_checked_with(get, space, identity, kinds, true, None)?;
    let result = replace_agent_set_in_data(
        &mut data, identity, space, within, kinds, entries, named_mod,
    )?;
    if result.1 {
        save_statement_space_with(&data, space, put)?;
    }
    Ok(result)
}

#[expect(
    clippy::too_many_arguments,
    reason = "C1 append fields and injected state seams"
)]
fn append_as_write_with(
    get: &StateReader<'_>,
    put: &StateWriter<'_>,
    identity: &str,
    space: &str,
    subject: &str,
    kind: &str,
    value: &[u8],
    basis: &str,
    source: &str,
    voice: &str,
    state_name: &str,
    named_mod: Option<&str>,
) -> Result<String, String> {
    let mut data = read_write_space_checked_with(get, space, identity, &[kind.into()], true, None)?;
    let (id, _) = append_as_in_data(
        &mut data, identity, space, subject, kind, value, basis, source, voice, state_name,
        named_mod, false,
    )?;
    save_write_space_with(&data, space, put)?;
    Ok(id)
}

#[expect(
    clippy::too_many_arguments,
    reason = "C1 append fields and shared direct-agent checks"
)]
fn append_as_in_data(
    data: &mut Data,
    identity: &str,
    space: &str,
    subject: &str,
    kind: &str,
    value: &[u8],
    basis: &str,
    source: &str,
    voice: &str,
    state_name: &str,
    named_mod: Option<&str>,
    idempotent_agent: bool,
) -> Result<(String, bool), String> {
    if state_name == "stated" && voice == "self" && identity != "page" {
        access::require_self_state(data, identity, space, kind)?;
    }
    if basis != "opinion" && basis != "assessment" {
        return Err("invalid_basis".into());
    }
    if value.len() > 4096 {
        return Err("value_too_large".into());
    }
    if !kind.contains('.') || (space.starts_with("shared:") && !access::valid_kind(kind)) {
        return Err("invalid_kind".into());
    }
    access::require(data, identity, space, &[kind.into()], true)?;
    access::require(
        data,
        identity,
        space,
        &[subject_kind(data, space, subject)?],
        false,
    )?;
    if idempotent_agent
        && let Some(old) =
            current_agent_entries(data, space, voice)?.get(&(subject.into(), kind.into()))
        && old["value"] == json!(value)
        && old["basis"] == basis
        && old["prov"]["source"] == source
    {
        return Ok((owned(old, "id")?, false));
    }
    let seq = next(data)?;
    let id = format!("a:{seq}");
    array_mut(data, "logs")?.push(
        json!({"id": id, "space": space, "author": "self", "named_mod": named_mod,
        "voice": voice, "subject": subject, "kind": kind, "value": value, "basis": basis,
        "prov": {"capability": identity, "space": space, "source": source},
        "seq": seq, "state": state_name,
        "drafted_at": if state_name == "draft" { now_ms().ok() } else { None }}),
    );
    Ok((id, true))
}

#[expect(
    clippy::too_many_arguments,
    reason = "C1 direct statement fields and injected state seams"
)]
fn agent_state_as_write_with(
    get: &StateReader<'_>,
    put: &StateWriter<'_>,
    identity: &str,
    space: &str,
    subject: &str,
    kind: &str,
    value: &[u8],
    basis: &str,
    source: &str,
    voice: &str,
    named_mod: Option<&str>,
) -> Result<(String, bool), String> {
    let mut data = read_write_space_checked_with(get, space, identity, &[kind.into()], true, None)?;
    let result = append_as_in_data(
        &mut data, identity, space, subject, kind, value, basis, source, voice, "stated",
        named_mod, true,
    )?;
    if result.1 {
        save_write_space_with(&data, space, put)?;
    }
    Ok(result)
}

#[expect(
    clippy::too_many_arguments,
    reason = "C1 direct statement dispatch fields and injected state seams"
)]
fn direct_state_as_write_with(
    get: &StateReader<'_>,
    put: &StateWriter<'_>,
    identity: &str,
    space: &str,
    subject: &str,
    kind: &str,
    value: &[u8],
    basis: &str,
    source: &str,
    choice: &str,
    voice: &str,
    named_mod: Option<&str>,
) -> Result<(String, bool), String> {
    if choice == "agent" {
        agent_state_as_write_with(
            get, put, identity, space, subject, kind, value, basis, source, voice, named_mod,
        )
    } else {
        append_as_write_with(
            get, put, identity, space, subject, kind, value, basis, source, voice, "stated",
            named_mod,
        )
        .map(|id| (id, true))
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "C1 direct retraction fields and injected state seams"
)]
fn agent_retract_as_write_with(
    get: &StateReader<'_>,
    put: &StateWriter<'_>,
    identity: &str,
    space: &str,
    subject: &str,
    kind: &str,
    voice: &str,
    named_mod: Option<&str>,
) -> Result<((), bool), String> {
    let mut data = read_write_space_checked_with(get, space, identity, &[kind.into()], true, None)?;
    let changed = retract_as_in_data(
        &mut data, identity, space, subject, kind, voice, named_mod, true,
    )?;
    if changed {
        save_write_space_with(&data, space, put)?;
    }
    Ok(((), changed))
}

#[expect(
    clippy::too_many_arguments,
    reason = "C1 direct retraction dispatch fields and injected state seams"
)]
fn direct_retract_as_write_with(
    get: &StateReader<'_>,
    put: &StateWriter<'_>,
    identity: &str,
    space: &str,
    subject: &str,
    kind: &str,
    choice: &str,
    voice: &str,
    named_mod: Option<&str>,
) -> Result<((), bool), String> {
    if choice == "agent" {
        agent_retract_as_write_with(get, put, identity, space, subject, kind, voice, named_mod)
    } else {
        retract_as_write_with(get, put, identity, space, subject, kind, voice, named_mod)
            .map(|()| ((), true))
    }
}

#[expect(clippy::too_many_arguments, reason = "Existing C1 internal test seam")]
fn append_write_with(
    get: &StateReader<'_>,
    put: &StateWriter<'_>,
    identity: &str,
    space: &str,
    subject: &str,
    kind: &str,
    value: &[u8],
    basis: &str,
    source: &str,
    voice: &str,
    state_name: &str,
) -> Result<String, String> {
    append_as_write_with(
        get, put, identity, space, subject, kind, value, basis, source, voice, state_name, None,
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "C1 retraction fields and injected state seams"
)]
fn retract_as_write_with(
    get: &StateReader<'_>,
    put: &StateWriter<'_>,
    identity: &str,
    space: &str,
    subject: &str,
    kind: &str,
    voice: &str,
    named_mod: Option<&str>,
) -> Result<(), String> {
    let mut data = read_write_space_checked_with(get, space, identity, &[kind.into()], true, None)?;
    retract_as_in_data(
        &mut data, identity, space, subject, kind, voice, named_mod, false,
    )?;
    save_write_space_with(&data, space, put)
}

#[expect(
    clippy::too_many_arguments,
    reason = "C1 retraction fields and shared direct-agent checks"
)]
fn retract_as_in_data(
    data: &mut Data,
    identity: &str,
    space: &str,
    subject: &str,
    kind: &str,
    voice: &str,
    named_mod: Option<&str>,
    idempotent_agent: bool,
) -> Result<bool, String> {
    if voice == "self" && identity != "page" {
        access::require_self_state(data, identity, space, kind)?;
    }
    access::require(data, identity, space, &[kind.into()], true)?;
    access::require(
        data,
        identity,
        space,
        &[subject_kind(data, space, subject)?],
        false,
    )?;
    if idempotent_agent
        && !current_agent_entries(data, space, voice)?.contains_key(&(subject.into(), kind.into()))
    {
        return Ok(false);
    }
    let seq = next(data)?;
    array_mut(data, "logs")?.push(json!({"id": format!("a:{seq}"), "space": space,
        "subject": subject, "kind": kind, "voice": voice, "author": "self", "named_mod": named_mod,
        "seq": seq, "state": "retracted", "value": [],
        "prov": {"capability": identity, "space": space, "source": "retraction"}}));
    Ok(true)
}

fn retract_write_with(
    get: &StateReader<'_>,
    put: &StateWriter<'_>,
    identity: &str,
    space: &str,
    subject: &str,
    kind: &str,
    voice: &str,
) -> Result<(), String> {
    retract_as_write_with(get, put, identity, space, subject, kind, voice, None)
}

#[expect(
    clippy::too_many_arguments,
    reason = "C1 claim fields and injected state seams"
)]
fn claim_write_with(
    get: &StateReader<'_>,
    put: &StateWriter<'_>,
    identity: &str,
    space: &str,
    worklist: &str,
    item: &str,
    ttl: u64,
    now: u64,
) -> Result<(), String> {
    let mut data =
        read_write_space_checked_with(get, space, identity, &[worklist.into()], true, None)?;
    if !valid_claim_ttl(ttl) {
        return Err("invalid_ttl".into());
    }
    access::require(&data, identity, space, &[worklist.into()], true)?;
    let subject = array(&data, "subjects")?
        .iter()
        .find(|entry| entry["id"] == item)
        .ok_or("subject_missing")?;
    if subject["space"] != space {
        return Err("subject_missing".into());
    }
    access::require(&data, identity, space, &[owned(subject, "kind")?], false)?;
    if array(&data, "claims")?
        .iter()
        .any(|c| c["space"] == space && c["item"] == item && claim_active(c, now))
    {
        return Err("already_claimed".into());
    }
    array_mut(&mut data, "claims")?.retain(|claim| claim_active(claim, now));
    array_mut(&mut data, "claims")?.push(json!({"space": space, "worklist": worklist,
        "item": item, "holder": identity, "expires": now.saturating_add(ttl)}));
    save_write_space_with(&data, space, put)
}

#[expect(
    clippy::too_many_arguments,
    reason = "C1 state fields plus internal log state"
)]
async fn append(
    space: String,
    subject: String,
    kind: String,
    value: Vec<u8>,
    basis: String,
    prov: api::SourceProvenance,
    voice: String,
    state_name: &str,
) -> Result<String, String> {
    if space.starts_with("shared:") {
        authorize(&space, std::slice::from_ref(&kind), true)?;
    }
    let voice = validate_voice(
        &caller::who(),
        &caller::identity(),
        &voice,
        state_name == "draft",
    )?;
    if space.starts_with("shared:") {
        let meta = shared_meta(&load()?, &space)?;
        if meta["joined"] != true {
            return Err("not_invited".into());
        }
        if state_name == "stated" && voice != "self" {
            return Err("agent_voice_not_shared".into());
        }
    }
    let write = || {
        append_write_with(
            &host_get,
            &|k, v| state::put(k, v).map_err(|_| "state_unavailable".into()),
            &caller::identity(),
            &space,
            &subject,
            &kind,
            &value,
            &basis,
            &prov.source,
            &voice,
            state_name,
        )
    };
    let id = retry_write_with(&write, &state::commit)?;
    let _ = changes::changed().await;
    Ok(id)
}

fn claim_active_for(claim: &Data, now: u64, instance: &str, live: &BTreeSet<String>) -> bool {
    let within_ttl = claim["expires"]
        .as_u64()
        .is_some_and(|expires| expires > now && expires - now <= MAX_CLAIM_TTL_MS);
    within_ttl
        && claim["instance"].as_str().is_none_or(|owner| {
            owner == instance && claim["key"].as_str().is_some_and(|key| live.contains(key))
        })
}

fn claim_active(claim: &Data, now: u64) -> bool {
    ROLE_TURNS.lock().map_or_else(
        |_| claim_active_for(claim, now, "", &BTreeSet::new()),
        |turns| claim_active_for(claim, now, &turns.instance, &turns.live),
    )
}

fn role_claim_failure(
    data: &Data,
    identity: &str,
    claims: &[Data],
    space: &str,
    item: &str,
    now: u64,
) -> Option<RoleFailure> {
    claims
        .iter()
        .find(|claim| claim["space"] == space && claim["item"] == item && claim_active(claim, now))
        .map(|claim| {
            if claim["instance"].is_string()
                && claim["key"].is_string()
                && claim["worklist"]
                    .as_str()
                    .is_some_and(|kind| access::can_read(data, identity, space, kind))
            {
                RoleFailure::ClaimHeld
            } else {
                RoleFailure::Refused
            }
        })
}

fn prune_claims(data: &mut Data, now: u64) -> Result<(), String> {
    array_mut(data, "claims")?.retain(|claim| claim_active(claim, now));
    Ok(())
}

/// Retry after a conflict. The first snapshot predates any partial final write;
/// a later load can include this call's staged state on rc.9.
fn release_role_claim_with(
    key: &str,
    base: Data,
    load: impl Fn() -> Result<Data, String>,
    save: impl Fn(&Data) -> Result<(), String>,
    commit: impl Fn() -> Result<(), String>,
) -> Result<(), String> {
    let mut snapshot = base;
    for _ in 0..3 {
        array_mut(&mut snapshot, "claims")?.retain(|claim| claim["key"] != key);
        save(&snapshot)?;
        if commit().is_ok() {
            return Ok(());
        }
        snapshot = load()?;
    }
    Err("state_conflict".into())
}

async fn role_answer_live<Turn, Cancel, IsCancelled, Delete, DeleteFuture>(
    turn: Turn,
    cancel: Cancel,
    is_cancelled: IsCancelled,
    delete: Delete,
) -> Option<Result<sessions::RoleAnswer, RoleFailure>>
where
    Turn: std::future::Future<Output = Result<sessions::RoleAnswer, sessions::RoleError>>,
    Cancel: std::future::Future<Output = ()>,
    IsCancelled: Fn() -> bool,
    Delete: FnOnce(String) -> DeleteFuture,
    DeleteFuture: std::future::Future<Output = ()>,
{
    if is_cancelled() {
        return None;
    }
    let answer = role_answer_or_cancel(turn, cancel).await;
    if let Ok(ref completed) = answer {
        delete(completed.session.clone()).await;
    }
    if is_cancelled() {
        return None;
    }
    Some(answer)
}

async fn with_live_role_answer<T, Continue, Future>(
    answer: Option<T>,
    continue_with: Continue,
) -> Result<String, RoleFailure>
where
    Continue: FnOnce(T) -> Future,
    Future: std::future::Future<Output = Result<String, RoleFailure>>,
{
    let Some(answer) = answer else {
        // A cancelled task cannot write to the host. The caller's live-turn
        // guard drops on return, making its stored claim inactive.
        return Err(RoleFailure::Failed);
    };
    continue_with(answer).await
}

// C5 list is scoped to this mod's owner identity. This mod opens sessions
// only with role-turn (no start/start-in-folder call), so its listed sessions
// are exclusively its role sessions, including failed turns with no returned id.
async fn free_idle_role_sessions() {
    // Dropped C5 imports can still report running until their cancellation
    // timer records the stop. Give that settlement a bounded chance to land;
    // never delete a session while its listed turn is running.
    let deadline = now_ms().unwrap_or(0).saturating_add(3_000);
    loop {
        let Ok(owned_role_sessions) = sessions::list(None, 256).await else {
            break;
        };
        let mut idle = false;
        for session in owned_role_sessions {
            if role_session_idle(&session.turn) {
                idle = true;
                let _ = sessions::delete(session.id).await;
            }
        }
        // A full set of live C1 turns is genuinely in flight. Preserve the
        // cap now; do not spin until the mock's timer makes those C5 turns
        // appear idle while their callers are still awaiting them.
        let full_live_set = ROLE_TURNS
            .lock()
            .map_or(true, |turns| full_live_role_set(turns.live.len()));
        if idle || full_live_set || now_ms().map_or(true, |now| now >= deadline) {
            break;
        }
    }
}

fn full_live_role_set(live_count: usize) -> bool {
    live_count > 64 // the caller is registered but has no C5 session yet
}

fn role_session_idle(turn: &str) -> bool {
    serde_json::from_str::<Data>(turn)
        .ok()
        .and_then(|state| state["state"].as_str().map(str::to_owned))
        .is_some_and(|state| state == "idle")
}

async fn role_answer_or_cancel<Turn, Cancel>(
    turn: Turn,
    cancelled: Cancel,
) -> Result<sessions::RoleAnswer, RoleFailure>
where
    Turn: std::future::Future<Output = Result<sessions::RoleAnswer, sessions::RoleError>>,
    Cancel: std::future::Future<Output = ()>,
{
    use RoleFailure::{Failed, Refused, SessionLimit, Unavailable};
    futures::pin_mut!(turn, cancelled);
    match futures::future::select(turn, cancelled).await {
        futures::future::Either::Left((answer, _)) => answer.map_err(|error| match error {
            sessions::RoleError::NotAllowed(_) | sessions::RoleError::Refused(_) => Refused,
            sessions::RoleError::Unavailable(cause) if cause.starts_with("session-limit:") => {
                SessionLimit
            }
            sessions::RoleError::Unavailable(_) => Unavailable,
            sessions::RoleError::Failed(_) | sessions::RoleError::Unreadable(_) => Failed,
        }),
        futures::future::Either::Right(_) => Err(Failed),
    }
}

async fn finalize_role_turn_with<
    Load,
    Save,
    Commit,
    Release,
    ReleaseFuture,
    Changed,
    ChangedFuture,
>(
    key: &str,
    result: Result<(String, Data), RoleFailure>,
    load: Load,
    save: Save,
    commit: Commit,
    release: Release,
    changed: Changed,
) -> Result<String, RoleFailure>
where
    Load: Fn() -> Result<Data, String>,
    Save: Fn(&Data) -> Result<(), String>,
    Commit: Fn() -> Result<(), String>,
    Release: FnOnce(String, Data) -> ReleaseFuture,
    ReleaseFuture: std::future::Future<Output = Result<(), String>>,
    Changed: FnOnce() -> ChangedFuture,
    ChangedFuture: std::future::Future<Output = ()>,
{
    use RoleFailure::Failed;
    // A failed put can leave part of the final attitude in staged host state.
    // Capture the committed pre-final state before attempting that write.
    let base = load().map_err(|error| role_validation_failure(&error))?;
    let write = (|| {
        let mut latest = match &result {
            Ok((_, data)) => data.clone(),
            Err(_) => base.clone(),
        };
        array_mut(&mut latest, "claims")?.retain(|claim| claim["key"] != key);
        save(&latest)?;
        commit()
    })();
    if write.is_err() {
        let _ = release(key.to_string(), base).await;
        return Err(Failed);
    }
    changed().await;
    result.map(|(id, _)| id)
}

fn valid_claim_ttl(ttl: u64) -> bool {
    (1..=MAX_CLAIM_TTL_MS).contains(&ttl)
}

fn role_turn_preflight(
    data: &Data,
    identity: &str,
    space: &str,
    name: &str,
    ttl: u64,
) -> Result<Data, RoleFailure> {
    if !valid_claim_ttl(ttl) {
        return Err(RoleFailure::Refused);
    }
    let role = roles::enabled(data, identity, space, name)
        .map_err(|_| RoleFailure::Refused)?
        .clone();
    require_role_grants(data, identity, space, &role).map_err(|_| RoleFailure::Refused)?;
    if space.starts_with("shared:") && role["mode"] == "stated" {
        return Err(RoleFailure::Refused);
    }
    Ok(role)
}

fn role_validation_failure(error: &str) -> RoleFailure {
    match error {
        "agent_voice_not_shared" | "not_granted" | "not_declared" | "subject_missing" => {
            RoleFailure::Refused
        }
        _ => RoleFailure::Failed,
    }
}

fn claim_item_kind<'a>(data: &'a Data, claim: &Data, space: &str) -> Option<&'a str> {
    array(data, "subjects")
        .ok()?
        .iter()
        .find(|item| item["id"] == claim["item"] && item["space"] == space)?["kind"]
        .as_str()
}

fn visible(data: &Data, identity: &str, space: &str, entry: &Data) -> bool {
    let Some(kind) = entry["kind"].as_str() else {
        return false;
    };
    let Some(subject) = entry["subject"].as_str() else {
        return false;
    };
    entry["space"] == space
        && access::can_read(data, identity, space, kind)
        && array(data, "subjects").is_ok_and(|subjects| {
            subjects.iter().any(|item| {
                item["id"] == subject
                    && item["space"] == space
                    && item["kind"].as_str().is_some_and(|subject_kind| {
                        access::can_read(data, identity, space, subject_kind)
                    })
            })
        })
}

/// Finds a subject only in a held batch whose maker still counts in this space (8.5).
type SharedBatchReader<'a> = dyn Fn(&str, &str) -> Result<Option<sharing::Batch>, String> + 'a;

fn shared_subject_for(
    data: &Data,
    id: &str,
    kind: &str,
    maker: &str,
    held: &SharedBatchReader<'_>,
) -> Result<Option<(String, sharing::Subject)>, String> {
    let Some(spaces) = data["shared_spaces"].as_object() else {
        return Ok(None);
    };
    for space in spaces.keys() {
        if !shared_maker_visible(&data["shared_spaces"][space], maker) {
            continue;
        }
        if let Some(batch) = held(space, maker)?
            && let Some(subject) = batch
                .subjects
                .into_iter()
                .find(|subject| subject.id == id && subject.kind == kind)
        {
            return Ok(Some((space.clone(), subject)));
        }
    }
    Ok(None)
}

fn get_subject(id: String) -> Result<Option<api::SubjectRecord>, String> {
    if let Some((kind, suffix)) = id.rsplit_once(':')
        && let Some((maker, _)) = suffix.split_once('.')
    {
        let data = load()?;
        if let Some((space, subject)) =
            shared_subject_for(&data, &id, kind, maker, &|space, key| {
                Ok(held_file(space, key)?.map(|(batch, _)| batch))
            })?
        {
            authorize(&space, std::slice::from_ref(&subject.kind), false)?;
            return Ok(Some(api::SubjectRecord {
                id: subject.id,
                space: space.clone(),
                kind: subject.kind,
                title: subject.title,
                body: subject.body,
                refs: subject.refs,
                origin: api::Origin {
                    capability: subject.capability,
                    space,
                },
            }));
        }
        if sharing::decode_key(maker).is_ok() {
            return Ok(None);
        }
    }
    let access = read_access()?;
    let Some(subject) = read_subject(&id)? else {
        return Ok(None);
    };
    let s = &subject;
    let space = str_field(s, "space")?;
    access::require(
        &access,
        &caller::identity(),
        space,
        &[owned(s, "kind")?],
        false,
    )?;
    Ok(Some(api::SubjectRecord {
        id: owned(s, "id")?,
        space: space.to_string(),
        kind: owned(s, "kind")?,
        title: owned(s, "title")?,
        body: owned(s, "body")?,
        refs: s["refs"]
            .as_array()
            .ok_or("corrupt_store")?
            .iter()
            .map(|r| r.as_str().map(str::to_string).ok_or("corrupt_store".into()))
            .collect::<Result<_, String>>()?,
        origin: api::Origin {
            capability: owned(&s["origin"], "capability")?,
            space: owned(&s["origin"], "space")?,
        },
    }))
}

impl api::Guest for Mod {
    async fn changed_spaces(marker: Option<String>) -> Result<api::ChangeSet, String> {
        let mut data = read_access()?;
        if let Some(index) = host_get("attitudes-v2-index")? {
            let index = decode_state(&index)?;
            data["space_keys"] = index["space_keys"].clone();
            data["space_revisions"] = index["space_revisions"].clone();
            data["marker_epoch"] = index["marker_epoch"].clone();
        }
        changed_spaces_from(&data, &caller::identity(), marker.as_deref())
    }
    async fn replay(
        space: String,
        name: String,
        item: String,
        value: Vec<u8>,
    ) -> Result<String, String> {
        let identity = caller::identity();
        if identity == "page" {
            return Err("caller_not_mod".into());
        }
        let write = || {
            let mut data =
                read_write_role_space_with(&host_get, &space, &caller::identity(), &name)?;
            let id = capability_replay(&mut data, &identity, &space, &name, &item, value.clone())?;
            save_write_space_with(&data, &space, &|key, bytes| {
                state::put(key, bytes).map_err(|_| "state_unavailable".into())
            })?;
            Ok(id)
        };
        let id = retry_write_with(&write, &state::commit)?;
        let _ = changes::changed().await;
        Ok(id)
    }
    async fn declare_role(
        name: String,
        profile: String,
        worklist: String,
        item_kind: String,
        output_kind: String,
        basis: String,
        mode: String,
    ) -> Result<(), String> {
        let identity = caller::identity();
        let write = || {
            let mut data = load()?;
            roles::declare(
                &mut data,
                &identity,
                &name,
                &profile,
                &worklist,
                &item_kind,
                &output_kind,
                &basis,
                &mode,
            )?;
            save(&data)?;
            Ok(())
        };
        retry_write_with(&write, &state::commit)?;
        // Lists attitudes as a client of the agent layer, so the participant can allow this
        // profile before the role first runs; refusals are for `role-turn` (TECHNICAL 5).
        let _ = sessions::check(profile, "{}".to_string()).await;
        let _ = changes::changed().await;
        Ok(())
    }

    async fn roles(space: String) -> Result<Vec<api::RoleRecord>, String> {
        if caller::identity() != "page" {
            return Err("owner_only".into());
        }
        let data = load()?;
        let mut out = Vec::new();
        if let Some(identities) = data["roles"].as_object() {
            for (identity, names) in identities {
                if let Some(names) = names.as_object() {
                    for (name, role) in names {
                        out.push(api::RoleRecord {
                            identity: identity.clone(),
                            name: name.clone(),
                            profile: owned(role, "profile")?,
                            worklist: owned(role, "worklist")?,
                            item_kind: owned(role, "item_kind")?,
                            output_kind: owned(role, "output_kind")?,
                            basis: owned(role, "basis")?,
                            mode: owned(role, "mode")?,
                            enabled: data["role_enabled"][identity][&space][name] == true,
                        });
                    }
                }
            }
        }
        Ok(out)
    }

    async fn role_turn(
        space: String,
        name: String,
        item: String,
        ttl: u64,
    ) -> Result<String, api::RoleFailure> {
        Self::role_turn_detailed(space, name, item, ttl)
            .await
            .map_err(|failure| match failure {
                RoleFailure::Refused | RoleFailure::ClaimHeld => api::RoleFailure::Refused,
                RoleFailure::Unavailable | RoleFailure::SessionLimit => {
                    api::RoleFailure::Unavailable
                }
                RoleFailure::Failed => api::RoleFailure::Failed,
            })
    }

    async fn role_turn_detailed(
        space: String,
        name: String,
        item: String,
        ttl: u64,
    ) -> Result<String, RoleFailure> {
        use RoleFailure::{Failed, Refused};
        let identity = caller::identity();
        let load_local = || read_write_space_with(&host_get, &space, &caller::identity());
        let save_local = |data: &Data| {
            save_write_space_with(data, &space, &|key, bytes| {
                state::put(key, bytes).map_err(|_| "state_unavailable".into())
            })
        };
        let mut data = load_local().map_err(|error| role_validation_failure(&error))?;
        let role = role_turn_preflight(&data, &identity, &space, &name, ttl)?;
        let ask = roles::ask(
            &data,
            &identity,
            &space,
            &owned(&role, "item_kind").map_err(|_| Failed)?,
            &item,
        )
        .map_err(|_| Refused)?;
        let now = now_ms().map_err(|_| Failed)?;
        if let Some(failure) = role_claim_failure(
            &data,
            &identity,
            array(&data, "claims").map_err(|_| Failed)?,
            &space,
            &item,
            now,
        ) {
            return Err(failure);
        }
        let turn = next_role_turn(&mut data).map_err(|_| Failed)?;
        let key = format!("role:{identity}:{space}:{name}:{item}:{turn}");
        let profile = owned(&role, "profile").map_err(|_| Failed)?;
        prune_claims(&mut data, now).map_err(|_| Failed)?;
        let _live_turn = LiveRoleTurn::new(key.clone())?;
        array_mut(&mut data, "claims")
            .map_err(|_| Failed)?
            .push(json!({
                "space":space,"worklist":role["worklist"],"item":item,
                "holder":identity,"role":name,"role_snapshot":role,
                "key":key,"instance":role_instance()?,
                "expires":now.saturating_add(ttl)
            }));
        save_local(&data).map_err(|_| Failed)?;
        // Publish the claim before awaiting the agent, so other takers see it.
        state::commit().map_err(|_| Failed)?;
        let _ = changes::changed().await;
        // The signal may arrive during changed or just after C5 answers.
        let answer = role_answer_live(
            async {
                let first = sessions::role_turn(key.clone(), profile.clone(), ask.clone()).await;
                if matches!(&first, Err(sessions::RoleError::Unavailable(cause)) if cause.starts_with("session-limit:")) {
                    free_idle_role_sessions().await;
                    sessions::role_turn(key.clone(), profile, ask).await
                } else {
                    first
                }
            },
            host_caller::on_cancel(),
            host_caller::cancelled,
            |session| async move {
                // C5 keeps answered sessions until their owner deletes them.
                // Failure cannot change the answer or the attitude id.
                let _ = sessions::delete(session).await;
            },
        )
        .await;
        with_live_role_answer(answer, |answer| async {
            let result: Result<(String, Data), RoleFailure> = match answer {
                Ok(answer) => (|| {
                    let mut latest =
                        load_local().map_err(|error| role_validation_failure(&error))?;
                    let observed = now_ms().map_err(|_| Failed)?;
                    let live = array(&latest, "claims")
                        .map_err(|_| Failed)?
                        .iter()
                        .any(|claim| claim["key"] == key && claim_active(claim, observed));
                    if !live
                        || roles::enabled(&latest, &identity, &space, &name).is_err()
                        || require_role_grants(&latest, &identity, &space, &role).is_err()
                    {
                        return Err(Refused);
                    }
                    let value = roles::parse_role_answer(&answer.answer).map_err(|_| Failed)?;
                    let id = role_attitude(
                        &mut latest,
                        &space,
                        &identity,
                        &name,
                        &item,
                        &role,
                        value,
                        &format!("session:{}", answer.session),
                    )
                    .map_err(|error| role_validation_failure(&error))?;
                    Ok((id, latest))
                })(),
                Err(error) => Err(error),
            };
            finalize_role_turn_with(
                &key,
                result,
                &load_local,
                &save_local,
                || state::commit().map_err(|_| "state_unavailable".into()),
                |key, base| async move {
                    let result =
                        release_role_claim_with(&key, base, load_local, save_local, || {
                            state::commit().map_err(|_| "state_unavailable".into())
                        });
                    if result.is_ok() {
                        let _ = changes::changed().await;
                    }
                    result
                },
                || async {
                    let _ = changes::changed().await;
                },
            )
            .await
        })
        .await
    }

    async fn relay_role(
        space: String,
        name: String,
        item: String,
        value: Vec<u8>,
        request: String,
    ) -> Result<String, String> {
        let write = || {
            let mut data =
                read_write_role_space_with(&host_get, &space, &caller::identity(), &name)?;
            let id = relay(
                &mut data,
                &caller::identity(),
                &space,
                &name,
                &item,
                value.clone(),
                &request,
            )?;
            save_write_space_with(&data, &space, &|key, bytes| {
                state::put(key, bytes).map_err(|_| "state_unavailable".into())
            })?;
            Ok(id)
        };
        let id = retry_write_with(&write, &state::commit)?;
        let _ = changes::changed().await;
        Ok(id)
    }

    async fn relay_role_labelled(
        space: String,
        name: String,
        item: String,
        value: Vec<u8>,
        request: String,
        label: String,
    ) -> Result<String, String> {
        let write = || {
            let mut data =
                read_write_role_space_with(&host_get, &space, &caller::identity(), &name)?;
            let id = relay_labelled(
                &mut data,
                &caller::identity(),
                &space,
                &name,
                &item,
                value.clone(),
                &request,
                &label,
            )?;
            save_write_space_with(&data, &space, &|key, bytes| {
                state::put(key, bytes).map_err(|_| "state_unavailable".into())
            })?;
            Ok(id)
        };
        let id = retry_write_with(&write, &state::commit)?;
        let _ = changes::changed().await;
        Ok(id)
    }

    async fn declare(reads: Vec<String>, writes: Vec<String>) -> Result<(), String> {
        let write = || {
            let identity = caller::identity();
            declare_with(
                &host_get,
                &|key, bytes| state::put(key, bytes).map_err(|_| "state_unavailable".into()),
                &identity,
                reads.clone(),
                writes.clone(),
            )
        };
        retry_write_with(&write, &state::commit)?;
        let _ = changes::changed().await;
        Ok(())
    }

    async fn subject(
        space: String,
        kind: String,
        title: String,
        body: String,
        refs: Vec<String>,
    ) -> Result<String, String> {
        let write = || {
            let shared_key = if space.starts_with("shared:") {
                authorize(&space, std::slice::from_ref(&kind), true)?;
                let data = load()?;
                let meta = shared_meta(&data, &space)?;
                if meta["joined"] != true {
                    return Err("not_invited".into());
                }
                Some(owned(&meta, "own_key")?)
            } else {
                None
            };
            let mut data = read_write_space_checked_with(
                &host_get,
                &space,
                &caller::identity(),
                std::slice::from_ref(&kind),
                true,
                None,
            )?;
            if title.len() > 1024 || body.len() > 8192 {
                return Err("text_too_large".into());
            }
            // S420: a shared space's subjects travel in batches, whose kinds pass the C1 rule (8.2).
            if kind.is_empty()
                || kind.contains(':')
                || (shared_key.is_some() && !access::valid_kind(&kind))
            {
                return Err("invalid_type".into());
            }
            access::require(
                &data,
                &caller::identity(),
                &space,
                std::slice::from_ref(&kind),
                true,
            )?;
            for reference in &refs {
                if let Some(item) = array(&data, "subjects")?
                    .iter()
                    .find(|s| s["id"] == *reference)
                {
                    if item["space"] != space {
                        return Err("reference_missing".into());
                    }
                    access::require(
                        &data,
                        &caller::identity(),
                        &space,
                        &[owned(item, "kind")?],
                        false,
                    )?;
                } else if space.starts_with("shared:") {
                    let item = get_subject(reference.clone())?.ok_or("reference_missing")?;
                    if item.space != space {
                        return Err("reference_missing".into());
                    }
                    authorize(&space, &[item.kind], false)?;
                } else {
                    return Err("reference_missing".into());
                }
            }
            let id = if let Some(key) = shared_key {
                format!("{kind}:{key}.{}", next(&mut data)?)
            } else {
                format!("{kind}:{}", next(&mut data)?)
            };
            array_mut(&mut data, "subjects")?.push(json!({"id": id, "space": space, "kind": kind,
            "title": title, "body": body, "refs": refs, "origin": {"capability": caller::identity(), "space": space}}));
            save_write_space_with(&data, &space, &|key, bytes| {
                state::put(key, bytes).map_err(|_| "state_unavailable".into())
            })?;
            Ok(id)
        };
        let id = retry_write_with(&write, &state::commit)?;
        let _ = changes::changed().await;
        Ok(id)
    }

    async fn get(id: String) -> Result<Option<api::SubjectRecord>, String> {
        get_subject(id)
    }

    async fn state(
        space: String,
        subject: String,
        kind: String,
        value: Vec<u8>,
        basis: String,
        prov: api::SourceProvenance,
        voice: String,
    ) -> Result<String, String> {
        append(space, subject, kind, value, basis, prov, voice, "stated").await
    }

    async fn state_as(
        space: String,
        subject: String,
        kind: String,
        value: Vec<u8>,
        basis: String,
        prov: api::SourceProvenance,
        voice: String,
        named_mod: Option<String>,
    ) -> Result<String, String> {
        if prov.source.starts_with("agent-assisted:") {
            return Err("invalid_source".into());
        }
        let derived = direct_voice(
            &caller::who(),
            &caller::identity(),
            &voice,
            named_mod.as_deref(),
        )?;
        if space.starts_with("shared:") {
            return Err("agent_voice_not_shared".into());
        }
        let write = || {
            direct_state_as_write_with(
                &host_get,
                &|k, v| state::put(k, v).map_err(|_| "state_unavailable".into()),
                &caller::identity(),
                &space,
                &subject,
                &kind,
                &value,
                &basis,
                &prov.source,
                &voice,
                &derived,
                named_mod.as_deref(),
            )
        };
        let (id, changed) = retry_changed_write_with(&write, &state::commit)?;
        if changed {
            let _ = changes::changed().await;
        }
        Ok(id)
    }

    async fn replace_agent_set(
        space: String,
        within: String,
        kinds: Vec<String>,
        entries: Vec<api::ReplacementEntry>,
        named_mod: Option<String>,
    ) -> Result<api::ReplacementResult, String> {
        if space.starts_with("shared:") {
            return Err("agent_voice_not_shared".into());
        }
        direct_voice(
            "mod:caller",
            &caller::identity(),
            "agent",
            named_mod.as_deref(),
        )?;
        if entries.len() > 1024 {
            return Err("list_too_large".into());
        }
        let write = || {
            replace_agent_set_write_with(
                &host_get,
                &|k, v| state::put(k, v).map_err(|_| "state_unavailable".into()),
                &caller::identity(),
                &space,
                &within,
                &kinds,
                &entries,
                named_mod.as_deref(),
            )
        };
        let (result, changed) = retry_changed_write_with(&write, &state::commit)?;
        if changed {
            let _ = changes::changed().await;
        }
        Ok(result)
    }

    async fn draft(
        space: String,
        subject: String,
        kind: String,
        value: Vec<u8>,
        basis: String,
        prov: api::SourceProvenance,
        voice: String,
    ) -> Result<String, String> {
        append(space, subject, kind, value, basis, prov, voice, "draft").await
    }

    async fn retract(
        space: String,
        subject: String,
        kind: String,
        voice: String,
    ) -> Result<(), String> {
        let voice = validate_voice(&caller::who(), &caller::identity(), &voice, false)?;
        if space.starts_with("shared:") && voice != "self" {
            return Err("agent_voice_not_shared".into());
        }
        if space.starts_with("shared:") {
            authorize(&space, std::slice::from_ref(&kind), true)?;
        }
        let write = || {
            retract_write_with(
                &host_get,
                &|k, v| state::put(k, v).map_err(|_| "state_unavailable".into()),
                &caller::identity(),
                &space,
                &subject,
                &kind,
                &voice,
            )
        };
        retry_write_with(&write, &state::commit)?;
        let _ = changes::changed().await;
        Ok(())
    }

    async fn retract_as(
        space: String,
        subject: String,
        kind: String,
        voice: String,
        named_mod: Option<String>,
    ) -> Result<(), String> {
        let derived = direct_voice(
            &caller::who(),
            &caller::identity(),
            &voice,
            named_mod.as_deref(),
        )?;
        if space.starts_with("shared:") {
            return Err("agent_voice_not_shared".into());
        }
        let write = || {
            direct_retract_as_write_with(
                &host_get,
                &|k, v| state::put(k, v).map_err(|_| "state_unavailable".into()),
                &caller::identity(),
                &space,
                &subject,
                &kind,
                &voice,
                &derived,
                named_mod.as_deref(),
            )
        };
        let ((), changed) = retry_changed_write_with(&write, &state::commit)?;
        if changed {
            let _ = changes::changed().await;
        }
        Ok(())
    }

    async fn attributions(
        space: String,
        ids: Vec<String>,
    ) -> Result<Vec<api::StatementAttribution>, String> {
        if ids.len() > 1024 {
            return Err("list_too_large".into());
        }
        let data = read_space(&space)?;
        array(&data, "logs")?
            .iter()
            .filter(|entry| {
                ids.iter().any(|id| entry["id"] == *id)
                    && visible(&data, &caller::identity(), &space, entry)
            })
            .map(statement_attribution)
            .collect()
    }

    async fn current(
        space: String,
        kinds: Vec<String>,
        subjects: Option<Vec<String>>,
    ) -> Result<Vec<api::Attitude>, String> {
        if space.starts_with("shared:") {
            return shared_current(&space, &kinds, subjects.as_deref());
        }
        let data =
            read_space_checked_with(&host_get, &space, &caller::identity(), &kinds, false, None)?;
        if let Some(selected) = &subjects {
            for id in selected {
                let subject = array(&data, "subjects")?
                    .iter()
                    .find(|entry| entry["id"] == *id)
                    .ok_or("subject_missing")?;
                if subject["space"] != space {
                    return Err("subject_missing".into());
                }
                access::require(
                    &data,
                    &caller::identity(),
                    &space,
                    &[owned(subject, "kind")?],
                    false,
                )?;
            }
        }
        let mut seen = std::collections::BTreeSet::new();
        let mut out = Vec::new();
        for entry in array(&data, "logs")?.iter().rev() {
            if !visible(&data, &caller::identity(), &space, entry) {
                continue;
            }
            let kind = str_field(entry, "kind")?;
            let subject = str_field(entry, "subject")?;
            if !kinds.contains(&kind.to_string())
                || subjects
                    .as_ref()
                    .is_some_and(|s| !s.contains(&subject.to_string()))
            {
                continue;
            }
            let key = (
                owned(entry, "author")?,
                owned(entry, "voice")?,
                subject.to_string(),
                kind.to_string(),
            );
            if entry["state"] != "draft"
                && entry["state"] != "resolved"
                && seen.insert(key)
                && entry["state"] == "stated"
            {
                out.push(api_attitude(entry)?);
            }
        }
        out.reverse();
        Ok(out)
    }

    async fn history(
        space: String,
        kinds: Vec<String>,
        subjects: Option<Vec<String>>,
    ) -> Result<Vec<api::HistoryEntry>, String> {
        if space.starts_with("shared:") {
            return Ok(shared_current(&space, &kinds, subjects.as_deref())?
                .into_iter()
                .map(|attitude| api::HistoryEntry {
                    attitude,
                    status: "current".into(),
                })
                .collect());
        }
        if caller::identity() != "page"
            && kinds.iter().any(|kind| {
                kind.split_once('#')
                    .is_none_or(|(owner, _)| owner != caller::identity())
            })
        {
            return Err("kind_not_owned".into());
        }
        let data =
            read_space_checked_with(&host_get, &space, &caller::identity(), &kinds, false, None)?;
        history::history(
            &data,
            &caller::identity(),
            &space,
            &kinds,
            subjects.as_deref(),
        )?
        .into_iter()
        .map(|(entry, status)| {
            Ok(api::HistoryEntry {
                attitude: api_attitude(&entry)?,
                status: status.into(),
            })
        })
        .collect()
    }

    async fn drafts(space: String) -> Result<Vec<api::Attitude>, String> {
        let data = read_space(&space)?;
        access::require(&data, &caller::identity(), &space, &[], false)?;
        array(&data, "logs")?
            .iter()
            .filter(|e| e["state"] == "draft" && visible(&data, &caller::identity(), &space, e))
            .map(api_attitude)
            .collect()
    }

    async fn claim(space: String, worklist: String, item: String, ttl: u64) -> Result<(), String> {
        let write = || {
            claim_write_with(
                &host_get,
                &|k, v| state::put(k, v).map_err(|_| "state_unavailable".into()),
                &caller::identity(),
                &space,
                &worklist,
                &item,
                ttl,
                now_ms()?,
            )
        };
        retry_write_with(&write, &state::commit)?;
        let _ = changes::changed().await;
        Ok(())
    }

    async fn claims(space: String) -> Result<Vec<api::ClaimRecord>, String> {
        let data = read_space(&space)?;
        access::require(&data, &caller::identity(), &space, &[], false)?;
        let now = now_ms()?;
        array(&data, "claims")?
            .iter()
            .filter(|c| {
                c["space"] == space
                    && claim_active(c, now)
                    && c["worklist"].as_str().is_some_and(|kind| {
                        access::can_read(&data, &caller::identity(), &space, kind)
                    })
                    && claim_item_kind(&data, c, &space).is_some_and(|kind| {
                        access::can_read(&data, &caller::identity(), &space, kind)
                    })
            })
            .map(|c| {
                Ok(api::ClaimRecord {
                    worklist: owned(c, "worklist")?,
                    item: owned(c, "item")?,
                    holder: owned(c, "holder")?,
                    expires: c["expires"].as_u64().ok_or("corrupt_store")?,
                })
            })
            .collect()
    }
}

fn has_current_self_statement(
    data: &Data,
    space: &str,
    subject: &str,
    kind: &str,
) -> Result<bool, String> {
    Ok(array(data, "logs")?
        .iter()
        .rev()
        .find(|entry| {
            entry["space"] == space
                && entry["subject"] == subject
                && entry["kind"] == kind
                && entry["author"] == "self"
                && entry["voice"] == "self"
                && (entry["state"] == "stated" || entry["state"] == "retracted")
        })
        .is_some_and(|entry| entry["state"] == "stated"))
}

fn resolve_drafts(
    data: &mut Data,
    space: &str,
    decisions: Vec<owner::DraftDecision>,
) -> Result<(), String> {
    // Validate the entire list before changing a log entry. A confirmed draft in
    // this list counts as current for a later decision on the same pair.
    let mut planned_current: HashMap<(String, String), bool> = HashMap::new();
    let mut seen_ids = HashSet::new();
    let mut next_id = data["next"].as_u64().ok_or("corrupt_store")?;
    let mut ready = Vec::with_capacity(decisions.len());
    for decision in decisions {
        if !seen_ids.insert(decision.id.clone()) {
            return Err("draft_missing".into());
        }
        let index = array(data, "logs")?
            .iter()
            .position(|e| e["id"] == decision.id && e["space"] == space && e["state"] == "draft")
            .ok_or("draft_missing")?;
        let draft = &array(data, "logs")?[index];
        if decision.action != "confirm" && decision.action != "replace" && decision.action != "drop"
        {
            return Err("invalid_action".into());
        }
        if decision.action != "drop" {
            let pair = (owned(draft, "subject")?, owned(draft, "kind")?);
            let current = match planned_current.get(&pair) {
                Some(current) => *current,
                None => has_current_self_statement(data, space, &pair.0, &pair.1)?,
            };
            if decision.action == "confirm" && current {
                return Err("self_statement_exists".into());
            }
            planned_current.insert(pair, true);
            next_id = next_id.checked_add(1).ok_or("id_exhausted")?;
        }
        let value = if decision.action == "drop" {
            None
        } else {
            Some(decision.value.unwrap_or(bytes(draft, "value")?))
        };
        ready.push((index, owned(draft, "id")?, value));
    }
    for (index, draft_id, value) in ready {
        let draft = array(data, "logs")?[index].clone();
        array_mut(data, "logs")?[index]["state"] = json!("resolved");
        if let Some(value) = value {
            let mut stated = draft;
            let seq = next(data)?;
            stated["id"] = json!(format!("a:{seq}"));
            stated["seq"] = json!(seq);
            stated["state"] = json!("stated");
            stated["author"] = json!("self");
            stated["voice"] = json!("self");
            stated["value"] = json!(value);
            stated["prov"]["source"] = json!(format!("agent-assisted:{draft_id}"));
            array_mut(data, "logs")?.push(stated);
        }
    }
    Ok(())
}

fn access_list(value: &Data) -> Result<Vec<String>, String> {
    value
        .as_array()
        .ok_or("corrupt_store")?
        .iter()
        .map(|item| {
            item.as_str()
                .map(str::to_string)
                .ok_or("corrupt_store".into())
        })
        .collect()
}

fn access_list_or_empty(value: &Data) -> Result<Vec<String>, String> {
    if value.is_null() {
        Ok(Vec::new())
    } else {
        access_list(value)
    }
}

fn check_join_convener(
    followed: &[followed_keys::FollowedKey],
    convener: &str,
) -> Result<(), String> {
    let entry = followed
        .iter()
        .find(|entry| entry.key == convener)
        .ok_or("member_not_followed")?;
    if entry.compromised {
        return Err("compromised".into());
    }
    if entry.location.is_none() {
        return Err("no_location".into());
    }
    Ok(())
}

fn join_write_with(
    get: &StateReader<'_>,
    put: &StateWriter<'_>,
    invite: &str,
    convener: &str,
    own: &str,
    followed: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    followed()?;
    let mut data = load_with(get)?;
    if data["shared_spaces"][invite].is_object() {
        return Err("space_exists".into());
    }
    data["shared_spaces"][invite] = json!({"title":"","convener":convener,"own_key":own,"asker":null,"joined":false,"members":[],"last_check":{}});
    save_with(&data, put)
}

fn draft_dates(data: &Data, space: &str) -> Result<Vec<owner::DraftDate>, String> {
    let logs = array(data, "logs")?;
    let mut current: HashMap<(&str, &str), bool> = HashMap::new();
    for entry in logs {
        if entry["space"] == space
            && entry["author"] == "self"
            && entry["voice"] == "self"
            && (entry["state"] == "stated" || entry["state"] == "retracted")
            && let (Some(subject), Some(kind)) = (entry["subject"].as_str(), entry["kind"].as_str())
        {
            current.insert((subject, kind), entry["state"] == "stated");
        }
    }
    logs.iter()
        .filter(|entry| entry["space"] == space && entry["state"] == "draft")
        .map(|entry| {
            Ok(owner::DraftDate {
                id: owned(entry, "id")?,
                drafted_at: entry["drafted_at"].as_u64(),
                replaces_self: current
                    .get(&(str_field(entry, "subject")?, str_field(entry, "kind")?))
                    .copied()
                    .unwrap_or(false),
            })
        })
        .collect()
}

impl owner::Guest for Mod {
    async fn self_identity() -> Result<String, String> {
        if !page_caller(&caller::who(), &caller::identity()) {
            return Err("owner_only".into());
        }
        host_caller::self_identity().map_err(|_| "identity_unavailable".into())
    }
    async fn draft_dates(space: String) -> Result<Vec<owner::DraftDate>, String> {
        if !page_caller(&caller::who(), &caller::identity()) {
            return Err("owner_only".into());
        }
        draft_dates(&read_space(&space)?, &space)
    }
    async fn followed() -> Result<Vec<owner::FollowedKey>, String> {
        if caller::identity() != "page" {
            return Err("owner_only".into());
        }
        Ok(followed_list()?
            .into_iter()
            .map(|key| owner::FollowedKey {
                key: key.key,
                location: key.location,
                compromised: key.compromised,
            })
            .collect())
    }
    async fn create_shared(
        title: String,
        nonce: String,
        mut members: Vec<String>,
    ) -> Result<String, String> {
        if caller::identity() != "page" {
            return Err("owner_only".into());
        }
        if nonce.len() != 32
            || !nonce
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err("nonce_invalid".into());
        }
        if title.is_empty() || title.len() > 1024 {
            return Err("form".into());
        }
        let own = own_public_key()?;
        let space = format!("shared:{own}.{nonce}");
        let mut data = load()?;
        let base = data.clone();
        if data["shared_spaces"][&space].is_object() {
            return Err("space_exists".into());
        }
        members.sort();
        members.dedup();
        if members.len() > 15 || members.contains(&own) {
            return Err("too_many_members".into());
        }
        let followed = followed_list()?;
        validate_proposed_members(&members, &followed)?;
        let batch = sharing::Batch {
            space: space.clone(),
            author: own.clone(),
            seq: 1,
            roster: Some((title.clone(), members.clone())),
            subjects: vec![],
            attitudes: vec![],
        };
        let bytes = sign_batch(&batch).await?;
        let asker = sharing::decode_file(&bytes).map_err(str::to_string)?.asker;
        data["shared_spaces"][&space] = json!({"title":title,"convener":own,"own_key":own,"asker":asker,"joined":true,"members":members,"last_check":{own.clone(): {"state":"shared","reason":null,"seen":seen_ms()}}});
        commit_signed_batch(
            &base,
            &data,
            &batch_key(&space, &own),
            &bytes,
            &members,
            &members,
        )?;
        let _written = publish_bytes(&space, &bytes);
        let _ = changes::changed().await;
        Ok(space)
    }
    async fn invite(space: String, members: Vec<String>) -> Result<owner::SharedBatch, String> {
        if caller::identity() != "page" {
            return Err("owner_only".into());
        }
        let mut data = load()?;
        let base = data.clone();
        let meta = shared_meta(&data, &space)?;
        let own = meta["own_key"].as_str().ok_or("corrupt_store")?;
        if meta["convener"] != own {
            return Err("not_convener".into());
        }
        let (previous, _) = held_file(&space, own)?.ok_or("not_shared")?;
        let (title, earlier) = previous.roster.as_ref().ok_or("corrupt_store")?;
        let mut roster = earlier.clone();
        let followed = followed_list()?;
        let proposed_members = members.clone();
        validate_proposed_members(&proposed_members, &followed)?;
        for key in members {
            roster.push(key);
        }
        roster.sort();
        roster.dedup();
        roster = safe_roster(&roster, &followed);
        if roster.len() > 15 || roster.contains(&own.to_string()) {
            return Err("too_many_members".into());
        }
        let batch = sharing::Batch {
            space: space.clone(),
            author: own.into(),
            seq: previous.seq.checked_add(1).ok_or("form")?,
            roster: Some((title.clone(), roster.clone())),
            subjects: previous.subjects,
            attitudes: previous.attitudes,
        };
        let bytes = sign_batch(&batch).await?;
        data["shared_spaces"][&space]["members"] = json!(roster);
        data["shared_spaces"][&space]["last_check"][own] =
            json!({"state":"shared","reason":null,"seen":seen_ms()});
        commit_signed_batch(
            &base,
            &data,
            &batch_key(&space, own),
            &bytes,
            &proposed_members,
            &roster,
        )?;
        let written = publish_bytes(&space, &bytes);
        let _ = changes::changed().await;
        Ok(owner::SharedBatch {
            seq: batch.seq,
            bytes: u32::try_from(bytes.len()).map_err(|_| "form")?,
            written,
        })
    }
    async fn join(invite: String) -> Result<String, String> {
        if caller::identity() != "page" {
            return Err("owner_only".into());
        }
        let (convener, nonce) = invite
            .strip_prefix("shared:")
            .and_then(|part| part.split_once('.'))
            .ok_or("invite_invalid")?;
        if sharing::decode_key(convener).is_err()
            || nonce.len() != 32
            || !nonce
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err("invite_invalid".into());
        }
        let own = own_public_key()?;
        let write = || {
            join_write_with(
                &host_get,
                &|key, bytes| state::put(key, bytes).map_err(|_| "state_unavailable".into()),
                &invite,
                convener,
                &own,
                &|| check_join_convener(&followed_list()?, convener),
            )
        };
        retry_write_with(&write, &state::commit)?;
        Ok(invite)
    }
    async fn offer(space: String, bytes: Vec<u8>) -> Result<String, String> {
        if caller::identity() != "page" {
            return Err("owner_only".into());
        }
        let followed = followed_list()?
            .into_iter()
            .map(|entry| (entry.key, entry.compromised))
            .collect::<Vec<_>>();
        ingest(space, bytes, None, &followed).await
    }
    async fn publish(space: String) -> Result<owner::SharedBatch, String> {
        if caller::identity() != "page" {
            return Err("owner_only".into());
        }
        let data = load()?;
        let meta = shared_meta(&data, &space)?;
        let own = meta["own_key"].as_str().ok_or("corrupt_store")?;
        let (batch, bytes) = held_file(&space, own)?.ok_or("nothing_signed")?;
        if let Some((_, members)) = &batch.roster {
            check_publish_roster(members, &followed_list()?)?;
        }
        let written = publish_bytes(&space, &bytes);
        Ok(owner::SharedBatch {
            seq: batch.seq,
            bytes: u32::try_from(bytes.len()).map_err(|_| "form")?,
            written,
        })
    }
    async fn retract(space: String, id: String) -> Result<(), String> {
        if !page_caller(&caller::who(), &caller::identity()) {
            return Err("owner_only".into());
        }
        let write = || {
            let mut data = read_write_space_with(&host_get, &space, &caller::identity())?;
            let logs = array(&data, "logs")?;
            let entry = logs
                .iter()
                .find(|row| row["id"] == id && row["space"] == space)
                .ok_or("attitude_missing")?;
            if entry["author"] != "self" || entry["state"] != "stated" {
                return Err("attitude_missing".into());
            }
            let subject = owned(entry, "subject")?;
            let kind = owned(entry, "kind")?;
            let voice = owned(entry, "voice")?;
            let current = logs.iter().rev().find(|row| {
                row["space"] == space
                    && row["subject"] == subject
                    && row["kind"] == kind
                    && row["author"] == "self"
                    && row["voice"] == voice
                    && (row["state"] == "stated" || row["state"] == "retracted")
            });
            if current.is_none_or(|row| row["id"] != id) {
                return Err("attitude_missing".into());
            }
            let seq = next(&mut data)?;
            array_mut(&mut data, "logs")?.push(json!({"id": format!("a:{seq}"), "space": space,
            "subject": subject, "kind": kind, "voice": voice, "author": "self",
            "seq": seq, "state": "retracted", "value": [],
            "prov": {"capability": "page", "space": space, "source": "retraction"}}));
            save_write_space_with(&data, &space, &|key, bytes| {
                state::put(key, bytes).map_err(|_| "state_unavailable".into())
            })?;
            Ok(())
        };
        retry_write_with(&write, &state::commit)?;
        let _ = changes::changed().await;
        Ok(())
    }
    async fn enable_role(
        space: String,
        identity: String,
        name: String,
        enabled: bool,
    ) -> Result<(), String> {
        if caller::identity() != "page" {
            return Err("owner_only".into());
        }
        let write = || {
            let mut data = load()?;
            let role = &data["roles"][&identity][&name];
            if !role.is_object() {
                return Err("role_missing".into());
            }
            if enabled {
                access::require(
                    &data,
                    &identity,
                    &space,
                    &[owned(role, "worklist")?, owned(role, "item_kind")?],
                    false,
                )?;
                access::require(
                    &data,
                    &identity,
                    &space,
                    &[owned(role, "worklist")?, owned(role, "output_kind")?],
                    true,
                )?;
            }
            if enabled {
                data["role_enabled"][&identity][&space][&name] = json!(true);
            } else {
                roles::disable(&mut data, &identity, &space, &name);
            }
            save(&data)?;
            Ok(())
        };
        retry_write_with(&write, &state::commit)?;
        let _ = changes::changed().await;
        Ok(())
    }

    async fn demo_space(space: String, enabled: bool) -> Result<(), String> {
        if caller::identity() != "page" {
            return Err("owner_only".into());
        }
        if space.is_empty() {
            return Err("invalid_space".into());
        }
        let write = || {
            let mut data = load()?;
            data["demo_spaces"][&space] = json!(enabled);
            save(&data)
        };
        retry_write_with(&write, &state::commit)?;
        let _ = changes::changed().await;
        Ok(())
    }

    async fn replay(
        space: String,
        identity: String,
        name: String,
        item: String,
        value: Vec<u8>,
    ) -> Result<String, String> {
        if caller::identity() != "page" {
            return Err("owner_only".into());
        }
        let write = || {
            let mut data = read_write_space_with(&host_get, &space, &caller::identity())?;
            if data["demo_spaces"][&space] != true {
                return Err("not_demo_space".into());
            }
            include_identity_grants(&mut data, &host_get, &identity)?;
            let role = data["roles"][&identity][&name].clone();
            if !role.is_object() {
                return Err("role_missing".into());
            }
            let id = role_attitude(
                &mut data,
                &space,
                &identity,
                &name,
                &item,
                &role,
                value.clone(),
                "recorded",
            )?;
            save_write_space_with(&data, &space, &|key, bytes| {
                state::put(key, bytes).map_err(|_| "state_unavailable".into())
            })?;
            Ok(id)
        };
        let id = retry_write_with(&write, &state::commit)?;
        let _ = changes::changed().await;
        Ok(id)
    }
    async fn access(space: String) -> Result<Vec<owner::AccessRecord>, String> {
        if caller::identity() != "page" {
            return Err("owner_only".into());
        }
        let data = load()?;
        let mut rows = Vec::new();
        let declarations = data["declarations"].as_object().ok_or("corrupt_store")?;
        for (identity, declaration) in declarations {
            let approval = &data["approvals"][identity][&space];
            rows.push(owner::AccessRecord {
                identity: identity.clone(),
                declared_reads: access_list(&declaration["reads"])?,
                declared_writes: access_list(&declaration["writes"])?,
                approved_reads: access_list_or_empty(&approval["reads"])?,
                approved_writes: access_list_or_empty(&approval["writes"])?,
            });
        }
        Ok(rows)
    }

    async fn self_state_access(space: String) -> Result<Vec<String>, String> {
        if !page_caller(&caller::who(), &caller::identity()) {
            return Err("owner_only".into());
        }
        let data = load()?;
        let declarations = data["declarations"].as_object().ok_or("corrupt_store")?;
        Ok(declarations
            .keys()
            .filter(|identity| data["approvals"][*identity][&space]["self_state"] == true)
            .cloned()
            .collect())
    }

    async fn approve(
        space: String,
        identity: String,
        reads: Vec<String>,
        writes: Vec<String>,
    ) -> Result<(), String> {
        if caller::identity() != "page" {
            return Err("owner_only".into());
        }
        let write = || {
            let mut data = load()?;
            access::approve(&mut data, &identity, &space, reads.clone(), writes.clone())?;
            save(&data)
        };
        retry_write_with(&write, &state::commit)?;
        let _ = changes::changed().await;
        Ok(())
    }

    async fn allow_self_state(space: String, identity: String) -> Result<(), String> {
        if !page_caller(&caller::who(), &caller::identity()) {
            return Err("owner_only".into());
        }
        let write = || {
            let mut data = load()?;
            access::allow_self_state(&mut data, &identity, &space)?;
            save(&data)
        };
        retry_write_with(&write, &state::commit)?;
        let _ = changes::changed().await;
        Ok(())
    }

    async fn withdraw(space: String, identity: String) -> Result<(), String> {
        if caller::identity() != "page" {
            return Err("owner_only".into());
        }
        let write = || {
            let mut data = load()?;
            let grants = data["approvals"][&identity]
                .as_object_mut()
                .ok_or("not_granted")?;
            grants.remove(&space);
            roles::withdraw(&mut data, &identity, &space);
            save(&data)?;
            Ok(())
        };
        retry_write_with(&write, &state::commit)?;
        let _ = changes::changed().await;
        Ok(())
    }

    async fn remove(identity: String) -> Result<(), String> {
        if caller::identity() != "page" {
            return Err("owner_only".into());
        }
        let write = || {
            let mut data = load()?;
            access::remove(&mut data, &identity)?;
            roles::remove(&mut data, &identity);
            save(&data)
        };
        retry_write_with(&write, &state::commit)?;
        let _ = changes::changed().await;
        Ok(())
    }

    async fn confirm(space: String, decisions: Vec<owner::DraftDecision>) -> Result<(), String> {
        if !page_caller(&caller::who(), &caller::identity()) {
            return Err("owner_only".into());
        }
        let write = || {
            let mut data = read_write_space_with(&host_get, &space, &caller::identity())?;
            resolve_drafts(&mut data, &space, decisions.clone())?;
            save_write_space_with(&data, &space, &|key, bytes| {
                state::put(key, bytes).map_err(|_| "state_unavailable".into())
            })
        };
        retry_write_with(&write, &state::commit)?;
        let _ = changes::changed().await;
        Ok(())
    }
}

fn share_scope(
    data: &Data,
    space: &str,
    identity: &str,
    previous: Option<&sharing::Batch>,
    changes: &[sharing_api::ShareChange],
) -> Result<std::collections::BTreeSet<String>, String> {
    let scope = if identity == "page" {
        let mut all = std::collections::BTreeSet::new();
        for entry in array(data, "subjects")? {
            if entry["space"] == space {
                all.insert(owned(entry, "kind")?);
            }
        }
        for entry in array(data, "logs")? {
            if entry["space"] == space {
                all.insert(owned(entry, "kind")?);
            }
        }
        for change in changes {
            let kind = match change {
                sharing_api::ShareChange::State(item) => &item.kind,
                sharing_api::ShareChange::Retract(item) => &item.kind,
            };
            all.insert(kind.clone());
        }
        if let Some(batch) = previous {
            for entry in &batch.attitudes {
                all.insert(entry.kind.clone());
            }
            for entry in &batch.subjects {
                all.insert(entry.kind.clone());
            }
        }
        all
    } else {
        access_list_or_empty(&data["approvals"][identity][space]["writes"])?
            .into_iter()
            .collect()
    };
    if identity != "page" && scope.is_empty() {
        return Err("not_granted".into());
    }
    Ok(scope)
}

fn retained_outside_scope(
    previous: Option<&sharing::Batch>,
    scope: &std::collections::BTreeSet<String>,
) -> (Vec<sharing::Subject>, Vec<sharing::Attitude>) {
    previous.map_or_else(
        || (Vec::new(), Vec::new()),
        |batch| {
            (
                batch
                    .subjects
                    .iter()
                    .filter(|item| !scope.contains(&item.kind))
                    .cloned()
                    .collect(),
                batch
                    .attitudes
                    .iter()
                    .filter(|item| !scope.contains(&item.kind))
                    .cloned()
                    .collect(),
            )
        },
    )
}

fn share_roster(
    previous: Option<&sharing::Batch>,
    followed: &dyn Fn() -> Result<Vec<followed_keys::FollowedKey>, String>,
) -> Result<Option<(String, Vec<String>)>, String> {
    let Some((title, members)) = previous.and_then(|batch| batch.roster.as_ref()) else {
        return Ok(None);
    };
    Ok(Some((title.clone(), safe_roster(members, &followed()?))))
}

impl sharing_api::Guest for Mod {
    async fn spaces() -> Result<Vec<String>, String> {
        let data = load()?;
        let mut spaces = Vec::new();
        if let Some(all) = data["shared_spaces"].as_object() {
            for space in all.keys() {
                if shared_readable(&data, space).is_ok() {
                    spaces.push(space.clone());
                }
            }
        }
        Ok(spaces)
    }
    async fn members(space: String) -> Result<sharing_api::SpaceInfo, String> {
        let data = load()?;
        shared_readable(&data, &space)?;
        member_info(&space, &shared_meta(&data, &space)?)
    }
    async fn refresh(space: String) -> Result<sharing_api::SpaceInfo, String> {
        let data = load()?;
        shared_readable(&data, &space)?;
        let followed = followed_list()?;
        let trust = followed
            .iter()
            .map(|entry| (entry.key.clone(), entry.compromised))
            .collect::<Vec<_>>();
        let meta = shared_meta(&data, &space)?;
        let mut keys = vec![owned(&meta, "convener")?];
        keys.extend(access_list_or_empty(&meta["members"])?);
        let own = owned(&meta, "own_key")?;
        let mut outcomes = Vec::new();
        for key in keys {
            if key == own || meta["last_check"][&key]["state"] == "excluded" {
                continue;
            }
            let outcome = match fetch_plan(&key, &followed) {
                Ok(()) => fetch_member(&space, &key, &trust).await,
                Err(error) => Err(error),
            };
            outcomes.push((key, outcome));
        }
        let before_write = load()?;
        let write = || {
            let readable = |data: Data| {
                shared_readable(&data, &space)?;
                Ok(data)
            };
            refresh_write_with(
                &host_get,
                &|key, bytes| state::put(key, bytes).map_err(|_| "state_unavailable".into()),
                &space,
                &outcomes,
                &readable,
            )
        };
        let result = retry_write_with(&write, &state::commit)?;
        let after_write = load().ok();
        for (key, outcome) in &outcomes {
            if matches!(outcome, Err(code) if matches!(code.as_str(), "equivocation" | "compromised"))
                && before_write["shared_spaces"][&space]["last_check"][key]["state"] != "excluded"
                && after_write.as_ref().is_some_and(|data| {
                    data["shared_spaces"][&space]["last_check"][key]["state"] == "excluded"
                })
                && held_file_with(&host_get, &space, key)
                    .ok()
                    .flatten()
                    .is_some()
            {
                let _ = changes::changed().await;
                break;
            }
        }
        result
    }
    async fn pending(space: String, kinds: Vec<String>) -> Result<Vec<api::Attitude>, String> {
        authorize(&space, &kinds, false)?;
        let data = load()?;
        let meta = shared_meta(&data, &space)?;
        let own = owned(&meta, "own_key")?;
        let previous = held_file(&space, &own)?.map(|(batch, _)| batch);
        pending_rows(
            &data,
            &space,
            &kinds,
            previous.as_ref(),
            &read_access()?,
            &caller::identity(),
            &|subject| subject_kind(&data, &space, subject).ok(),
        )
    }
    async fn share(
        space: String,
        changes: Vec<sharing_api::ShareChange>,
    ) -> Result<sharing_api::SharedBatch, String> {
        let mut data = load()?;
        let base = data.clone();
        let meta = shared_meta(&data, &space)?;
        if meta["joined"] != true {
            return Err("not_invited".into());
        }
        let own = owned(&meta, "own_key")?;
        let identity = caller::identity();
        let previous = held_file(&space, &own)?.map(|(batch, _)| batch);
        let scope = share_scope(&data, &space, &identity, previous.as_ref(), &changes)?;
        for change in changes {
            let (subject, kind, value, basis, source, state_name) = match change {
                sharing_api::ShareChange::State(item) => (
                    item.subject,
                    item.kind,
                    item.value,
                    item.basis,
                    item.source,
                    "stated",
                ),
                sharing_api::ShareChange::Retract(item) => (
                    item.subject,
                    item.kind,
                    Vec::new(),
                    "opinion".into(),
                    "retraction".into(),
                    "retracted",
                ),
            };
            if !scope.contains(&kind) {
                return Err("not_granted".into());
            }
            authorize(&space, std::slice::from_ref(&kind), true)?;
            if !access::valid_kind(&kind) {
                return Err("invalid_kind".into());
            }
            if value.len() > 4096 || (basis != "opinion" && basis != "assessment") {
                return Err("form".into());
            }
            if let Some(local) = array(&data, "subjects")?
                .iter()
                .find(|item| item["id"] == subject && item["space"] == space)
            {
                authorize(&space, &[owned(local, "kind")?], false)?;
            } else {
                let subject_record = get_subject(subject.clone())?.ok_or("subject_missing")?;
                if subject_record.space != space {
                    return Err("subject_missing".into());
                }
            }
            let seq = next(&mut data)?;
            array_mut(&mut data, "logs")?.push(json!({"id":format!("a:{seq}"),"space":space,"author":"self","voice":"self","subject":subject,"kind":kind,"value":value,"basis":basis,"prov":{"capability":identity,"space":space,"source":source},"seq":seq,"state":state_name}));
        }
        let (mut subjects, mut attitudes) = retained_outside_scope(previous.as_ref(), &scope);
        for item in array(&data, "subjects")? {
            if item["space"] != space {
                continue;
            }
            let kind = owned(item, "kind")?;
            if !scope.contains(&kind) {
                continue;
            }
            let id = owned(item, "id")?;
            if !id.starts_with(&format!("{kind}:{own}.")) {
                continue;
            }
            subjects.push(sharing::Subject {
                id,
                kind,
                title: owned(item, "title")?,
                body: owned(item, "body")?,
                refs: access_list_or_empty(&item["refs"])?,
                capability: owned(&item["origin"], "capability")?,
            });
        }
        subjects.sort_by(|a, b| a.id.cmp(&b.id));
        let mut found = std::collections::BTreeSet::new();
        for entry in array(&data, "logs")?.iter().rev() {
            if entry["space"] != space || entry["voice"] != "self" || entry["author"] != "self" {
                continue;
            }
            let kind = owned(entry, "kind")?;
            if !scope.contains(&kind) {
                continue;
            }
            let subject = owned(entry, "subject")?;
            if !found.insert((subject.clone(), kind.clone())) || entry["state"] != "stated" {
                continue;
            }
            attitudes.push(sharing::Attitude {
                voice: "self".into(),
                subject,
                kind,
                value: bytes(entry, "value")?,
                basis: if entry["basis"] == "opinion" { 0 } else { 1 },
                capability: owned(&entry["prov"], "capability")?,
                source: owned(&entry["prov"], "source")?,
            });
        }
        attitudes
            .sort_by(|a, b| (&a.voice, &a.subject, &a.kind).cmp(&(&b.voice, &b.subject, &b.kind)));
        let next_seq = previous
            .as_ref()
            .map_or(Ok(1), |batch| batch.seq.checked_add(1).ok_or("form"))?;
        let roster = share_roster(previous.as_ref(), &followed_list)?;
        let batch = sharing::Batch {
            space: space.clone(),
            author: own.clone(),
            seq: next_seq,
            roster: roster.clone(),
            subjects,
            attitudes,
        };
        let file = sign_batch(&batch).await?;
        data["shared_spaces"][&space]["last_check"][&own] =
            json!({"state":"shared","reason":null,"seen":seen_ms()});
        if let Some((_, keys)) = &roster {
            data["shared_spaces"][&space]["members"] = json!(keys);
        }
        let checked_members = roster.as_ref().map_or(&[][..], |(_, keys)| keys.as_slice());
        commit_signed_batch(
            &base,
            &data,
            &batch_key(&space, &own),
            &file,
            &[],
            checked_members,
        )?;
        let written = publish_bytes(&space, &file);
        let _ = changes::changed().await;
        Ok(sharing_api::SharedBatch {
            seq: batch.seq,
            bytes: u32::try_from(file.len()).map_err(|_| "form")?,
            written,
        })
    }
}

export!(Mod);

#[cfg(test)]
mod usersim_s590 {
    use super::*;
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    const ALICE: &str = "8iybxo9eeqriirizbkuw4g56z1qjomgxf5njpdgy3ik9nkzwcagy";
    const BOB: &str = "47pjoycnsrfmxikm95jh13y88e8qnhzu5kungjpxyepgt7a8krpy";
    const CLEO: &str = "9teh5dundno48dprx5eyrc8omyrbp5euze3o8mn77qetk1rooy1o";
    const SPACE: &str = "shared:8iybxo9eeqriirizbkuw4g56z1qjomgxf5njpdgy3ik9nkzwcagy.00112233445566778899aabbccddeeff";
    type Store = RefCell<BTreeMap<String, Vec<u8>>>;

    fn home_with_bob_held() -> (Store, Vec<(String, bool)>) {
        let kinds = ["local/rating#rating.item", "local/rating#rating.score"];
        let mut initial = load_with(&|_| Ok(None)).expect("state");
        initial["shared_spaces"][SPACE] = json!({"title":"","convener":ALICE,"own_key":CLEO,"asker":null,"joined":false,"members":[],"last_check":{}});
        initial["declarations"]["local/reader"] = json!({"reads":kinds,"writes":[]});
        initial["approvals"]["local/reader"][SPACE] = json!({"reads":kinds,"writes":[]});
        let c = RefCell::new(BTreeMap::new());
        save_with(&initial, &|k, b| {
            c.borrow_mut().insert(k.into(), b.to_vec());
            Ok(())
        })
        .expect("save");
        let trust = vec![(ALICE.to_string(), false), (BOB.to_string(), false)];
        for bytes in [
            sharing::goldens::CONVENER_1.as_slice(),
            sharing::goldens::MEMBER_1.as_slice(),
        ] {
            assert_eq!(
                ingest_write_with(
                    &|k| Ok(c.borrow().get(k).cloned()),
                    &|k, b| {
                        c.borrow_mut().insert(k.into(), b.to_vec());
                        Ok(())
                    },
                    SPACE,
                    bytes,
                    None,
                    &trust
                ),
                Ok(Ok("accepted".into()))
            );
        }
        (c, trust)
    }
    fn changes(c: &Store, m: Option<&str>) -> (String, Vec<String>, bool, Value) {
        let d = load_with(&|k| Ok(c.borrow().get(k).cloned())).expect("state");
        let s = changed_spaces_from(&d, "local/reader", m).expect("changes");
        (
            s.marker,
            s.spaces,
            s.reread_all,
            d["shared_spaces"][SPACE]["last_check"][BOB]["state"].clone(),
        )
    }

    #[test]
    fn regress_s590_equivocation_exclusion_reported() {
        let (c, trust) = home_with_bob_held();
        let m = changes(&c, None).0;
        assert_eq!(
            ingest_write_with(
                &|k| Ok(c.borrow().get(k).cloned()),
                &|k, b| {
                    c.borrow_mut().insert(k.into(), b.to_vec());
                    Ok(())
                },
                SPACE,
                sharing::goldens::MEMBER_1_EQUIVOCAL,
                None,
                &trust
            ),
            Ok(Err("equivocation".into()))
        );
        let (_, spaces, reread, bob) = changes(&c, Some(&m));
        assert_eq!(bob, json!("excluded"));
        assert!(
            reread || spaces == [SPACE],
            "Bob's held batch left api.current, changed-spaces omits the space: {spaces:?}"
        );
    }

    #[test]
    fn regress_s590_refresh_compromised_exclusion_reported() {
        let (c, _) = home_with_bob_held();
        let m = changes(&c, None).0;
        let r = refresh_write_with(
            &|k| Ok(c.borrow().get(k).cloned()),
            &|k, b| {
                c.borrow_mut().insert(k.into(), b.to_vec());
                Ok(())
            },
            SPACE,
            &[(BOB.into(), Err("compromised".into()))],
            &|d| Ok(d),
        );
        assert!(matches!(r, Ok(Ok(_))), "{r:?}");
        let (_, spaces, reread, bob) = changes(&c, Some(&m));
        assert_eq!(bob, json!("excluded"));
        assert!(
            reread || spaces == [SPACE],
            "refresh excluded compromised Bob, changed-spaces omits the space: {spaces:?}"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::collections::BTreeMap;

    #[test]
    fn regress_s646_agent_state_as_reads_once_per_attempt() {
        let who = "local/rating";
        let item = "local/rating#subject.item";
        let score = "local/rating#rating.score";
        let mut data = json!({"next":1,"subjects":[{"id":"x","space":"s","kind":item,"refs":[]}],
            "logs":[],"claims":[],"declarations":{},"approvals":{}});
        access::declare(&mut data, who, vec![item.into()], vec![score.into()]).unwrap();
        access::approve(&mut data, who, "s", vec![item.into()], vec![score.into()]).unwrap();
        let store = RefCell::new(BTreeMap::<String, Vec<u8>>::new());
        let put = |k: &str, b: &[u8]| {
            store.borrow_mut().insert(k.into(), b.to_vec());
            Ok(())
        };
        save_with(&data, &put).unwrap();
        let reads = Cell::new(0);
        let get = |k: &str| {
            reads.set(reads.get() + 1);
            Ok(store.borrow().get(k).cloned())
        };
        let v = "agent:local/rating";
        agent_state_as_write_with(
            &get,
            &put,
            who,
            "s",
            "x",
            score,
            &[1],
            "opinion",
            "d",
            v,
            None,
        )
        .unwrap();
        assert_eq!(reads.get(), 4, "changing state-as");
        reads.set(0);
        agent_retract_as_write_with(&get, &put, who, "s", "x", score, v, None).unwrap();
        assert_eq!(reads.get(), 4, "changing retract-as");
    }

    #[test]
    fn adv_s646_first_ref_oracle_on_unreadable_subject() {
        let who = "local/rating";
        let item = "local/rating#subject.item";
        let hidden = "local/other#subject.secret";
        let score = "local/rating#rating.score";
        let mut data = json!({"next": 1, "subjects": [
            {"id":"root", "space":"s", "kind":item, "refs":[]},
            {"id":"child", "space":"s", "kind":hidden, "refs":["root"]},
            {"id":"stranger", "space":"s", "kind":hidden, "refs":[]}
        ], "logs":[], "claims":[], "declarations":{}, "approvals":{}});
        access::declare(
            &mut data,
            who,
            vec![item.into(), hidden.into()],
            vec![score.into()],
        )
        .unwrap();
        access::approve(&mut data, who, "s", vec![item.into()], vec![score.into()]).unwrap();
        let entry = |subject: &str| api::ReplacementEntry {
            subject: subject.into(),
            kind: score.into(),
            value: vec![1],
            basis: "opinion".into(),
            prov: api::SourceProvenance {
                source: "direct".into(),
            },
        };
        let kinds = vec![score.into()];
        let child =
            replace_agent_set_in_data(&mut data, who, "s", "root", &kinds, &[entry("child")], None)
                .err();
        let stranger = replace_agent_set_in_data(
            &mut data,
            who,
            "s",
            "root",
            &kinds,
            &[entry("stranger")],
            None,
        )
        .err();
        assert_eq!(child, Some("not_granted".into()));
        assert_eq!(
            stranger, child,
            "refusal reveals the hidden subject's first ref"
        );
    }

    #[test]
    fn s646_ac1_ac2_ac3_replace_set_is_bounded_and_idempotent() {
        // F-AGT-7 / F-SAF-1: the replacement is a single validated state change.
        let who = "local/rating";
        let item = "local/rating#subject.item";
        let score = "local/rating#rating.score";
        let mut data = json!({"next": 1, "subjects": [
            {"id":"root", "space":"s", "kind":item, "refs":[]},
            {"id":"x", "space":"s", "kind":item, "refs":["root"]},
            {"id":"y", "space":"s", "kind":item, "refs":["root"]},
            {"id":"outside", "space":"s", "kind":item, "refs":[]}
        ], "logs":[], "claims":[], "declarations":{}, "approvals":{}});
        access::declare(&mut data, who, vec![item.into()], vec![score.into()]).unwrap();
        access::approve(&mut data, who, "s", vec![item.into()], vec![score.into()]).unwrap();
        let entry = |subject: &str, value: u8| api::ReplacementEntry {
            subject: subject.into(),
            kind: score.into(),
            value: vec![value],
            basis: "opinion".into(),
            prov: api::SourceProvenance {
                source: "direct".into(),
            },
        };
        let kinds = vec![score.into()];
        let first = vec![entry("x", 1), entry("y", 2)];
        let (made, changed) =
            replace_agent_set_in_data(&mut data, who, "s", "root", &kinds, &first, None).unwrap();
        assert!(changed);
        assert_eq!((made.stated, made.retracted, made.unchanged), (2, 0, 0));
        let before = data.clone();
        let (same, changed) =
            replace_agent_set_in_data(&mut data, who, "s", "root", &kinds, &first, None).unwrap();
        assert!(!changed);
        assert_eq!(same.ids, made.ids);
        assert_eq!(data, before);
        let (updated, changed) =
            replace_agent_set_in_data(&mut data, who, "s", "root", &kinds, &[entry("x", 3)], None)
                .unwrap();
        assert!(changed);
        assert_eq!(
            (updated.stated, updated.retracted, updated.unchanged),
            (1, 1, 0)
        );
        assert_ne!(updated.ids[0], made.ids[0]);
        let before = data.clone();
        assert_eq!(
            replace_agent_set_in_data(
                &mut data,
                who,
                "s",
                "root",
                &kinds,
                &[entry("outside", 1)],
                None
            )
            .err(),
            Some("subject_outside_scope".into())
        );
        assert_eq!(data, before);
        assert_eq!(
            replace_agent_set_in_data(
                &mut data,
                who,
                "s",
                "root",
                &kinds,
                &[entry("x", 1), entry("x", 2)],
                None
            )
            .err(),
            Some("duplicate_entry".into())
        );
        assert_eq!(data, before);
        let many: Vec<_> = (0..1025).map(|_| entry("x", 1)).collect();
        assert_eq!(
            replace_agent_set_in_data(&mut data, who, "s", "root", &kinds, &many, None).err(),
            Some("list_too_large".into())
        );
        assert_eq!(data, before);
        let mut new_basis = entry("x", 3);
        new_basis.basis = "assessment".into();
        let (basis_result, _) =
            replace_agent_set_in_data(&mut data, who, "s", "root", &kinds, &[new_basis], None)
                .unwrap();
        assert_eq!(basis_result.stated, 1);
        let mut new_source = entry("x", 3);
        new_source.basis = "assessment".into();
        new_source.prov.source = "another source".into();
        let (source_result, _) =
            replace_agent_set_in_data(&mut data, who, "s", "root", &kinds, &[new_source], None)
                .unwrap();
        assert_eq!(source_result.stated, 1);
    }

    #[test]
    fn s646_ac2_ac3_empty_set_retracts_only_its_bound() {
        // F-AGT-7 / F-SAF-1: voice, kind, first ref and all three read grants hold.
        let who = "local/rating";
        let item = "local/rating#subject.item";
        let hidden = "local/other#subject.secret";
        let score = "local/rating#rating.score";
        let other_kind = "local/rating#rating.other";
        let voice = "agent:local/rating";
        let named_voice = "agent:local/rating/for:local/other";
        let mut data = json!({"next":10,"subjects":[
            {"id":"root","space":"s","kind":item,"refs":[]},
            {"id":"x","space":"s","kind":item,"refs":["root"]},
            {"id":"y","space":"s","kind":item,"refs":[]},
            {"id":"z","space":"s","kind":item,"refs":["root"]}],
            "logs":[],"claims":[],"declarations":{},"approvals":{}});
        access::declare(
            &mut data,
            who,
            vec![item.into(), hidden.into()],
            vec![score.into(), other_kind.into()],
        )
        .unwrap();
        access::approve(
            &mut data,
            who,
            "s",
            vec![item.into()],
            vec![score.into(), other_kind.into()],
        )
        .unwrap();
        let row = |id: &str, subject: &str, kind: &str, voice: &str| {
            json!({
            "id":id,"space":"s","author":"self","voice":voice,"subject":subject,
            "kind":kind,"value":[1],"basis":"opinion","state":"stated",
            "prov":{"capability":who,"space":"s","source":"direct"}})
        };
        data["logs"] = json!([
            row("a:1", "x", score, voice),
            row("a:2", "x", other_kind, voice),
            row("a:3", "y", score, voice),
            row("a:4", "x", score, "self"),
            row("a:5", "x", score, named_voice),
            row("a:6", "z", score, named_voice)
        ]);
        let initial = data.clone();
        let (result, changed) =
            replace_agent_set_in_data(&mut data, who, "s", "root", &[score.into()], &[], None)
                .unwrap();
        assert!(changed);
        assert_eq!(
            (result.stated, result.retracted, result.unchanged),
            (0, 1, 0)
        );
        let own = current_agent_entries(&data, "s", voice).unwrap();
        assert!(!own.contains_key(&("x".into(), score.into())));
        assert!(own.contains_key(&("x".into(), other_kind.into())));
        assert!(own.contains_key(&("y".into(), score.into())));
        assert!(
            current_agent_entries(&data, "s", "self")
                .unwrap()
                .contains_key(&("x".into(), score.into()))
        );
        let named = current_agent_entries(&data, "s", named_voice).unwrap();
        assert!(named.contains_key(&("x".into(), score.into())));
        assert!(named.contains_key(&("z".into(), score.into())));

        let mut denied_within = initial.clone();
        denied_within["logs"] = json!([]);
        denied_within["approvals"][who]["s"]["reads"] = json!([]);
        let before = denied_within.clone();
        assert_eq!(
            replace_agent_set_in_data(
                &mut denied_within,
                who,
                "s",
                "root",
                &[score.into()],
                &[],
                None
            )
            .err(),
            Some("not_granted".into())
        );
        assert_eq!(denied_within, before);

        let mut denied_entry = initial.clone();
        denied_entry["subjects"]
            .as_array_mut()
            .unwrap()
            .push(json!({
            "id":"hidden","space":"s","kind":hidden,"refs":["root"]}));
        let hidden_entry = api::ReplacementEntry {
            subject: "hidden".into(),
            kind: score.into(),
            value: vec![1],
            basis: "opinion".into(),
            prov: api::SourceProvenance {
                source: "direct".into(),
            },
        };
        let before = denied_entry.clone();
        assert_eq!(
            replace_agent_set_in_data(
                &mut denied_entry,
                who,
                "s",
                "root",
                &[score.into()],
                &[hidden_entry],
                None
            )
            .err(),
            Some("not_granted".into())
        );
        assert_eq!(denied_entry, before);

        let mut denied_retraction = denied_entry;
        denied_retraction["logs"]
            .as_array_mut()
            .unwrap()
            .push(row("a:7", "hidden", score, voice));
        let before = denied_retraction.clone();
        assert_eq!(
            replace_agent_set_in_data(
                &mut denied_retraction,
                who,
                "s",
                "root",
                &[score.into()],
                &[],
                None
            )
            .err(),
            Some("not_granted".into())
        );
        assert_eq!(denied_retraction, before);
    }

    #[test]
    fn s646_ac2_outside_bound_unreadable_subject_stays_current() {
        // F-AGT-7: an owned statement outside the first-ref bound is not touched.
        let who = "local/rating";
        let item = "local/rating#subject.item";
        let hidden = "local/other#subject.secret";
        let score = "local/rating#rating.score";
        let voice = "agent:local/rating";
        let mut data = json!({"next":3,"subjects":[
            {"id":"root","space":"s","kind":item,"refs":[]},
            {"id":"inside","space":"s","kind":item,"refs":["root"]},
            {"id":"outside","space":"s","kind":hidden,"refs":[]}],
            "logs":[],"claims":[],"declarations":{},"approvals":{}});
        access::declare(
            &mut data,
            who,
            vec![item.into(), hidden.into()],
            vec![score.into()],
        )
        .unwrap();
        access::approve(&mut data, who, "s", vec![item.into()], vec![score.into()]).unwrap();
        let row = |id: &str, subject: &str| {
            json!({"id":id,"space":"s","author":"self","voice":voice,
                "subject":subject,"kind":score,"value":[1],"basis":"opinion",
                "state":"stated","prov":{"capability":who,"space":"s","source":"direct"}})
        };
        data["logs"] = json!([row("a:1", "inside"), row("a:2", "outside")]);

        let (result, changed) =
            replace_agent_set_in_data(&mut data, who, "s", "root", &[score.into()], &[], None)
                .unwrap();
        assert!(changed);
        assert_eq!(
            (result.stated, result.retracted, result.unchanged),
            (0, 1, 0)
        );
        let current = current_agent_entries(&data, "s", voice).unwrap();
        assert!(!current.contains_key(&("inside".into(), score.into())));
        assert!(current.contains_key(&("outside".into(), score.into())));
    }

    #[test]
    fn s646_ac4_identical_agent_state_and_absent_retract_write_nothing() {
        // F-AGT-7: every compared field matters; no-op calls stage no keys.
        let who = "local/rating";
        let item = "local/rating#subject.item";
        let score = "local/rating#rating.score";
        let voice = "agent:local/rating";
        let mut data = json!({"next":1,"subjects":[
            {"id":"x","space":"s","kind":item,"refs":[]},
            {"id":"y","space":"s","kind":item,"refs":[]}],
            "logs":[],"claims":[],"declarations":{},"approvals":{}});
        access::declare(&mut data, who, vec![item.into()], vec![score.into()]).unwrap();
        access::approve(&mut data, who, "s", vec![item.into()], vec![score.into()]).unwrap();
        let store = RefCell::new(BTreeMap::<String, Vec<u8>>::new());
        let writes = Cell::new(0);
        let put = |key: &str, bytes: &[u8]| {
            writes.set(writes.get() + 1);
            store.borrow_mut().insert(key.into(), bytes.to_vec());
            Ok(())
        };
        let get = |key: &str| Ok(store.borrow().get(key).cloned());
        save_with(&data, &put).unwrap();
        let state = |value: &[u8], basis: &str, source: &str| {
            agent_state_as_write_with(
                &get, &put, who, "s", "x", score, value, basis, source, voice, None,
            )
        };
        let (first, changed) = state(&[1], "opinion", "direct").unwrap();
        assert!(changed);
        writes.set(0);
        let (same, changed) = state(&[1], "opinion", "direct").unwrap();
        assert_eq!(same, first);
        assert!(!changed);
        assert_eq!(writes.get(), 0);
        let (value_id, changed) = state(&[2], "opinion", "direct").unwrap();
        assert!(changed && value_id != first);
        let (basis_id, changed) = state(&[2], "assessment", "direct").unwrap();
        assert!(changed && basis_id != value_id);
        let (source_id, changed) = state(&[2], "assessment", "different").unwrap();
        assert!(changed && source_id != basis_id);
        writes.set(0);
        let ((), changed) =
            agent_retract_as_write_with(&get, &put, who, "s", "y", score, voice, None).unwrap();
        assert!(!changed);
        assert_eq!(writes.get(), 0);
    }

    #[test]
    fn s646_ac3_refused_commit_keeps_old_set_whole() {
        // F-AGT-7: a refused transaction drops both its replacement and retraction.
        let who = "local/rating";
        let item = "local/rating#subject.item";
        let score = "local/rating#rating.score";
        let mut initial = json!({"next":1,"subjects":[
            {"id":"root","space":"s","kind":item,"refs":[]},
            {"id":"x","space":"s","kind":item,"refs":["root"]},
            {"id":"y","space":"s","kind":item,"refs":["root"]}],
            "logs":[],"claims":[],"declarations":{},"approvals":{}});
        access::declare(&mut initial, who, vec![item.into()], vec![score.into()]).unwrap();
        access::approve(
            &mut initial,
            who,
            "s",
            vec![item.into()],
            vec![score.into()],
        )
        .unwrap();
        let committed = RefCell::new(BTreeMap::<String, Vec<u8>>::new());
        save_with(&initial, &|key, bytes| {
            committed.borrow_mut().insert(key.into(), bytes.to_vec());
            Ok(())
        })
        .unwrap();
        let entry = |subject: &str, value: u8| api::ReplacementEntry {
            subject: subject.into(),
            kind: score.into(),
            value: vec![value],
            basis: "opinion".into(),
            prov: api::SourceProvenance {
                source: "direct".into(),
            },
        };
        let kinds = vec![score.into()];
        let old = [entry("x", 1), entry("y", 2)];
        replace_agent_set_write_with(
            &|key| Ok(committed.borrow().get(key).cloned()),
            &|key, bytes| {
                committed.borrow_mut().insert(key.into(), bytes.to_vec());
                Ok(())
            },
            who,
            "s",
            "root",
            &kinds,
            &old,
            None,
        )
        .unwrap();
        let before =
            read_space_with(&|key| Ok(committed.borrow().get(key).cloned()), "s", who).unwrap();
        assert_eq!(
            current_agent_entries(&before, "s", "agent:local/rating")
                .unwrap()
                .len(),
            2
        );
        let staged = RefCell::new(BTreeMap::<String, Vec<u8>>::new());
        let result = retry_changed_write_with(
            &|| {
                *staged.borrow_mut() = committed.borrow().clone();
                replace_agent_set_write_with(
                    &|key| Ok(staged.borrow().get(key).cloned()),
                    &|key, bytes| {
                        staged.borrow_mut().insert(key.into(), bytes.to_vec());
                        Ok(())
                    },
                    who,
                    "s",
                    "root",
                    &kinds,
                    &[entry("x", 3)],
                    None,
                )
            },
            &|| {
                staged.borrow_mut().clear();
                Err(state::StateError::Refused(
                    watane::host::refusal::Code::Internal,
                ))
            },
        );
        assert_eq!(result.err(), Some("state_unavailable".into()));
        assert!(
            staged.borrow().is_empty(),
            "refused transaction was not dropped"
        );
        let after =
            read_space_with(&|key| Ok(committed.borrow().get(key).cloned()), "s", who).unwrap();
        assert_eq!(after["logs"], before["logs"]);
        assert_eq!(after["next"], before["next"]);
        let current = current_agent_entries(&after, "s", "agent:local/rating").unwrap();
        assert_eq!(current.len(), 2);
        assert_eq!(current[&("x".into(), score.into())]["value"], json!([1]));
        assert_eq!(current[&("y".into(), score.into())]["value"], json!([2]));
    }

    #[test]
    fn s646_ac5_statement_save_stages_no_subject_keys() {
        // F-AGT-7: the set's save cost does not grow with unrelated subjects.
        let data = json!({"space_keys":["s"],"grant_keys":[],"space_revisions":{"s":0},
            "marker_epoch":"epoch","meta_keys":[],"subjects":[
                {"id":"root","space":"s","kind":"item","refs":[]}],
            "logs":[],"claims":[]});
        let keys = RefCell::new(Vec::new());
        save_statement_space_with(&data, "s", &|key, _| {
            keys.borrow_mut().push(key.to_string());
            Ok(())
        })
        .unwrap();
        assert!(keys.borrow().iter().any(|key| key == "attitudes-v2-access"));
        assert!(keys.borrow().iter().any(|key| key == "attitudes-v2-index"));
        assert!(
            keys.borrow()
                .iter()
                .any(|key| key.starts_with("attitudes-v2-space:"))
        );
        assert!(
            !keys
                .borrow()
                .iter()
                .any(|key| key.starts_with("attitudes-v2-subject:"))
        );
    }

    #[test]
    fn s646_ac5_v2_set_reads_four_keys_per_attempt() {
        // F-AGT-7: one access, index, grant and space read, independent of entry count.
        let who = "local/rating";
        let item = "local/rating#subject.item";
        let score = "local/rating#rating.score";
        let mut data = json!({"next":1,"subjects":[
            {"id":"root","space":"s","kind":item,"refs":[]},
            {"id":"x","space":"s","kind":item,"refs":["root"]}],
            "logs":[],"claims":[],"declarations":{},"approvals":{}});
        access::declare(&mut data, who, vec![item.into()], vec![score.into()]).unwrap();
        access::approve(&mut data, who, "s", vec![item.into()], vec![score.into()]).unwrap();
        let store = RefCell::new(BTreeMap::<String, Vec<u8>>::new());
        save_with(&data, &|key, bytes| {
            store.borrow_mut().insert(key.into(), bytes.to_vec());
            Ok(())
        })
        .unwrap();
        let reads = RefCell::new(Vec::new());
        let writes = RefCell::new(Vec::new());
        let entry = api::ReplacementEntry {
            subject: "x".into(),
            kind: score.into(),
            value: vec![1],
            basis: "opinion".into(),
            prov: api::SourceProvenance {
                source: "direct".into(),
            },
        };
        let result = replace_agent_set_write_with(
            &|key| {
                reads.borrow_mut().push(key.to_string());
                Ok(store.borrow().get(key).cloned())
            },
            &|key, _| {
                writes.borrow_mut().push(key.to_string());
                Ok(())
            },
            who,
            "s",
            "root",
            &[score.into()],
            &[entry],
            None,
        )
        .unwrap();
        assert!(result.1);
        assert_eq!(reads.borrow().len(), 4, "{:?}", reads.borrow());
        assert_eq!(writes.borrow().len(), 3, "{:?}", writes.borrow());
    }

    #[test]
    fn s626_ac2_direct_voice_is_scoped_to_authenticated_mod() {
        // F-AGT-6: a named mod is a claim; it never replaces the host identity.
        assert_eq!(
            direct_voice("mod:rating", "local/rating", "self", Some("local/triage")),
            Ok("self".into())
        );
        assert_eq!(
            direct_voice("mod:rating", "local/rating", "agent", None),
            Ok("agent:local/rating".into())
        );
        assert_eq!(
            direct_voice("mod:rating", "local/rating", "agent", Some("local/triage")),
            Ok("agent:local/rating/for:local/triage".into())
        );
        assert_eq!(
            direct_voice("mod:rating", "local/rating", "agent:local/other", None),
            Err("invalid_voice".into())
        );
        assert_eq!(
            direct_voice(
                "mod:rating",
                "local/rating",
                "agent",
                Some("local/triage/role")
            ),
            Err("invalid_named_mod".into())
        );
        assert_eq!(
            direct_voice("page", "page", "self", None),
            Err("invalid_voice".into())
        );
        assert_eq!(
            direct_voice("mod:rating", "local/rating/role", "agent", None),
            Err("invalid_voice".into())
        );
        for invalid in [
            "local/triage actor",
            "local/triage:name",
            "local/triage\u{202e}",
            "local/-triage",
        ] {
            assert_eq!(
                direct_voice("mod:rating", "local/rating", "agent", Some(invalid)),
                Err("invalid_named_mod".into())
            );
        }
    }

    #[test]
    fn s626_r1_named_statement_is_not_a_recorded_role() {
        assert!(!recorded_role_attitude(
            &json!({"prov":{"capability":"local/delib","source":"recorded"},"voice":"agent:local/delib/for:local/triage"})
        ));
    }

    #[test]
    fn s626_ac1_statements_keep_named_agent_voices_separate() {
        // F-AGT-6 / F-ATT-1: the key of current is the exact derived voice.
        let identity = "local/rating";
        let item = "local/rating#subject.item";
        let score = "local/rating#rating.score";
        let mut data = json!({"next": 1, "subjects": [{"id":"x:1","space":"s","kind":item}],
            "logs": [], "claims": [], "declarations": {}, "approvals": {}});
        access::declare(
            &mut data,
            identity,
            vec![item.into(), score.into()],
            vec![score.into()],
        )
        .unwrap();
        access::approve(
            &mut data,
            identity,
            "s",
            vec![item.into(), score.into()],
            vec![score.into()],
        )
        .unwrap();
        let store = RefCell::new(BTreeMap::<String, Vec<u8>>::new());
        let put = |k: &str, b: &[u8]| {
            store.borrow_mut().insert(k.into(), b.to_vec());
            Ok(())
        };
        let get = |k: &str| Ok(store.borrow().get(k).cloned());
        save_with(&data, &put).unwrap();
        for named in ["local/triage", "local/ranking"] {
            let voice = direct_voice("mod:rating", identity, "agent", Some(named)).unwrap();
            append_as_write_with(
                &get,
                &put,
                identity,
                "s",
                "x:1",
                score,
                &[1],
                "opinion",
                "direct",
                &voice,
                "stated",
                Some(named),
            )
            .unwrap();
        }
        let result = read_space_with(&get, "s", identity).unwrap();
        let current: Vec<_> = history::history(&result, identity, "s", &[score.into()], None)
            .unwrap()
            .into_iter()
            .filter_map(|(entry, status)| (status == "current").then_some(entry))
            .collect();
        assert_eq!(current.len(), 2);
        assert!(
            current
                .iter()
                .any(|entry| entry["named_mod"] == "local/triage")
        );
        assert!(
            current
                .iter()
                .any(|entry| entry["named_mod"] == "local/ranking")
        );
    }

    #[test]
    fn s626_ac1_self_statement_needs_new_grant_and_retracts() {
        // F-AGT-6 / F-SAF-1: an old approval stays writable as agent, but not as self.
        let identity = "local/rating";
        let item = "local/rating#subject.item";
        let score = "local/rating#rating.score";
        let mut data = json!({"next": 1, "subjects": [{"id":"x:1","space":"s","kind":item}],
            "logs": [], "claims": [], "declarations": {}, "approvals": {}});
        access::declare(
            &mut data,
            identity,
            vec![item.into(), score.into()],
            vec![score.into()],
        )
        .unwrap();
        data["approvals"][identity]["s"] = json!({"reads":[item, score], "writes":[score]});
        let store = RefCell::new(BTreeMap::<String, Vec<u8>>::new());
        let put = |k: &str, b: &[u8]| {
            store.borrow_mut().insert(k.into(), b.to_vec());
            Ok(())
        };
        let get = |k: &str| Ok(store.borrow().get(k).cloned());
        save_with(&data, &put).unwrap();
        let state = || {
            append_as_write_with(
                &get,
                &put,
                identity,
                "s",
                "x:1",
                score,
                &[1],
                "opinion",
                "direct",
                "self",
                "stated",
                Some("local/triage"),
            )
        };
        assert_eq!(state(), Err("self_state_not_granted".into()));
        let mut upgraded = load_with(&get).unwrap();
        access::allow_self_state(&mut upgraded, identity, "s").unwrap();
        save_with(&upgraded, &put).unwrap();
        let id = state().unwrap();
        let result = read_space_with(&get, "s", identity).unwrap();
        let entry = array(&result, "logs")
            .unwrap()
            .iter()
            .find(|row| row["id"] == id)
            .unwrap();
        assert_eq!(entry["voice"], "self");
        assert_eq!(entry["prov"]["capability"], identity);
        assert_eq!(entry["named_mod"], "local/triage");
        retract_as_write_with(
            &get,
            &put,
            identity,
            "s",
            "x:1",
            score,
            "self",
            Some("local/triage"),
        )
        .unwrap();
        let result = read_space_with(&get, "s", identity).unwrap();
        let rows = history::history(&result, identity, "s", &[score.into()], None).unwrap();
        assert!(
            rows.iter()
                .any(|(row, status)| row["id"] == id && *status == "retracted")
        );
    }

    #[test]
    fn s626_r1_origin_main_grant_keeps_agent_and_draft_but_needs_self_consent() {
        // F-AGT-6 / F-SAF-1: these bytes were written by origin/main 16a2c0d save_with.
        let encoded: BTreeMap<String, String> =
            serde_json::from_str(s626_fixture::ORIGIN_MAIN_HOME).unwrap();
        let store = RefCell::new(
            encoded
                .into_iter()
                .map(|(key, value)| (key, value.into_bytes()))
                .collect::<BTreeMap<String, Vec<u8>>>(),
        );
        let get = |key: &str| Ok(store.borrow().get(key).cloned());
        let put = |key: &str, bytes: &[u8]| {
            store.borrow_mut().insert(key.into(), bytes.to_vec());
            Ok(())
        };
        let identity = "local/rating";
        let score = "local/rating#rating.score";
        let state = |voice: &str, mode: &str| {
            append_as_write_with(
                &get,
                &put,
                identity,
                "s",
                "x:1",
                score,
                &[1],
                "opinion",
                "direct",
                voice,
                mode,
                None,
            )
        };
        assert!(
            state("agent:local/rating", "stated")
                .unwrap()
                .starts_with("a:")
        );
        assert!(
            state("agent:local/rating/for:local/triage", "stated")
                .unwrap()
                .starts_with("a:")
        );
        assert!(
            state("agent:local/rating", "draft")
                .unwrap()
                .starts_with("a:")
        );
        // F-AGT-2: a freshly stored proposal carries a date; old entries may omit it.
        let dated = load_with(&get).unwrap();
        assert!(
            dated["logs"]
                .as_array()
                .unwrap()
                .iter()
                .any(|entry| entry["state"] == "draft" && entry["drafted_at"].as_u64().is_some())
        );
        assert_eq!(
            state("self", "stated"),
            Err("self_state_not_granted".into())
        );
        assert_eq!(
            retract_as_write_with(&get, &put, identity, "s", "x:1", score, "self", None),
            Err("self_state_not_granted".into())
        );
        let mut data = load_with(&get).unwrap();
        access::allow_self_state(&mut data, identity, "s").unwrap();
        save_with(&data, &put).unwrap();
        assert!(state("self", "stated").unwrap().starts_with("a:"));
        retract_as_write_with(&get, &put, identity, "s", "x:1", score, "self", None).unwrap();
        let mut data = load_with(&get).unwrap();
        data["approvals"][identity]
            .as_object_mut()
            .unwrap()
            .remove("s");
        save_with(&data, &put).unwrap();
        assert_eq!(
            state("agent:local/rating", "stated"),
            Err("not_granted".into())
        );
        assert_eq!(
            state("agent:local/rating/for:local/triage", "stated"),
            Err("not_granted".into())
        );
        assert_eq!(
            state("agent:local/rating", "draft"),
            Err("not_granted".into())
        );
        assert_eq!(state("self", "stated"), Err("not_granted".into()));
        assert_eq!(
            retract_as_write_with(&get, &put, identity, "s", "x:1", score, "self", None),
            Err("not_granted".into())
        );
    }

    fn is_closure_body(body: &str, helper: &str) -> bool {
        let body = body.trim_start();
        if !body.starts_with(helper) {
            return false;
        }
        let mut depth = 0;
        for (index, ch) in body.char_indices() {
            match ch {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        return body[index + 1..].trim_start().starts_with('}');
                    }
                }
                _ => {}
            }
        }
        false
    }

    #[test]
    fn regress_s529_retry_scan_checks_whole_closure_body() {
        assert!(is_closure_body(
            " retract_write_with(a, (b)) }",
            "retract_write_with("
        ));
        assert!(!is_closure_body(
            " retract_write_with(a, (b))?; save(&load()?) }",
            "retract_write_with("
        ));
    }

    #[test]
    fn s529_compromised_member_is_not_in_next_signed_roster() {
        // F-SHR-3 / F-SHR-5 / F-SHR-6: a previously invited compromised key
        // receives no later signed batch as a roster member.
        let members = vec!["bob".to_string(), "cleo".to_string()];
        let followed = vec![
            followed_keys::FollowedKey {
                key: "bob".into(),
                location: None,
                compromised: true,
            },
            followed_keys::FollowedKey {
                key: "cleo".into(),
                location: None,
                compromised: false,
            },
        ];
        assert_eq!(safe_roster(&members, &followed), vec!["cleo"]);
        let previous = sharing::Batch {
            space: "shared:convener.00112233445566778899aabbccddeeff".into(),
            author: "convener".into(),
            seq: 1,
            roster: Some(("Q1".into(), members.clone())),
            subjects: vec![],
            attitudes: vec![],
        };
        assert_eq!(
            share_roster(Some(&previous), &|| Ok(followed.clone())),
            Ok(Some(("Q1".into(), vec!["cleo".into()]))),
        );
        let member = sharing::Batch {
            roster: None,
            ..previous
        };
        assert_eq!(
            share_roster(Some(&member), &|| panic!(
                "member should not read followed keys"
            )),
            Ok(None)
        );
        let source = include_str!("lib.rs");
        let invite = source
            .split_once("    async fn invite(")
            .expect("invite")
            .1
            .split_once("    async fn join(")
            .expect("invite end")
            .0;
        let share = source
            .split_once("    async fn share(")
            .expect("share")
            .1
            .split_once("export!(Mod)")
            .expect("share end")
            .0;
        assert!(invite.contains("let mut roster = earlier.clone()"));
        assert!(invite.contains("safe_roster(&roster, &followed)"));
        assert!(share.contains("share_roster(previous.as_ref(), &followed_list)?"));
        assert!(share.contains("data[\"shared_spaces\"][&space][\"members\"] = json!(keys)"));
    }

    #[test]
    fn s536_ac1_f_shr_6_removed_or_excluded_maker_subject_is_hidden() {
        let meta = json!({"convener":"alice","members":["cleo","dan"],"last_check":{"cleo":{"state":"excluded"}}});
        assert!(!shared_maker_visible(&meta, "bob"));
        assert!(!shared_maker_visible(&meta, "cleo"));
        assert!(shared_maker_visible(&meta, "dan"));
        assert!(shared_maker_visible(&meta, "alice"));

        let space = "shared:alice.00112233445566778899aabbccddeeff";
        let kind = "local/rating#rating.item";
        let data = json!({"shared_spaces":{space:meta}});
        let held = |space: &str, maker: &str| {
            let subject = sharing::Subject {
                id: format!("{kind}:{maker}.1"),
                kind: kind.into(),
                title: maker.into(),
                body: String::new(),
                refs: vec![],
                capability: "local/rating".into(),
            };
            Ok(Some(sharing::Batch {
                space: space.into(),
                author: maker.into(),
                seq: 1,
                roster: None,
                subjects: vec![subject],
                attitudes: vec![],
            }))
        };
        for maker in ["bob", "cleo"] {
            let id = format!("{kind}:{maker}.1");
            assert!(
                shared_subject_for(&data, &id, kind, maker, &held)
                    .unwrap()
                    .is_none()
            );
        }
        for maker in ["dan", "alice"] {
            let id = format!("{kind}:{maker}.1");
            let (found_space, subject) = shared_subject_for(&data, &id, kind, maker, &held)
                .unwrap()
                .expect("visible maker's subject");
            assert_eq!(found_space, space);
            assert_eq!(subject.id, id);
        }
    }

    #[test]
    fn s536_ac3_f_shr_3_signer_uses_first_followed_entry() {
        let key = "bob".to_string();
        let followed = vec![
            followed_keys::FollowedKey {
                key: key.clone(),
                location: None,
                compromised: false,
            },
            followed_keys::FollowedKey {
                key: key.clone(),
                location: None,
                compromised: true,
            },
        ];
        assert_eq!(safe_roster(&[key], &followed), vec!["bob"]);
    }

    #[test]
    fn s529_old_signed_batch_cannot_be_republished_for_compromised_member() {
        // F-SHR-3: Write file again must not bypass the next signing check.
        let members = vec!["bob".to_string()];
        let compromised = vec![followed_keys::FollowedKey {
            key: "bob".into(),
            location: None,
            compromised: true,
        }];
        assert_eq!(
            check_publish_roster(&members, &compromised),
            Err("compromised".into())
        );
        assert_eq!(check_publish_roster(&[], &compromised), Ok(()));
        assert_eq!(check_publish_roster(&["cleo".into()], &compromised), Ok(()));
        let publish = include_str!("lib.rs")
            .split_once("    async fn publish(")
            .expect("publish")
            .1
            .split_once("    async fn retract(")
            .expect("publish end")
            .0;
        assert!(publish.contains("check_publish_roster(members, &followed_list()?)?"));
    }

    #[test]
    fn s529_role_turn_returns_the_stated_attitude_id() {
        // F-WRK-4: one awaited role turn returns the attitude it stated.
        let state = RefCell::new(BTreeMap::<String, Vec<u8>>::new());
        let get = |key: &str| Ok(state.borrow().get(key).cloned());
        let put = |key: &str, bytes: &[u8]| {
            state.borrow_mut().insert(key.into(), bytes.to_vec());
            Ok(())
        };
        let initial = json!({"next": 1, "subjects": [], "logs": [], "declarations": {},
            "approvals": {}, "claims": [{"key": "claim-1", "space": "demo"}]});
        save_with(&initial, &put).expect("claim");
        let mut completed = initial.clone();
        completed["logs"] = json!([{"id": "a:1", "space": "demo"}]);
        let output = futures::executor::block_on(finalize_role_turn_with(
            "claim-1",
            Ok(("a:1".into(), completed)),
            || load_with(&get),
            |data| save_with(data, &put),
            || Ok(()),
            |_, _| std::future::ready(Ok(())),
            || async {},
        ));
        assert!(matches!(output, Ok(ref id) if id == "a:1"), "{output:?}");
    }

    #[test]
    fn s529_refresh_returns_exhausted_ingest_failure_after_commit() {
        // F-SHR-5 / F-SHR-7: the nested failure reaches the caller unchanged.
        let source = include_str!("lib.rs");
        let refresh = source
            .split_once("    async fn refresh(")
            .expect("refresh")
            .1
            .split_once("    async fn pending(")
            .expect("refresh end")
            .0;
        assert!(
            refresh.contains("let result = retry_write_with(&write, &state::commit)?;")
                && refresh.trim_end().ends_with("result\n    }")
        );
    }

    #[test]
    fn s522_ac3_retract_retry_rechecks_write_grant() {
        let (identity, space) = ("pub/cap", "s");
        let kind = "pub/cap#score.v".to_string();
        let item_kind = "pub/cap#subject.item".to_string();
        let mut initial = json!({"next": 2, "subjects": [{"id": "x:1", "space": space,
            "kind": item_kind}], "logs": [], "claims": [], "declarations": {}, "approvals": {}});
        access::declare(
            &mut initial,
            identity,
            vec![item_kind.clone()],
            vec![kind.clone(), item_kind.clone()],
        )
        .unwrap();
        access::approve(
            &mut initial,
            identity,
            space,
            vec![item_kind.clone()],
            vec![kind.clone()],
        )
        .unwrap();
        let store = RefCell::new(BTreeMap::<String, Vec<u8>>::new());
        save_with(&initial, &|k, v| {
            store.borrow_mut().insert(k.into(), v.to_vec());
            Ok(())
        })
        .unwrap();
        let committed = RefCell::new(store.borrow().clone());
        let attempts = Cell::new(0);
        let result = retry_write_with(
            &|| {
                *store.borrow_mut() = committed.borrow().clone();
                retract_write_with(
                    &|k| Ok(store.borrow().get(k).cloned()),
                    &|k, v| {
                        store.borrow_mut().insert(k.into(), v.to_vec());
                        Ok(())
                    },
                    identity,
                    space,
                    "x:1",
                    &kind,
                    "self",
                )
            },
            &|| {
                attempts.set(attempts.get() + 1);
                if attempts.get() == 1 {
                    let mut data = load_with(&|k| Ok(committed.borrow().get(k).cloned())).unwrap();
                    access::approve(&mut data, identity, space, vec![item_kind.clone()], vec![])
                        .unwrap();
                    save_with(&data, &|k, v| {
                        committed.borrow_mut().insert(k.into(), v.to_vec());
                        Ok(())
                    })
                    .unwrap();
                    return Err(state::StateError::Conflict);
                }
                *committed.borrow_mut() = store.borrow().clone();
                Ok(())
            },
        );
        assert_eq!(result, Err("not_granted".into()));
    }

    fn check_retry_rechecks_grant(
        write: impl Fn(&StateReader<'_>, &StateWriter<'_>) -> Result<(), String>,
        revoke_read: bool,
    ) {
        let identity = "pub/cap";
        let space = "s";
        let item_kind = "pub/cap#subject.item".to_string();
        let score = "pub/cap#score.v".to_string();
        let worklist = "pub/cap#work.todo".to_string();
        let mut initial = json!({"next": 2, "subjects": [{"id": "x:1", "space": space,
            "kind": item_kind}], "logs": [], "claims": [], "declarations": {}, "approvals": {}});
        access::declare(
            &mut initial,
            identity,
            vec![item_kind.clone()],
            vec![score.clone(), worklist.clone()],
        )
        .unwrap();
        access::approve(
            &mut initial,
            identity,
            space,
            vec![item_kind.clone()],
            vec![score.clone(), worklist.clone()],
        )
        .unwrap();
        let store = RefCell::new(BTreeMap::<String, Vec<u8>>::new());
        save_with(&initial, &|k, v| {
            store.borrow_mut().insert(k.into(), v.to_vec());
            Ok(())
        })
        .unwrap();
        let committed = RefCell::new(store.borrow().clone());
        let attempts = Cell::new(0);
        let result = retry_write_with(
            &|| {
                *store.borrow_mut() = committed.borrow().clone();
                write(&|k| Ok(store.borrow().get(k).cloned()), &|k, v| {
                    store.borrow_mut().insert(k.into(), v.to_vec());
                    Ok(())
                })
            },
            &|| {
                attempts.set(attempts.get() + 1);
                if attempts.get() == 1 {
                    let mut data = load_with(&|k| Ok(committed.borrow().get(k).cloned())).unwrap();
                    access::approve(
                        &mut data,
                        identity,
                        space,
                        if revoke_read {
                            vec![]
                        } else {
                            vec![item_kind.clone()]
                        },
                        if revoke_read {
                            vec![score.clone(), worklist.clone()]
                        } else {
                            vec![]
                        },
                    )
                    .unwrap();
                    save_with(&data, &|k, v| {
                        committed.borrow_mut().insert(k.into(), v.to_vec());
                        Ok(())
                    })
                    .unwrap();
                    return Err(state::StateError::Conflict);
                }
                *committed.borrow_mut() = store.borrow().clone();
                Ok(())
            },
        );
        assert_eq!(result, Err("not_granted".into()));
        assert_eq!(
            attempts.get(),
            1,
            "retry must refuse before a second commit"
        );
    }

    #[test]
    fn s522_ac3_append_retry_rechecks_write_grant() {
        let write = |get: &StateReader<'_>, put: &StateWriter<'_>| {
            append_write_with(
                get,
                put,
                "pub/cap",
                "s",
                "x:1",
                "pub/cap#score.v",
                b"v",
                "opinion",
                "test",
                "agent:pub/cap",
                "stated",
            )
            .map(|_| ())
        };
        check_retry_rechecks_grant(write, false);
        check_retry_rechecks_grant(write, true);
    }

    #[test]
    fn s522_ac3_claim_retry_rechecks_write_grant() {
        let write = |get: &StateReader<'_>, put: &StateWriter<'_>| {
            claim_write_with(
                get,
                put,
                "pub/cap",
                "s",
                "pub/cap#work.todo",
                "x:1",
                1000,
                100,
            )
        };
        check_retry_rechecks_grant(write, false);
        check_retry_rechecks_grant(write, true);
    }

    #[test]
    fn s522_ac3_retract_retry_rechecks_read_grant() {
        check_retry_rechecks_grant(
            |get, put| {
                retract_write_with(get, put, "pub/cap", "s", "x:1", "pub/cap#score.v", "self")
            },
            true,
        );
    }

    #[test]
    fn s522_ac1_every_c1_write_call_site_commits_through_retry() {
        // F-ATT-1 / F-SUB-1: removing the retry at any ordinary C1 write site
        // must fail even while rc.9 serializes real-host calls.
        let source = include_str!("lib.rs");
        let sites = [
            ("api", "replay"),
            ("api", "declare_role"),
            ("api", "relay_role"),
            ("api", "declare"),
            ("api", "subject"),
            ("api", "retract"),
            ("api", "claim"),
            ("owner", "retract"),
            ("owner", "enable_role"),
            ("owner", "demo_space"),
            ("owner", "replay"),
            ("owner", "approve"),
            ("owner", "allow_self_state"),
            ("owner", "withdraw"),
            ("owner", "remove"),
            ("owner", "confirm"),
            ("owner", "join"),
        ];
        for (interface, name) in sites {
            let implementation = source
                .split_once(&format!("impl {interface}::Guest for Mod {{"))
                .expect("interface exists")
                .1;
            let function = implementation
                .split_once(&format!("    async fn {name}("))
                .expect("write export exists")
                .1
                .split("    async fn ")
                .next()
                .expect("function body");
            assert!(
                function.contains("let write = || {"),
                "{interface}.{name} has no named write"
            );
            assert!(
                function.contains("retry_write_with(&write, &state::commit)?"),
                "{interface}.{name} does not commit through retry"
            );
            let helper = match (interface, name) {
                ("api", "retract") => Some("retract_write_with("),
                ("api", "claim") => Some("claim_write_with("),
                _ => None,
            };
            if let Some(helper) = helper {
                let retried = function
                    .split_once("let write = || {")
                    .expect("write closure")
                    .1;
                assert!(
                    is_closure_body(retried, helper),
                    "{interface}.{name} must use {helper} as the whole retry closure"
                );
            }
        }
        for (name, helper) in [
            ("state_as", "direct_state_as_write_with("),
            ("retract_as", "direct_retract_as_write_with("),
            ("replace_agent_set", "replace_agent_set_write_with("),
        ] {
            let function = source
                .split_once(&format!("    async fn {name}("))
                .expect("write export exists")
                .1
                .split("    async fn ")
                .next()
                .unwrap();
            let retried = function
                .split_once("let write = || {")
                .expect("write closure")
                .1;
            assert!(
                is_closure_body(retried, helper)
                    && function.contains("retry_changed_write_with(&write, &state::commit)?"),
                "api.{name} must retry exactly {helper}"
            );
        }
        let append = source
            .split_once("async fn append(")
            .expect("append exists")
            .1
            .split_once("fn claim_active_for")
            .expect("append ends")
            .0;
        assert!(
            append.contains("let write = || {")
                && append.contains("retry_write_with(&write, &state::commit)?")
                && is_closure_body(
                    append
                        .split_once("let write = || {")
                        .expect("append write closure")
                        .1,
                    "append_write_with(",
                ),
            "state and draft must retry their shared append operation"
        );
    }

    #[test]
    fn s526_ac1_join_rechecks_follow_on_retry() {
        // F-SHR-2: a changed follow cannot leave a joining placeholder.
        let data = load_with(&|_| Ok(None)).expect("empty state");
        let committed = RefCell::new(BTreeMap::<String, Vec<u8>>::new());
        save_with(&data, &|key, bytes| {
            committed.borrow_mut().insert(key.into(), bytes.to_vec());
            Ok(())
        })
        .expect("initial state");
        let staged = RefCell::new(committed.borrow().clone());
        let checks = Cell::new(0);
        let result = retry_write_with(
            &|| {
                *staged.borrow_mut() = committed.borrow().clone();
                join_write_with(
                    &|key| Ok(staged.borrow().get(key).cloned()),
                    &|key, bytes| {
                        staged.borrow_mut().insert(key.into(), bytes.to_vec());
                        Ok(())
                    },
                    "shared:convener.00112233445566778899aabbccddeeff",
                    "convener",
                    "own",
                    &|| {
                        checks.set(checks.get() + 1);
                        if checks.get() == 1 {
                            Ok(())
                        } else {
                            Err("member_not_followed".into())
                        }
                    },
                )
            },
            &|| {
                if checks.get() == 1 {
                    Err(state::StateError::Conflict)
                } else {
                    Ok(())
                }
            },
        );
        assert_eq!(result, Err("member_not_followed".into()));
        assert_eq!(checks.get(), 2);
        let final_state =
            load_with(&|key| Ok(committed.borrow().get(key).cloned())).expect("state");
        assert!(
            !final_state["shared_spaces"]["shared:convener.00112233445566778899aabbccddeeff"]
                .is_object()
        );
    }

    #[test]
    fn s526_r1_p1_2_join_rechecks_compromised_convener() {
        // F-SHR-2: a compromised key on attempt two cannot create a join.
        let valid = followed_keys::FollowedKey {
            key: "convener".into(),
            location: Some("https://example.test/".into()),
            compromised: false,
        };
        let compromised = followed_keys::FollowedKey {
            compromised: true,
            ..valid.clone()
        };
        assert_eq!(
            check_join_convener(&[], "convener"),
            Err("member_not_followed".into())
        );
        assert_eq!(
            check_join_convener(
                &[followed_keys::FollowedKey {
                    location: None,
                    ..valid.clone()
                }],
                "convener"
            ),
            Err("no_location".into())
        );
        let checks = Cell::new(0);
        let result = retry_write_with(
            &|| {
                join_write_with(
                    &|_| Ok(None),
                    &|_, _| Ok(()),
                    "shared:convener.00112233445566778899aabbccddeeff",
                    "convener",
                    "own",
                    &|| {
                        checks.set(checks.get() + 1);
                        let current = if checks.get() == 1 {
                            &valid
                        } else {
                            &compromised
                        };
                        check_join_convener(std::slice::from_ref(current), "convener")
                    },
                )
            },
            &|| Err(state::StateError::Conflict),
        );
        assert_eq!(result, Err("compromised".into()));
        assert_eq!(checks.get(), 2);
        let source = include_str!("lib.rs");
        let join = source
            .split_once("    async fn join(")
            .expect("join")
            .1
            .split_once("    async fn offer(")
            .expect("join end")
            .0;
        assert!(join.contains("check_join_convener(&followed_list()?, convener)"));
    }

    #[test]
    fn s526_ac2_ingest_commits_through_retry() {
        // F-SHR-5 / F-SHR-6: both shared-ingest entry points use the bounded commit path.
        let source = include_str!("lib.rs");
        let ingest = source
            .split_once("async fn ingest(")
            .expect("ingest")
            .1
            .split_once("// Re-read both")
            .expect("ingest end")
            .0;
        assert!(ingest.contains("retry_write_with(&write, &state::commit)?"));
        assert!(!ingest.contains("save(&data)?"));
        assert!(
            is_closure_body(
                ingest
                    .split_once("let write = || {")
                    .expect("ingest closure")
                    .1,
                "ingest_write_with(",
            ),
            "F-SHR-5 / F-SHR-6: the ingest write itself must be retried"
        );
        let owner_offer = source
            .split_once("    async fn offer(")
            .expect("offer")
            .1
            .split_once("    async fn publish(")
            .expect("offer end")
            .0;
        let refresh = source
            .split_once("    async fn refresh(")
            .expect("refresh")
            .1
            .split_once("    async fn pending(")
            .expect("refresh end")
            .0;
        assert!(owner_offer.contains("ingest(space, bytes, None, &followed).await"));
        assert!(refresh.contains("fetch_member(&space, &key, &trust).await"));
        assert!(refresh.contains("retry_write_with(&write, &state::commit)"));
    }

    #[test]
    fn adv_s526_refresh_retry_skips_read_grant_recheck() {
        let source = include_str!("lib.rs");
        let write = source
            .split_once("    async fn refresh(")
            .expect("refresh")
            .1
            .split_once("let write = || {")
            .expect("write closure")
            .1
            .split_once("retry_write_with(&write")
            .expect("closure end")
            .0;
        assert!(
            write.contains("shared_readable(&data, &space)"),
            "refresh retry does not recheck shared_readable on the reloaded state"
        );
    }

    #[test]
    fn s526_r1_f1_2_signed_call_sites_pass_proposed_roster() {
        // F-SHR-1 / F-SHR-3: pin the actual host arguments through both layers.
        let source = include_str!("lib.rs");
        let body = |name: &str| {
            source
                .split_once(&format!("    async fn {name}("))
                .expect("host call exists")
                .1
                .split("    async fn ")
                .next()
                .expect("body")
                .split_once("commit_signed_batch(")
                .expect("signed commit")
                .1
                .split_once(")?;")
                .expect("call end")
                .0
                .split_whitespace()
                .collect::<String>()
        };
        assert!(body("create_shared").ends_with(",&members,&members,"));
        assert!(body("invite").ends_with(",&proposed_members,&roster,"));
        assert!(body("share").ends_with(",&[],checked_members,"));
        let pass_on = source
            .split_once("fn commit_signed_batch(")
            .expect("host wrapper")
            .1
            .split_once("fn save(")
            .expect("wrapper end")
            .0
            .split_once("commit_signed_batch_with(")
            .expect("seam call")
            .1
            .split_whitespace()
            .collect::<String>();
        assert!(pass_on.contains("bytes,proposed_members,retained_members,"));
    }

    #[test]
    fn s526_r1_f1_1_refresh_retry_refuses_withdrawn_read_grant() {
        // F-SAF-1: the retry may not return member details after withdrawal.
        let space = "shared:convener.00112233445566778899aabbccddeeff";
        let identity = "pub/cap";
        let mut initial = load_with(&|_| Ok(None)).expect("state");
        initial["shared_spaces"][space] = json!({"title":"Q1","convener":"convener","own_key":"own","joined":true,"members":["bob"],"last_check":{}});
        initial["approvals"][identity][space]["reads"] = json!(["pub/cap#kind"]);
        let committed = RefCell::new(BTreeMap::<String, Vec<u8>>::new());
        save_with(&initial, &|key, bytes| {
            committed.borrow_mut().insert(key.into(), bytes.to_vec());
            Ok(())
        })
        .expect("initial save");
        let staged = RefCell::new(committed.borrow().clone());
        let attempts = Cell::new(0);
        let outcomes = vec![("bob".into(), Err("not_found".into()))];
        let result = retry_write_with(
            &|| {
                *staged.borrow_mut() = committed.borrow().clone();
                refresh_write_with(
                    &|key| Ok(staged.borrow().get(key).cloned()),
                    &|key, bytes| {
                        staged.borrow_mut().insert(key.into(), bytes.to_vec());
                        Ok(())
                    },
                    space,
                    &outcomes,
                    &|data| {
                        shared_readable_for(&data, space, identity)?;
                        Ok(data)
                    },
                )
            },
            &|| {
                attempts.set(attempts.get() + 1);
                if attempts.get() == 1 {
                    let mut latest =
                        load_with(&|key| Ok(committed.borrow().get(key).cloned())).expect("latest");
                    latest["approvals"][identity][space]["reads"] = json!([]);
                    save_with(&latest, &|key, bytes| {
                        committed.borrow_mut().insert(key.into(), bytes.to_vec());
                        Ok(())
                    })
                    .expect("withdraw");
                    Err(state::StateError::Conflict)
                } else {
                    *committed.borrow_mut() = staged.borrow().clone();
                    Ok(())
                }
            },
        );
        assert!(matches!(result, Err(error) if error == "not_granted"));
        assert_eq!(attempts.get(), 1);
        let latest = load_with(&|key| Ok(committed.borrow().get(key).cloned())).expect("latest");
        assert!(latest["shared_spaces"][space]["last_check"]["bob"].is_null());
    }

    #[test]
    fn s526_r1_p1_1_offer_and_refresh_keep_both_writes_after_conflict() {
        // F-SHR-5 / F-SHR-6: a real signed offer is rechecked against the
        // refresh state committed by the competing writer.
        let seed = [
            0x9d, 0x61, 0xb1, 0x9d, 0xef, 0xfd, 0x5a, 0x60, 0xba, 0x84, 0x4a, 0xf4, 0x92, 0xec,
            0x2c, 0xc4, 0x44, 0x49, 0xc5, 0x69, 0x7b, 0x32, 0x69, 0x19, 0x70, 0x3b, 0xac, 0x03,
            0x1c, 0xae, 0x7f, 0x60,
        ];
        let pair = ed25519_compact::KeyPair::from_seed(ed25519_compact::Seed::new(seed));
        let convener = "47pjoycnsrfmxikm95jh13y88e8qnhzu5kungjpxyepgt7a8krpy";
        let own = "8iybxo9eeqriirizbkuw4g56z1qjomgxf5njpdgy3ik9nkzwcagy";
        let bob = "9teh5dundno48dprx5eyrc8omyrbp5euze3o8mn77qetk1rooy1o";
        let space = format!("shared:{convener}.00112233445566778899aabbccddeeff");
        let batch = sharing::Batch {
            space: space.clone(),
            author: convener.into(),
            seq: 1,
            roster: Some(("Q1".into(), vec![own.into(), bob.into()])),
            subjects: vec![],
            attitudes: vec![],
        };
        let payload = sharing::encode_payload(&batch).expect("payload");
        let signature = pair.sk.sign(
            sharing::signed_message("local/attitudes", &payload).expect("message"),
            None,
        );
        let bytes = sharing::encode_file(&sharing::File {
            asker: "local/attitudes".into(),
            signature: signature.as_ref().to_vec(),
            payload,
        })
        .expect("signed file");
        let space = space.as_str();
        let trust = vec![(convener.to_string(), false), (bob.to_string(), false)];
        let mut initial = load_with(&|_| Ok(None)).expect("state");
        initial["shared_spaces"][space] = json!({"title":"","convener":convener,"own_key":own,"asker":null,"joined":false,"members":[],"last_check":{}});
        let committed = RefCell::new(BTreeMap::<String, Vec<u8>>::new());
        save_with(&initial, &|key, bytes| {
            committed.borrow_mut().insert(key.into(), bytes.to_vec());
            Ok(())
        })
        .expect("initial save");
        let staged = RefCell::new(committed.borrow().clone());
        let attempts = Cell::new(0);
        let offered = retry_write_with(
            &|| {
                *staged.borrow_mut() = committed.borrow().clone();
                ingest_write_with(
                    &|key| Ok(staged.borrow().get(key).cloned()),
                    &|key, bytes| {
                        staged.borrow_mut().insert(key.into(), bytes.to_vec());
                        Ok(())
                    },
                    space,
                    &bytes,
                    None,
                    &trust,
                )
            },
            &|| {
                attempts.set(attempts.get() + 1);
                if attempts.get() == 1 {
                    refresh_write_with(
                        &|key| Ok(committed.borrow().get(key).cloned()),
                        &|key, bytes| {
                            committed.borrow_mut().insert(key.into(), bytes.to_vec());
                            Ok(())
                        },
                        space,
                        &[(bob.into(), Err("not_found".into()))],
                        &|data| Ok(data),
                    )
                    .expect("refresh commits")
                    .expect("refresh returns member info");
                    Err(state::StateError::Conflict)
                } else {
                    *committed.borrow_mut() = staged.borrow().clone();
                    Ok(())
                }
            },
        );
        assert_eq!(offered, Ok(Ok("accepted".into())));
        assert_eq!(attempts.get(), 2);
        let final_state =
            load_with(&|key| Ok(committed.borrow().get(key).cloned())).expect("state");
        assert_eq!(
            final_state["shared_spaces"][space]["last_check"][bob]["reason"],
            "not_found"
        );
        assert_eq!(
            final_state["shared_spaces"][space]["last_check"][convener]["state"],
            "shared"
        );
        assert_eq!(
            committed
                .borrow()
                .get(&batch_key(space, convener))
                .map(Vec::as_slice),
            Some(bytes.as_slice())
        );

        let conflicts = Cell::new(0);
        let exhausted = retry_write_with(
            &|| {
                ingest_write_with(
                    &|key| Ok(committed.borrow().get(key).cloned()),
                    &|_, _| Ok(()),
                    space,
                    &bytes,
                    None,
                    &trust,
                )
            },
            &|| {
                conflicts.set(conflicts.get() + 1);
                Err(state::StateError::Conflict)
            },
        );
        assert_eq!(exhausted, Err("state_unavailable".into()));
        assert_eq!(conflicts.get(), 3);
    }

    #[test]
    fn s526_r1_p1_5_refresh_reports_local_failure_without_blaming_member() {
        // F-SHR-7: a home conflict is not stored as a member check reason.
        let space = "shared:convener.00112233445566778899aabbccddeeff";
        let mut data = load_with(&|_| Ok(None)).expect("state");
        data["shared_spaces"][space] = json!({"title":"Q1","convener":"convener","own_key":"own","joined":true,"members":["bob"],"last_check":{}});
        let encoded = serde_json::to_vec(&data).expect("state bytes");
        let get = |key: &str| Ok((key == "attitudes-v1").then(|| encoded.clone()));
        let outcomes = [("bob".into(), Err("state_unavailable".into()))];
        let result = refresh_write_with(&get, &|_, _| Ok(()), space, &outcomes, &|data| Ok(data));
        assert!(matches!(result, Ok(Err(error)) if error == "state_unavailable"));
        let conflicts = Cell::new(0);
        let exhausted = retry_write_with(
            &|| {
                refresh_write_with(
                    &get,
                    &|_, _| Ok(()),
                    space,
                    &[("bob".into(), Err("not_found".into()))],
                    &|data| Ok(data),
                )
            },
            &|| {
                conflicts.set(conflicts.get() + 1);
                Err(state::StateError::Conflict)
            },
        );
        assert!(matches!(exhausted, Err(error) if error == "state_unavailable"));
        assert_eq!(conflicts.get(), 3);
    }

    #[test]
    fn s529_refresh_preserves_other_member_checks_after_local_failure() {
        // F-SHR-5 / F-SHR-7: one exhausted ingest leaves the other statuses saved.
        let space = "shared:convener.00112233445566778899aabbccddeeff";
        let mut initial = load_with(&|_| Ok(None)).expect("state");
        initial["shared_spaces"][space] = json!({"title":"Q1","convener":"convener","own_key":"own","joined":true,"members":["bob","cleo"],"last_check":{}});
        let staged = RefCell::new(BTreeMap::<String, Vec<u8>>::new());
        save_with(&initial, &|key, bytes| {
            staged.borrow_mut().insert(key.into(), bytes.to_vec());
            Ok(())
        })
        .expect("initial save");
        let commits = Cell::new(0);
        let result = retry_write_with(
            &|| {
                refresh_write_with(
                    &|key| Ok(staged.borrow().get(key).cloned()),
                    &|key, bytes| {
                        staged.borrow_mut().insert(key.into(), bytes.to_vec());
                        Ok(())
                    },
                    space,
                    &[
                        ("bob".into(), Err("not_found".into())),
                        ("cleo".into(), Err("state_unavailable".into())),
                    ],
                    &|data| Ok(data),
                )
            },
            &|| {
                commits.set(commits.get() + 1);
                Ok(())
            },
        );
        assert!(matches!(result, Ok(Err(error)) if error == "state_unavailable"));
        assert_eq!(commits.get(), 1);
        let saved = load_with(&|key| Ok(staged.borrow().get(key).cloned())).expect("saved");
        assert_eq!(
            saved["shared_spaces"][space]["last_check"]["bob"]["reason"],
            "not_found"
        );
        assert!(saved["shared_spaces"][space]["last_check"]["cleo"].is_null());
    }

    #[test]
    fn adv_s522_retract_retry_skips_write_grant_recheck() {
        // F-SAF-1: the adversary's case drives the production retry operation.
        s522_ac3_retract_retry_rechecks_write_grant();
    }

    #[test]
    fn s522_ac1_retries_on_latest_state_without_losing_either_write() {
        // F-ATT-1: the first commit loses to another task, then replays on its state.
        let committed = RefCell::new(vec!["first"]);
        let staged = RefCell::new(Vec::new());
        let attempts = Cell::new(0);
        let result = retry_write_with(
            &|| {
                let mut next = committed.borrow().clone();
                next.push("second");
                *staged.borrow_mut() = next;
                Ok("a:2")
            },
            &|| {
                attempts.set(attempts.get() + 1);
                if attempts.get() == 1 {
                    committed.borrow_mut().push("overlap");
                    return Err(state::StateError::Conflict);
                }
                *committed.borrow_mut() = staged.borrow().clone();
                Ok(())
            },
        );
        assert_eq!(result, Ok("a:2"));
        assert_eq!(*committed.borrow(), ["first", "overlap", "second"]);
        assert_eq!(attempts.get(), 2);
    }

    #[test]
    fn s522_ac2_conflict_bound_returns_typed_failure() {
        // F-ATT-1: a host conflict must never escape as a raw 409.
        let attempts = Cell::new(0);
        let result = retry_write_with(
            &|| {
                attempts.set(attempts.get() + 1);
                Ok(())
            },
            &|| Err(state::StateError::Conflict),
        );
        assert_eq!(result, Err("state_unavailable".into()));
        assert_eq!(attempts.get(), 3);
    }

    #[test]
    fn s522_ac2_refused_commit_is_not_retried() {
        let attempts = Cell::new(0);
        let result = retry_write_with(
            &|| {
                attempts.set(attempts.get() + 1);
                Ok(())
            },
            &|| {
                Err(state::StateError::Refused(
                    watane::host::refusal::Code::Internal,
                ))
            },
        );
        assert_eq!(result, Err("state_unavailable".into()));
        assert_eq!(attempts.get(), 1);
    }

    #[test]
    fn s522_ac3_retry_revalidates_current_state() {
        // F-SAF-1: a grant withdrawn by the competing write refuses the retry.
        let granted = Cell::new(true);
        let attempts = Cell::new(0);
        let result = retry_write_with(
            &|| {
                attempts.set(attempts.get() + 1);
                if !granted.get() {
                    return Err("not_granted".into());
                }
                Ok(())
            },
            &|| {
                granted.set(false);
                Err(state::StateError::Conflict)
            },
        );
        assert_eq!(result, Err("not_granted".into()));
        assert_eq!(attempts.get(), 2);
    }

    #[test]
    fn s511_ac1_reload_preserves_claim_committed_during_signing() {
        // F-WRK-3 / F-SHR-3: the signing call reloads before saving.
        let base = load_with(&|_| Ok(None)).expect("empty state");
        let mut signed = base.clone();
        signed["shared_spaces"] = json!({"shared:test":{"joined":true}});
        let mut latest = base.clone();
        latest["claims"] = json!([{"key":"concurrent","space":"shared:test"}]);
        latest["role_turn_seq"] = json!(9);
        let merged = rebase_signed_state(&base, &signed, &latest).expect("claim-only change");
        assert_eq!(merged["claims"], latest["claims"]);
        assert_eq!(merged["role_turn_seq"], 9);
        assert_eq!(merged["shared_spaces"], signed["shared_spaces"]);
        latest["next"] = json!(2);
        assert_eq!(
            rebase_signed_state(&base, &signed, &latest),
            Err("state_conflict".into())
        );
    }

    #[test]
    fn s511_ac1_signed_save_stages_claim_from_reload() {
        // F-WRK-3 / F-SHR-3: the staged state carries the claim committed
        // during the prompt, read by the reload and not from the base.
        let base = load_with(&|_| Ok(None)).expect("empty state");
        let mut signed = base.clone();
        signed["shared_spaces"] = json!({"shared:test":{"joined":true}});
        let mut latest = base.clone();
        latest["claims"] = json!([{"key":"concurrent","space":"shared:test"}]);
        latest["role_turn_seq"] = json!(9);
        let staged = RefCell::new(BTreeMap::new());
        let reloads = Cell::new(0);
        commit_signed_batch_with(
            &base,
            &signed,
            "signed-batch",
            b"signed",
            &[],
            &[],
            &|| {
                reloads.set(reloads.get() + 1);
                Ok(latest.clone())
            },
            &|| panic!("no proposed members"),
            &|key, bytes| {
                staged.borrow_mut().insert(key.to_string(), bytes.to_vec());
                Ok(())
            },
            &|| Ok(()),
        )
        .expect("claim-only change commits");
        assert_eq!(reloads.get(), 1);
        let staged = staged.borrow();
        let saved = load_with(&|key| Ok(staged.get(key).cloned())).expect("staged state");
        assert_eq!(saved["claims"], latest["claims"]);
        assert_eq!(saved["role_turn_seq"], 9);
        assert_eq!(saved["shared_spaces"], signed["shared_spaces"]);
        assert_eq!(
            staged.get("signed-batch").map(Vec::as_slice),
            Some(&b"signed"[..])
        );
    }

    #[test]
    fn s511_ac1_signed_save_reports_conflict_before_publication() {
        // F-WRK-3 / F-SHR-3: a claim committed during signing must make the
        // signed transaction fail, before the caller can publish its batch.
        let data = load_with(&|_| Ok(None)).expect("empty state");
        let staged = RefCell::new(Vec::new());
        let commit = Cell::new(0);
        let result = commit_signed_batch_with(
            &data,
            &data,
            "signed-batch",
            b"signed",
            &[],
            &[],
            &|| Ok(data.clone()),
            &|| panic!("no proposed members"),
            &|key, _| {
                staged.borrow_mut().push(key.to_string());
                Ok(())
            },
            &|| {
                commit.set(commit.get() + 1);
                Err("state_conflict".into())
            },
        );
        assert_eq!(result, Err("state_conflict".into()));
        assert_eq!(commit.get(), 1);
        assert!(staged.borrow().contains(&"attitudes-v1".to_string()));
        assert_eq!(
            staged.borrow().last().map(String::as_str),
            Some("signed-batch")
        );
    }

    #[test]
    fn s514_ac1_ac2_changed_follow_refuses_before_staging() {
        // F-SHR-1 / F-SHR-3: both roster commands must recheck after signing.
        let data = load_with(&|_| Ok(None)).expect("empty state");
        let staged = RefCell::new(Vec::new());
        let proposed = vec!["bob".to_string()];
        for (case, followed) in [
            ("unfollowed", vec![]),
            (
                "compromised",
                vec![followed_keys::FollowedKey {
                    key: "bob".into(),
                    location: None,
                    compromised: true,
                }],
            ),
        ] {
            let result = commit_signed_batch_with(
                &data,
                &data,
                "signed-batch",
                b"signed",
                &proposed,
                &proposed,
                &|| Ok(data.clone()),
                &|| Ok(followed.clone()),
                &|key, _| {
                    staged.borrow_mut().push(key.to_string());
                    Ok(())
                },
                &|| panic!("a {case} roster must not commit"),
            );
            assert_eq!(result, Err("state_conflict".into()));
            assert!(staged.borrow().is_empty());
        }
    }

    #[test]
    fn s514_ac3_eligible_member_passes_post_sign_check() {
        // F-SHR-1: an unchanged, uncompromised follow permits the signed path.
        let data = load_with(&|_| Ok(None)).expect("empty state");
        let proposed = vec!["bob".to_string()];
        let followed = vec![followed_keys::FollowedKey {
            key: "bob".into(),
            location: None,
            compromised: false,
        }];
        let staged = RefCell::new(Vec::new());
        let commits = Cell::new(0);
        commit_signed_batch_with(
            &data,
            &data,
            "signed-batch",
            b"signed",
            &proposed,
            &proposed,
            &|| Ok(data.clone()),
            &|| Ok(followed.clone()),
            &|key, _| {
                staged.borrow_mut().push(key.to_string());
                Ok(())
            },
            &|| {
                commits.set(commits.get() + 1);
                Ok(())
            },
        )
        .expect("eligible member commits");
        assert!(staged.borrow().contains(&"signed-batch".to_string()));
        assert_eq!(commits.get(), 1);
    }

    #[test]
    fn s514_signed_reload_rechecks_proposed_members() {
        let data = load_with(&|_| Ok(None)).expect("empty state");
        let bob = vec!["bob".to_string()];
        // F-SHR-1: before signing, the caller sees the distinct follow reason.
        assert_eq!(
            validate_proposed_members(&bob, &[]),
            Err("member_not_followed".into())
        );
        assert_eq!(
            signed_reload_with(&bob, &bob, &|| Ok(data.clone()), &|| Ok(vec![])),
            Err("state_conflict".into())
        );
        let compromised = vec![followed_keys::FollowedKey {
            key: "bob".into(),
            location: None,
            compromised: true,
        }];
        assert_eq!(
            validate_proposed_members(&bob, &compromised),
            Err("compromised".into())
        );
        assert_eq!(
            signed_reload_with(
                &bob,
                &bob,
                &|| Ok(data.clone()),
                &|| Ok(compromised.clone())
            ),
            Err("state_conflict".into())
        );
        let reads = Cell::new(0);
        signed_reload_with(&[], &[], &|| Ok(data.clone()), &|| {
            reads.set(reads.get() + 1);
            Ok(vec![])
        })
        .expect("empty proposal does not read follows");
        assert_eq!(reads.get(), 0);
        // F-SHR-3: an old member may be unfollowed; a compromised old
        // member may not appear in the next signed roster.
        signed_reload_with(&[], &bob, &|| Ok(data.clone()), &|| Ok(vec![]))
            .expect("unfollowed old member is retained");
        assert_eq!(
            signed_reload_with(&[], &bob, &|| Ok(data.clone()), &|| Ok(compromised.clone())),
            Err("state_conflict".into())
        );
        signed_reload_with(&[], &["cleo".into()], &|| Ok(data.clone()), &|| {
            Ok(compromised.clone())
        })
        .expect("an unrelated compromised key does not block the retained member");
    }

    #[test]
    fn s507_ac2_dead_turn_and_old_instance_release_claim_before_ttl() {
        // F-WRK-3 / F-WRK-4: only a turn alive in this instance blocks a taker.
        let claim = json!({"key":"turn-1", "instance":"instance-1", "expires": 60_000});
        let mut live = BTreeSet::from(["turn-1".to_string()]);
        assert!(claim_active_for(&claim, 1, "instance-1", &live));
        assert!(!claim_active_for(&claim, 1, "instance-2", &live));
        live.remove("turn-1");
        assert!(!claim_active_for(&claim, 1, "instance-1", &live));
    }

    #[test]
    fn s511_ac2_prune_keeps_another_live_turn() {
        // F-WRK-3 / F-WRK-4: dropping a must not clear b's live claim.
        let now = now_ms().expect("clock");
        let instance = role_instance().expect("instance");
        let a = json!({"key":"s511-a","instance":instance,"expires":now + 60_000});
        let b = json!({"key":"s511-b","instance":instance,"expires":now + 60_000});
        let turn_a = LiveRoleTurn::new("s511-a".into()).expect("register a");
        let turn_b = LiveRoleTurn::new("s511-b".into()).expect("register b");
        let mut data = json!({"claims":[a, b]});
        drop(turn_a);
        prune_claims(&mut data, now).expect("prune a");
        assert_eq!(data["claims"].as_array().expect("claims").len(), 1);
        assert_eq!(data["claims"][0]["key"], "s511-b");
        assert!(claim_active(&data["claims"][0], now));
        drop(turn_b);
        prune_claims(&mut data, now).expect("prune b");
        assert!(data["claims"].as_array().expect("claims").is_empty());
    }

    #[test]
    fn s545_ac1_f_wrk_4_cleanup_counts_other_turns() {
        // The current caller is registered but has no C5 session yet.
        assert!(!full_live_role_set(64)); // caller plus 63 other turns
        assert!(full_live_role_set(65)); // caller plus 64 other turns
    }

    #[test]
    fn s540_r1_f1_1_only_idle_role_sessions_are_reclaimable() {
        // F-WRK-4: a live turn keeps its slot; malformed state is conservative.
        assert!(role_session_idle(
            r#"{"state":"idle","stop":{"kind":"failed"}}"#
        ));
        assert!(!role_session_idle(r#"{"state":"running","since":1}"#));
        assert!(!role_session_idle(""));
        assert!(!role_session_idle(r#"{"stop":{"kind":"failed"}}"#));
    }

    #[test]
    fn s511_ac2_cancel_before_and_after_wait() {
        // F-WRK-4: cancellation skips finalization in either window, while a
        // normal refusal still goes through the non-cancelled finalization.
        let first = futures::executor::block_on(role_answer_live(
            std::future::pending::<Result<sessions::RoleAnswer, sessions::RoleError>>(),
            std::future::pending(),
            || true,
            |_| async {},
        ));
        assert!(first.is_none());
        let checks = Cell::new(0);
        let second = futures::executor::block_on(role_answer_live(
            async { Err(sessions::RoleError::Refused("no".into())) },
            std::future::pending(),
            || {
                checks.set(checks.get() + 1);
                checks.get() == 2
            },
            |_| async {},
        ));
        assert_eq!(checks.get(), 2);
        assert!(second.is_none());
        let refusal = futures::executor::block_on(role_answer_live(
            async { Err(sessions::RoleError::Refused("no".into())) },
            std::future::pending(),
            || false,
            |_| async {},
        ));
        assert!(matches!(refusal, Some(Err(RoleFailure::Refused))));
        // S540 AC3 / F-WRK-4: even cancellation in the post-answer
        // window frees the returned C5 session before finalization is skipped.
        let deleted = Cell::new(false);
        let deleted_ref = &deleted;
        let checks = Cell::new(0);
        let completed = futures::executor::block_on(role_answer_live(
            async {
                Ok(sessions::RoleAnswer {
                    session: "mock-answered".into(),
                    turn: 1,
                    answer: "ready".into(),
                })
            },
            std::future::pending(),
            || {
                checks.set(checks.get() + 1);
                checks.get() == 2
            },
            |session| async move {
                assert_eq!(session, "mock-answered");
                deleted_ref.set(true);
            },
        ));
        assert!(completed.is_none());
        assert!(deleted.get());
    }

    #[test]
    fn s514_ac2_cancelled_role_skips_final_write() {
        // F-WRK-4: the role-turn branch after C5 must skip finalization.
        let writes = Cell::new(0);
        let cancelled = futures::executor::block_on(with_live_role_answer(None::<()>, |_| async {
            writes.set(writes.get() + 1);
            Ok("written".into())
        }));
        assert!(matches!(cancelled, Err(RoleFailure::Failed)));
        assert_eq!(writes.get(), 0);
        let completed = futures::executor::block_on(with_live_role_answer(Some(()), |_| async {
            writes.set(writes.get() + 1);
            Ok("written".into())
        }));
        assert!(matches!(completed, Ok(ref id) if id == "written"));
        assert_eq!(writes.get(), 1);
    }

    #[test]
    fn s507_ac2_dropped_turn_is_dead_in_instance_memory() {
        // F-WRK-3: ending a turn needs only guest memory, no state import.
        let now = now_ms().expect("clock");
        let key = "s507-dropped-turn";
        let claim = json!({"key": key, "instance": role_instance().expect("instance"),
            "expires": now + 60_000});
        let turn = LiveRoleTurn::new(key.into()).expect("register");
        assert!(claim_active(&claim, now));
        drop(turn);
        assert!(!claim_active(&claim, now));
    }

    #[test]
    fn s507_ac2_turn_key_does_not_consume_attitude_sequence() {
        // F-ATT-1: claim keys must not make gaps in attitude log sequence ids.
        let mut data = json!({"next": 7});
        assert_eq!(next_role_turn(&mut data).expect("first"), 1);
        assert_eq!(next_role_turn(&mut data).expect("second"), 2);
        assert_eq!(data["next"], 7);
    }

    #[test]
    fn s507_followup_preflight_and_validation_failure_cases() {
        // F-WRK-4: zero TTL and shared-space stated mode refuse an enabled,
        // granted role before a C5 session starts.
        let mut data = judge_store("stated");
        assert!(matches!(
            role_turn_preflight(&data, "local/delib", "demo", "judge", 0),
            Err(RoleFailure::Refused)
        ));
        data["approvals"]["local/delib"]["shared:demo"] =
            data["approvals"]["local/delib"]["demo"].clone();
        data["role_enabled"]["local/delib"]["shared:demo"]["judge"] = json!(true);
        assert!(matches!(
            role_turn_preflight(&data, "local/delib", "shared:demo", "judge", 1),
            Err(RoleFailure::Refused)
        ));
        role_turn_preflight(&data, "local/delib", "demo", "judge", 1)
            .expect("enabled granted role");
        for error in [
            "agent_voice_not_shared",
            "not_granted",
            "not_declared",
            "subject_missing",
        ] {
            assert!(matches!(
                role_validation_failure(error),
                RoleFailure::Refused
            ));
        }
        assert!(matches!(
            role_validation_failure("corrupt_store"),
            RoleFailure::Failed
        ));
        assert!(matches!(
            role_validation_failure("state_unavailable"),
            RoleFailure::Failed
        ));
    }

    #[test]
    fn s500_ac3_failed_c5_turn_releases_claim() {
        // F-WRK-4: a live call that gets a C5 failure can write its release.
        let answer = futures::executor::block_on(role_answer_or_cancel(
            futures::future::ready(Err(sessions::RoleError::Failed("bad".into()))),
            futures::future::pending::<()>(),
        ));
        assert!(matches!(answer, Err(RoleFailure::Failed)));
        let state = RefCell::new(BTreeMap::<String, Vec<u8>>::new());
        let get = |key: &str| Ok(state.borrow().get(key).cloned());
        let put = |key: &str, bytes: &[u8]| {
            state.borrow_mut().insert(key.into(), bytes.to_vec());
            Ok(())
        };
        let initial = json!({"next": 1, "subjects": [], "logs": [], "declarations": {},
            "approvals": {}, "claims": [{"key": "claim-1", "space": "demo"}]});
        save_with(&initial, &put).expect("claim");
        let output = futures::executor::block_on(finalize_role_turn_with(
            "claim-1",
            answer.map(|_| unreachable!()),
            || load_with(&get),
            |data| save_with(data, &put),
            || Ok(()),
            |key, base| {
                std::future::ready(release_role_claim_with(
                    &key,
                    base,
                    || load_with(&get),
                    |data| save_with(data, &put),
                    || Ok(()),
                ))
            },
            || async {},
        ));
        assert!(matches!(output, Err(RoleFailure::Failed)));
        assert!(
            array(&load_with(&get).expect("state"), "claims")
                .expect("claims")
                .is_empty()
        );
    }

    #[test]
    fn s533_ac2_session_limit_is_only_leading_c5_code() {
        // F-WRK-4: only the C5 owner-cap code gains its own C1 case.
        for (cause, is_session_limit) in [
            ("session-limit: 64 sessions", true),
            ("backend: session-limit: later text", false),
            ("session-limitless: other", false),
            ("busy: provider", false),
        ] {
            let result = futures::executor::block_on(role_answer_or_cancel(
                futures::future::ready(Err(sessions::RoleError::Unavailable(cause.into()))),
                futures::future::pending::<()>(),
            ));
            assert!(
                if is_session_limit {
                    matches!(result, Err(RoleFailure::SessionLimit))
                } else {
                    matches!(result, Err(RoleFailure::Unavailable))
                },
                "{cause}"
            );
        }
    }

    #[test]
    fn s533_ac1_only_a_live_role_claim_is_claim_held() {
        // F-WRK-3 / F-WRK-4: a person claim remains an ordinary refusal.
        let now = now_ms().expect("clock");
        let instance = role_instance().expect("instance");
        let key = "s533-live-turn";
        let live_turn = LiveRoleTurn::new(key.into()).expect("register");
        let role_claim = json!({"space":"demo","item":"item-1","worklist":"B#w","key":key,
            "instance":instance,"expires":now + 60_000});
        let person_claim = json!({"space":"demo","item":"item-1","expires":now + 60_000});
        let data = json!({});
        assert!(matches!(
            role_claim_failure(
                &data,
                "page",
                std::slice::from_ref(&role_claim),
                "demo",
                "item-1",
                now
            ),
            Some(RoleFailure::ClaimHeld)
        ));
        assert!(matches!(
            role_claim_failure(&data, "caller", &[person_claim], "demo", "item-1", now),
            Some(RoleFailure::Refused)
        ));
        // S533 A1.1 / F-SAF-1: an unreadable role worklist reveals no holder type.
        assert!(matches!(
            role_claim_failure(
                &data,
                "caller",
                std::slice::from_ref(&role_claim),
                "demo",
                "item-1",
                now
            ),
            Some(RoleFailure::Refused)
        ));
        drop(live_turn);
        assert!(role_claim_failure(&data, "page", &[role_claim], "demo", "item-1", now).is_none());
    }

    #[test]
    fn s493_r1_final_put_failure_releases_precommitted_claim() {
        // F-WRK-3, F-WRK-4: the final attitude write can fail after C5 returns.
        let state = RefCell::new(BTreeMap::<String, Vec<u8>>::new());
        let fail_next_put = Cell::new(false);
        let put = |key: &str, bytes: &[u8]| {
            if fail_next_put.replace(false) {
                return Err("state_unavailable".into());
            }
            state.borrow_mut().insert(key.into(), bytes.to_vec());
            Ok(())
        };
        let get = |key: &str| Ok(state.borrow().get(key).cloned());
        let initial = json!({
            "next": 1, "subjects": [], "logs": [], "declarations": {}, "approvals": {},
            "claims": [{"key": "claim-1", "space": "demo"}]
        });
        save_with(&initial, &put).expect("pre-wait claim committed");
        let mut completed = initial.clone();
        completed["logs"] = json!([{"space": "demo"}]);
        fail_next_put.set(true);
        let output = futures::executor::block_on(finalize_role_turn_with(
            "claim-1",
            Ok(("a:1".into(), completed)),
            || load_with(&get),
            |data| save_with(data, &put),
            || Ok(()),
            |key, base| {
                let get = &get;
                let put = &put;
                async move {
                    release_role_claim_with(
                        &key,
                        base,
                        || load_with(get),
                        |data| save_with(data, put),
                        || Ok(()),
                    )
                }
            },
            || async {},
        ));
        assert!(matches!(output, Err(RoleFailure::Failed)));
        assert!(
            array(&load_with(&get).expect("saved state"), "claims")
                .expect("claims")
                .is_empty(),
            "a failed final put must not strand the committed claim"
        );
    }

    #[test]
    fn s500_ac2_partial_final_put_does_not_persist_failed_attitude() {
        // F-AGT-1, F-WRK-4: a failed final write must not publish a staged attitude.
        let committed = RefCell::new(BTreeMap::<String, Vec<u8>>::new());
        let staged = RefCell::new(BTreeMap::<String, Vec<u8>>::new());
        let puts_left = Cell::new(usize::MAX);
        let put = |key: &str, bytes: &[u8]| {
            if puts_left.get() == 0 {
                return Err("state_unavailable".into());
            }
            puts_left.set(puts_left.get() - 1);
            staged.borrow_mut().insert(key.into(), bytes.to_vec());
            Ok(())
        };
        let get = |key: &str| {
            Ok(staged
                .borrow()
                .get(key)
                .cloned()
                .or_else(|| committed.borrow().get(key).cloned()))
        };
        let commit = || {
            committed
                .borrow_mut()
                .extend(std::mem::take(&mut *staged.borrow_mut()));
            Ok::<(), String>(())
        };
        let initial = json!({"next": 1, "subjects": [], "logs": [], "declarations": {},
            "approvals": {}, "claims": [{"key": "claim-1", "space": "demo"}]});
        save_with(&initial, &put).expect("claim");
        commit().expect("commit");
        let mut completed = initial.clone();
        completed["next"] = json!(2);
        completed["logs"] = json!([{"id": "a:1", "space": "demo"}]);
        puts_left.set(1);
        let output = futures::executor::block_on(finalize_role_turn_with(
            "claim-1",
            Ok(("a:1".into(), completed)),
            || load_with(&get),
            |data| save_with(data, &put),
            &commit,
            |key, base| {
                let get = &get;
                let put = &put;
                let commit = &commit;
                let puts_left = &puts_left;
                async move {
                    puts_left.set(usize::MAX);
                    release_role_claim_with(
                        &key,
                        base,
                        || load_with(get),
                        |data| save_with(data, put),
                        commit,
                    )
                }
            },
            || async {},
        ));
        assert!(matches!(output, Err(RoleFailure::Failed)));
        let after =
            load_with(&|key: &str| Ok(committed.borrow().get(key).cloned())).expect("state");
        assert!(array(&after, "claims").expect("claims").is_empty());
        assert!(
            array(&after, "logs").expect("logs").is_empty(),
            "failed turn persisted: {after}"
        );
    }

    #[test]
    fn s500_ac2_oversized_state_stages_nothing() {
        // F-AGT-1: the host's size refusal would void cleanup after a committed claim.
        let puts = Cell::new(0);
        let data = json!({"next": 1, "subjects": [], "logs": [], "claims": [],
            "declarations": {}, "approvals": {}, "large": "x".repeat(4 * 1024 * 1024)});
        assert_eq!(
            save_with(&data, &|_, _| {
                puts.set(puts.get() + 1);
                Ok(())
            }),
            Err("state_unavailable".into())
        );
        assert_eq!(puts.get(), 0);
    }

    #[test]
    fn f_shr_8_capability_share_scope_keeps_other_kinds() {
        let space = "shared:8iybxo9eeqriirizbkuw4g56z1qjomgxf5njpdgy3ik9nkzwcagy.00112233445566778899aabbccddeeff";
        let score = "local/rating#rating.score";
        let other = "local/rating#rating.other";
        let mut previous = sharing::decode_payload(
            &sharing::decode_file(sharing::goldens::MEMBER_1)
                .expect("file")
                .payload,
        )
        .expect("batch");
        let mut extra = previous.attitudes[0].clone();
        extra.kind = other.into();
        previous.attitudes.push(extra);
        let data = json!({"approvals":{"local/rating":{space:{"writes":[score]}}},"subjects":[],"logs":[]});
        let scope = share_scope(&data, space, "local/rating", Some(&previous), &[]).expect("scope");
        assert!(scope.contains(score));
        assert!(!scope.contains(other));
        let (_, retained) = retained_outside_scope(Some(&previous), &scope);
        assert_eq!(retained.len(), 1);
        assert_eq!(retained[0].kind, other);
        assert_eq!(
            share_scope(&data, space, "local/ungranted", Some(&previous), &[]),
            Err("not_granted".into())
        );
    }

    fn golden(bytes: &[u8]) -> sharing::Batch {
        sharing::decode_payload(&sharing::decode_file(bytes).expect("file").payload).expect("batch")
    }

    #[test]
    fn f_shr_8_shared_reads_drop_subjects_of_unreadable_kinds() {
        let convener = golden(sharing::goldens::CONVENER_1);
        let member = golden(sharing::goldens::MEMBER_1);
        let space = member.space.clone();
        let score = "local/rating#rating.score".to_string();
        let item = "local/rating#rating.item";
        assert_eq!(member.attitudes[0].kind, score);
        assert!(convener.subjects.iter().any(|subject| subject.kind == item));
        let batches: BTreeMap<String, sharing::Batch> = [
            (convener.author.clone(), convener),
            (member.author.clone(), member),
        ]
        .into();
        let access = |reads: &[&str]| {
            json!({"declarations":{"local/rating":{"reads":[score, item],"writes":[]}},
                "approvals":{"local/rating":{space.clone():{"reads":reads,"writes":[]}}}})
        };
        let kinds = std::slice::from_ref(&score);
        let rows = |access: &Data, identity: &str| {
            shared_rows(&space, kinds, None, batches.clone(), access, identity)
        };
        // Score readable, item subject not: no row on that subject.
        assert!(rows(&access(&[&score]), "local/rating").is_empty());
        let both = rows(&access(&[&score, item]), "local/rating");
        assert!(!both.is_empty());
        assert!(both.iter().all(|row| row.kind == score));
        assert_eq!(rows(&access(&[]), "page").len(), both.len());
    }

    fn log(subject: &str, kind: &str, value: u8) -> Data {
        json!({"id":format!("a:{value}"),"space":"s","author":"self","voice":"self","subject":subject,
            "kind":kind,"value":[value],"basis":"opinion",
            "prov":{"capability":"local/rating","space":"s","source":""},"seq":value,"state":"stated"})
    }

    #[test]
    fn f_shr_8_pending_skips_unreadable_and_unresolvable_subjects() {
        let score = "local/rating#rating.score".to_string();
        let item = "local/rating#rating.item";
        let secret = "local/rating#rating.secret";
        let data = json!({"logs":[log("item:1", &score, 1), log("gone:1", &score, 2),
            log("secret:1", &score, 3)]});
        let access = json!({"declarations":{"local/rating":{"reads":[&score, item, secret],"writes":[]}},
            "approvals":{"local/rating":{"s":{"reads":[&score, item],"writes":[]}}}});
        let kind_of = |subject: &str| match subject {
            "item:1" => Some(item.to_string()),
            "secret:1" => Some(secret.to_string()),
            _ => None,
        };
        let rows = |identity: &str| {
            pending_rows(
                &data,
                "s",
                std::slice::from_ref(&score),
                None,
                &access,
                identity,
                &kind_of,
            )
            .expect("rows")
            .into_iter()
            .map(|row| row.subject)
            .collect::<Vec<_>>()
        };
        assert_eq!(rows("local/rating"), ["item:1"]);
        assert_eq!(rows("page"), ["secret:1", "item:1"]);
    }

    #[test]
    fn f_shr_9_members_report_seq_and_state() {
        let meta = json!({"own_key":"bob","convener":"alice","title":"Q1","asker":"local/attitudes",
            "joined":true,"members":["bob","cleo","dan"],"last_check":{
            "alice":{"state":"shared","reason":null,"seen":5},
            "bob":{"state":"silent","reason":"not_found","seen":7},
            "cleo":{"state":"excluded","reason":"equivocation","seen":9}}});
        let held: BTreeMap<String, u64> =
            [("alice".into(), 3), ("bob".into(), 2), ("cleo".into(), 4)].into();
        let info = space_info("s", &meta, &held).expect("info");
        let rows: Vec<_> = info
            .members
            .iter()
            .map(|m| {
                (
                    m.key.as_str(),
                    m.convener,
                    m.this_home,
                    format!("{:?}", m.state),
                    m.seq,
                    m.seen,
                    m.reason.as_deref(),
                )
            })
            .collect();
        assert_eq!(
            rows,
            [
                (
                    "alice",
                    true,
                    false,
                    "MemberState::Shared".into(),
                    Some(3),
                    Some(5),
                    None
                ),
                (
                    "bob",
                    false,
                    true,
                    "MemberState::Silent".into(),
                    Some(2),
                    Some(7),
                    Some("not_found")
                ),
                (
                    "cleo",
                    false,
                    false,
                    "MemberState::Excluded".into(),
                    Some(4),
                    Some(9),
                    Some("equivocation")
                ),
                (
                    "dan",
                    false,
                    false,
                    "MemberState::Missing".into(),
                    None,
                    None,
                    None
                ),
            ]
        );
        assert_eq!((info.title.as_str(), info.joined), ("Q1", true));
    }

    #[test]
    fn f_shr_10_unverified_offer_records_no_reason() {
        let mut data = json!({"shared_spaces":{"s":{"last_check":{}}}});
        let held = |_: &str| Ok(false);
        for code in ["bad_signature", "not_member", "form", "stale"] {
            assert_eq!(
                record_failure(&mut data, "s", None, "bob", code, &held),
                Ok(false)
            );
        }
        assert_eq!(data["shared_spaces"]["s"]["last_check"], json!({}));
        assert_eq!(
            record_failure(&mut data, "s", Some("cleo"), "bob", "wrong_author", &held),
            Ok(true)
        );
        assert_eq!(
            data["shared_spaces"]["s"]["last_check"]["cleo"]["reason"],
            "wrong_author"
        );
        assert_eq!(data["shared_spaces"]["s"]["last_check"]["bob"], Data::Null);
        assert_eq!(
            record_failure(&mut data, "s", None, "bob", "equivocation", &held),
            Ok(true)
        );
        assert_eq!(
            data["shared_spaces"]["s"]["last_check"]["bob"]["state"],
            "excluded"
        );
    }

    #[test]
    fn f_shr_7_fetch_exclusion_uses_expected_member() {
        assert_eq!(exclusion_target(Some("cleo"), "bob"), "cleo");
        assert_eq!(exclusion_target(None, "bob"), "bob");
        assert_eq!(blamed(Some("cleo"), "bob", "wrong_author"), Some("cleo"));
        assert_eq!(blamed(None, "bob", "bad_signature"), None);
    }

    #[test]
    fn f_shr_8_shared_subject_visibility_requires_both_kinds() {
        let space = "shared:example";
        let access = json!({"declarations":{"local/rating":{"reads":["local/rating#rating.score","local/rating#rating.item"],"writes":[]}},"approvals":{"local/rating":{space:{"reads":["local/rating#rating.score"],"writes":[]}}}});
        assert!(!shared_subject_visible(
            &access,
            "local/rating",
            space,
            None
        ));
        assert!(!shared_subject_visible(
            &access,
            "local/rating",
            space,
            Some("local/rating#rating.item")
        ));
        assert!(shared_subject_visible(
            &access,
            "page",
            space,
            Some("local/rating#rating.item")
        ));
    }

    #[test]
    fn f_shr_7_exclusion_is_sticky_and_silence_preserves_seen() {
        let mut data = json!({"shared_spaces":{"s":{"last_check":{"bob":{"state":"excluded","reason":"equivocation","seen":123},"cleo":{"state":"shared","reason":null,"seen":456}}}}});
        record_check(&mut data, "s", "bob", "bad_signature", true);
        assert_eq!(
            data["shared_spaces"]["s"]["last_check"]["bob"],
            json!({"state":"excluded","reason":"equivocation","seen":123})
        );
        record_check(&mut data, "s", "cleo", "not_found", true);
        assert_eq!(
            data["shared_spaces"]["s"]["last_check"]["cleo"],
            json!({"state":"silent","reason":"not_found","seen":456})
        );
    }

    fn followed(
        key: &str,
        location: Option<&str>,
        compromised: bool,
    ) -> followed_keys::FollowedKey {
        followed_keys::FollowedKey {
            key: key.into(),
            location: location.map(str::to_string),
            compromised,
        }
    }

    #[test]
    fn f_shr_5_s406_ac4_only_followed_trusted_located_members_are_asked() {
        let list = vec![
            followed("alice", Some("https://alice.example/"), false),
            followed("bob", Some("https://bob.example/"), true),
            followed("cleo", None, false),
        ];
        assert_eq!(fetch_plan("alice", &list), Ok(()));
        assert_eq!(fetch_plan("bob", &list), Err("compromised".into()));
        assert_eq!(fetch_plan("cleo", &list), Err("no_location".into()));
        assert_eq!(fetch_plan("dana", &list), Err("not_followed".into()));
    }

    #[test]
    fn f_shr_7_s406_ac4_followed_read_answers_map_to_reasons() {
        let ok =
            |status, body: Vec<u8>| fetch_outcome(Ok(followed_read::Response { status, body }));
        assert_eq!(ok(200, vec![1, 2, 3]), Ok(vec![1, 2, 3]));
        assert_eq!(
            ok(200, vec![0; MAX_FETCH_BYTES]).map(|b| b.len()),
            Ok(MAX_FETCH_BYTES)
        );
        assert_eq!(
            ok(200, vec![0; MAX_FETCH_BYTES + 1]),
            Err("too_large".into())
        );
        assert_eq!(ok(404, vec![]), Err("not_found".into()));
        assert_eq!(ok(410, vec![]), Err("not_found".into()));
        assert_eq!(ok(302, vec![]), Err("unreachable".into()));
        assert_eq!(ok(500, vec![]), Err("unreachable".into()));
        for (error, code) in [
            (followed_read::Error::NotEligible, "not_eligible"),
            (followed_read::Error::NoApp, "unavailable"),
            (followed_read::Error::Unavailable, "unavailable"),
            (followed_read::Error::InvalidBase, "invalid_location"),
            (followed_read::Error::TooLarge, "too_large"),
            (followed_read::Error::InvalidPath, "unreachable"),
            (followed_read::Error::Timeout, "unreachable"),
            (followed_read::Error::Failed, "unreachable"),
        ] {
            assert_eq!(fetch_outcome(Err(error)), Err(code.into()));
        }
    }

    #[test]
    fn f_shr_5_s406_ac2_batch_path_is_relative_to_the_followed_base() {
        let space = "shared:8iybxo9eeqriirizbkuw4g56z1qjomgxf5njpdgy3ik9nkzwcagy.00112233445566778899aabbccddeeff";
        assert_eq!(
            batch_path(space),
            Ok("attitudes/8iybxo9eeqriirizbkuw4g56z1qjomgxf5njpdgy3ik9nkzwcagy.00112233445566778899aabbccddeeff.batch".into())
        );
        assert_eq!(batch_path("local/space"), Err("not_shared".into()));
    }

    fn recording<'a>(
        store: &'a BTreeMap<String, Vec<u8>>,
        asked: &'a RefCell<Vec<String>>,
    ) -> impl Fn(&str) -> Result<Option<Vec<u8>>, String> + 'a {
        move |key| {
            asked.borrow_mut().push(key.to_string());
            Ok(store.get(key).cloned())
        }
    }

    fn two_spaces() -> Data {
        json!({"next":4,
            "subjects":[{"id":"x:1","space":"a","kind":"k"},{"id":"x:2","space":"b","kind":"k"}],
            "logs":[{"id":"a:3","space":"b","subject":"x:2","kind":"k","state":"stated"}],
            "claims":[],"declarations":{},"approvals":{}})
    }

    #[test]
    fn s282_keys_are_unambiguous_and_bounded() {
        assert_ne!(
            keyed("attitudes-v2-subject:", "a:b"),
            keyed("attitudes-v2-subject:", "a/b")
        );
        assert_ne!(
            keyed("attitudes-v2-subject:", "a"),
            keyed("attitudes-v2-space:", "a")
        );
        assert_eq!(
            keyed("attitudes-v2-space:", "é"),
            "attitudes-v2-space:h:c3a9"
        );
        assert!(keyed("attitudes-v2-space:", &"s".repeat(510)).len() <= 1024);
        assert_ne!(
            keyed("attitudes-v2-space:", &format!("{}a", "s".repeat(510))),
            keyed("attitudes-v2-space:", &format!("{}b", "s".repeat(510)))
        );
    }

    #[test]
    fn s590_ac1_local_write_stages_only_one_space() {
        let data = two_spaces();
        let store: BTreeMap<_, _> = shards(&data).unwrap().into_iter().collect();
        let asked = RefCell::new(Vec::new());
        let staged = RefCell::new(Vec::new());
        let get = recording(&store, &asked);
        let mut local = read_write_space_with(&get, "a", "page").unwrap();
        local["next"] = json!(7);
        local["subjects"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":"x:7","space":"a","kind":"k"}));
        save_space_with(&local, "a", &|key, bytes| {
            staged.borrow_mut().push((key.to_string(), bytes.to_vec()));
            Ok(())
        })
        .unwrap();
        assert!(!asked.borrow().contains(&"attitudes-v1".to_string()));
        assert!(
            !staged
                .borrow()
                .iter()
                .any(|(key, _)| key == "attitudes-v1" || key == &keyed("attitudes-v2-space:", "b"))
        );
        assert!(
            staged
                .borrow()
                .iter()
                .any(|(key, _)| key == &keyed("attitudes-v2-space:", "a"))
        );
    }

    #[test]
    fn s590_ac1_state_retract_claim_touch_only_their_space() {
        let mut data = two_spaces();
        data["declarations"]["pub/cap"] =
            json!({"reads":["k"],"writes":["pub/cap#score.v","pub/cap#work"]});
        data["approvals"]["pub/cap"]["a"] =
            json!({"reads":["k"],"writes":["pub/cap#score.v","pub/cap#work"]});
        let store = RefCell::new(
            shards(&data)
                .unwrap()
                .into_iter()
                .collect::<BTreeMap<_, _>>(),
        );
        let asked = RefCell::new(Vec::<String>::new());
        let staged = RefCell::new(Vec::<String>::new());
        let get = |key: &str| {
            asked.borrow_mut().push(key.to_string());
            Ok(store.borrow().get(key).cloned())
        };
        let put = |key: &str, bytes: &[u8]| {
            staged.borrow_mut().push(key.to_string());
            store.borrow_mut().insert(key.to_string(), bytes.to_vec());
            Ok(())
        };
        assert_eq!(
            append_write_with(
                &get,
                &put,
                "pub/cap",
                "a",
                "x:1",
                "pub/cap#score.v",
                &[1],
                "opinion",
                "probe",
                "agent:pub/cap",
                "stated"
            ),
            Ok("a:4".into())
        );
        assert_eq!(
            retract_write_with(
                &get,
                &put,
                "pub/cap",
                "a",
                "x:1",
                "pub/cap#score.v",
                "agent:pub/cap"
            ),
            Ok(())
        );
        assert_eq!(
            claim_write_with(&get, &put, "pub/cap", "a", "pub/cap#work", "x:1", 10, 1),
            Ok(())
        );
        let b = keyed("attitudes-v2-space:", "b");
        assert!(
            !asked
                .borrow()
                .iter()
                .any(|key| key == "attitudes-v1" || key == &b)
        );
        assert!(
            !staged
                .borrow()
                .iter()
                .any(|key| key == "attitudes-v1" || key == &b)
        );
        let index = decode_state(store.borrow().get("attitudes-v2-index").unwrap()).unwrap();
        assert_eq!(index["space_revisions"]["a"], 3);
    }

    #[test]
    fn s590_r1_local_write_rejects_duplicate_subject_key() {
        let mut data = two_spaces();
        data["space_keys"] = json!(["a", "b"]);
        let duplicate = data["subjects"][0].clone();
        data["subjects"].as_array_mut().unwrap().push(duplicate);
        let staged = RefCell::new(Vec::new());
        assert_eq!(
            save_space_with(&data, "a", &|key, _| {
                staged.borrow_mut().push(key.to_string());
                Ok(())
            }),
            Err("state_key_collision".into())
        );
        assert!(staged.borrow().is_empty());
    }

    #[test]
    fn s590_r1_local_write_rejects_subject_key_from_other_space() {
        let data = json!({"subjects":[{"id":"x:1","space":"a"}]});
        let stored = serde_json::to_vec(&json!({"id":"x:1","space":"b"})).unwrap();
        assert_eq!(
            check_existing_subject_keys(&data, &|key| {
                assert_eq!(key, keyed("attitudes-v2-subject:", "x:1"));
                Ok(Some(stored.clone()))
            }),
            Err("state_key_collision".into())
        );
    }

    #[test]
    fn s590_r1_page_marker_lists_all_index_spaces() {
        let mut data = two_spaces();
        data["space_keys"] = json!(["a", "b"]);
        let changes = changed_spaces_from(&data, "page", None).unwrap();
        assert_eq!(changes.spaces, ["a", "b"]);
    }

    #[test]
    fn s590_ac1_thirty_writes_in_built_home_match_fresh_home() {
        // Count the bytes moved by the complete 30-write loop. Wall-clock
        // comparisons in parallel Wasm unit tests vary with host scheduling.
        fn import(mut seed: Data) -> usize {
            let store = RefCell::new(
                shards(&seed)
                    .unwrap()
                    .into_iter()
                    .collect::<BTreeMap<_, _>>(),
            );
            let moved = Cell::new(0_usize);
            for item in 0..30 {
                let mut data = read_write_space_with(
                    &|key| {
                        let value = store.borrow().get(key).cloned();
                        moved.set(moved.get() + value.as_ref().map_or(0, Vec::len));
                        Ok(value)
                    },
                    "a",
                    "page",
                )
                .unwrap();
                let seq = next(&mut data).unwrap();
                data["logs"].as_array_mut().unwrap().push(json!({"id":format!("a:{seq}"),"space":"a","subject":"x:1","kind":"k","state":"stated","value":[item]}));
                save_write_space_with(&data, "a", &|key, bytes| {
                    moved.set(moved.get() + bytes.len());
                    store.borrow_mut().insert(key.to_string(), bytes.to_vec());
                    Ok(())
                })
                .unwrap();
            }
            // Ensure the loop's results were retained, including all 30 rows.
            seed =
                read_space_with(&|key| Ok(store.borrow().get(key).cloned()), "a", "page").unwrap();
            assert_eq!(array(&seed, "logs").unwrap().len(), 30);
            moved.get()
        }
        let fresh = two_spaces();
        let mut built = fresh.clone();
        for space_number in 0..16 {
            for item_number in 0..40 {
                built["subjects"].as_array_mut().unwrap().push(json!({"id":format!("other:{space_number}:{item_number}"),"space":format!("other:{space_number}"),"kind":"k"}));
                built["logs"].as_array_mut().unwrap().push(json!({"id":format!("other-a:{space_number}:{item_number}"),"space":format!("other:{space_number}"),"kind":"k","state":"stated"}));
            }
        }
        let fresh_bytes = import(fresh);
        let built_bytes = import(built);
        assert!(
            built_bytes <= fresh_bytes * 2,
            "30 writes moved {built_bytes} bytes with 16 unrelated spaces versus {fresh_bytes} fresh"
        );
    }

    #[test]
    fn regress_s590_member_batch_reports_shared_space() {
        let seed = [
            0x9d, 0x61, 0xb1, 0x9d, 0xef, 0xfd, 0x5a, 0x60, 0xba, 0x84, 0x4a, 0xf4, 0x92, 0xec,
            0x2c, 0xc4, 0x44, 0x49, 0xc5, 0x69, 0x7b, 0x32, 0x69, 0x19, 0x70, 0x3b, 0xac, 0x03,
            0x1c, 0xae, 0x7f, 0x60,
        ];
        let pair = ed25519_compact::KeyPair::from_seed(ed25519_compact::Seed::new(seed));
        let convener = "47pjoycnsrfmxikm95jh13y88e8qnhzu5kungjpxyepgt7a8krpy";
        let own = "8iybxo9eeqriirizbkuw4g56z1qjomgxf5njpdgy3ik9nkzwcagy";
        let space = format!("shared:{convener}.00112233445566778899aabbccddeeff");
        let item = format!("local/reader#item.x:{convener}.1");
        let batch = sharing::Batch {
            space: space.clone(),
            author: convener.into(),
            seq: 1,
            roster: Some(("Q1".into(), vec![own.into()])),
            subjects: vec![sharing::Subject {
                id: item.clone(),
                kind: "local/reader#item.x".into(),
                title: "Ship weekly".into(),
                body: String::new(),
                refs: vec![],
                capability: "local/reader".into(),
            }],
            attitudes: vec![sharing::Attitude {
                voice: "self".into(),
                subject: item,
                kind: "local/reader#rating.score".into(),
                value: vec![7],
                basis: 0,
                capability: "local/reader".into(),
                source: String::new(),
            }],
        };
        let payload = sharing::encode_payload(&batch).expect("payload");
        let signature = pair.sk.sign(
            sharing::signed_message("local/attitudes", &payload).expect("message"),
            None,
        );
        let bytes = sharing::encode_file(&sharing::File {
            asker: "local/attitudes".into(),
            signature: signature.as_ref().to_vec(),
            payload,
        })
        .expect("signed file");
        let space = space.as_str();
        let kinds = ["local/reader#item.x", "local/reader#rating.score"];
        let mut initial = load_with(&|_| Ok(None)).expect("state");
        initial["shared_spaces"][space] = json!({"title":"","convener":convener,"own_key":own,"asker":null,"joined":false,"members":[],"last_check":{}});
        initial["declarations"]["local/reader"] = json!({"reads":kinds,"writes":[]});
        initial["approvals"]["local/reader"][space] = json!({"reads":kinds,"writes":[]});
        let committed = RefCell::new(BTreeMap::<String, Vec<u8>>::new());
        save_with(&initial, &|key, bytes| {
            committed.borrow_mut().insert(key.into(), bytes.to_vec());
            Ok(())
        })
        .expect("initial save");
        let before = load_with(&|key| Ok(committed.borrow().get(key).cloned())).expect("state");
        let marker = changed_spaces_from(&before, "local/reader", None)
            .expect("marker")
            .marker;
        let offered = ingest_write_with(
            &|key| Ok(committed.borrow().get(key).cloned()),
            &|key, bytes| {
                committed.borrow_mut().insert(key.into(), bytes.to_vec());
                Ok(())
            },
            space,
            &bytes,
            None,
            &[(convener.to_string(), false)],
        );
        assert_eq!(offered, Ok(Ok("accepted".into())));
        let after = load_with(&|key| Ok(committed.borrow().get(key).cloned())).expect("state");
        let changes = changed_spaces_from(&after, "local/reader", Some(&marker)).expect("changes");
        assert!(
            changes.reread_all || changes.spaces == [space],
            "a readable shared space whose member batch arrived was omitted: {changes:?}"
        );
        assert_eq!(
            ingest_write_with(
                &|key| Ok(committed.borrow().get(key).cloned()),
                &|key, bytes| {
                    committed.borrow_mut().insert(key.into(), bytes.to_vec());
                    Ok(())
                },
                space,
                &bytes,
                None,
                &[(convener.to_string(), false)]
            ),
            Ok(Ok("unchanged".into()))
        );
        let unchanged = load_with(&|key| Ok(committed.borrow().get(key).cloned())).unwrap();
        assert_eq!(
            unchanged["space_revisions"][space],
            after["space_revisions"][space]
        );
    }

    /// A candidate public-key hash an attacker can compute independently.
    fn adv_s590_real_host_epoch(own_key: &str) -> String {
        use std::hash::{Hash, Hasher};
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        own_key.to_string().hash(&mut hash);
        format!("{:016x}", hash.finish())
    }

    #[test]
    fn adv_s590_marker_epoch_confirms_home_public_key() {
        let own = "8iybxo9eeqriirizbkuw4g56z1qjomgxf5njpdgy3ik9nkzwcagy";
        let other = "47pjoycnsrfmxikm95jh13y88e8qnhzu5kungjpxyepgt7a8krpy";
        let space = format!("shared:{own}.00112233445566778899aabbccddeeff");
        let mut data =
            json!({"next":1,"subjects":[],"logs":[],"claims":[],"declarations":{},"approvals":{}});
        data["marker_epoch"] = json!(new_marker_epoch());
        data["declarations"]["local/reader"] = json!({"reads":["local/reader#item.x"],"writes":[]});
        data["approvals"]["local/reader"][space.as_str()] =
            json!({"reads":["local/reader#item.x"],"writes":[]});
        bump_space(&mut data, &space).unwrap();
        let marker: Data = serde_json::from_str(
            &changed_spaces_from(&data, "local/reader", None)
                .unwrap()
                .marker,
        )
        .unwrap();
        let epoch = marker["epoch"].as_str().unwrap();
        let confirmed: Vec<&str> = [own, other]
            .into_iter()
            .filter(|key| adv_s590_real_host_epoch(key) == epoch)
            .collect();
        assert!(
            confirmed.is_empty(),
            "marker epoch {epoch} confirms the home key {confirmed:?}"
        );
    }

    #[test]
    fn adv_s590_reinstalled_home_accepts_stale_marker() {
        let home = |title: &str, epoch: String| {
            let mut d = json!({"next":2,"subjects":[{"id":"x:1","space":"a","kind":"k","title":title}],
            "logs":[],"claims":[],"declarations":{},"approvals":{}});
            d["marker_epoch"] = json!(epoch);
            d["declarations"]["local/reader"] =
                json!({"reads":["local/reader#item.x"],"writes":[]});
            d["approvals"]["local/reader"]["a"] =
                json!({"reads":["local/reader#item.x"],"writes":[]});
            d
        };
        let mut before = home("old", new_marker_epoch());
        for _ in 0..3 {
            bump_space(&mut before, "a").unwrap();
        }
        let stale = changed_spaces_from(&before, "local/reader", None)
            .unwrap()
            .marker;
        let mut after = home("new", new_marker_epoch());
        for _ in 0..3 {
            bump_space(&mut after, "a").unwrap();
        }
        let changes = changed_spaces_from(&after, "local/reader", Some(&stale)).unwrap();
        assert!(
            changes.reread_all || changes.spaces == ["a"],
            "stale marker from before the wipe was accepted: {changes:?}"
        );
    }

    #[test]
    fn s590_r2_rebuilt_index_replaces_stale_backup_epoch() {
        let mut data = json!({"marker_epoch":"old-generation"});
        refresh_marker_epoch(&mut data, false);
        assert_ne!(data["marker_epoch"], "old-generation");
        let current = data["marker_epoch"].clone();
        refresh_marker_epoch(&mut data, true);
        assert_eq!(data["marker_epoch"], current);
    }

    #[test]
    fn s601_rebuilt_index_rejects_old_marker() {
        let mut data = json!({"declarations": {"local/reader": {"reads": ["local/reader#item.x"], "writes": []}},
            "approvals": {"local/reader": {"a": {"reads": ["local/reader#item.x"], "writes": []}}},
            "space_revisions": {"a": 1}, "marker_epoch": new_marker_epoch()});
        let old = changed_spaces_from(&data, "local/reader", None)
            .expect("initial marker")
            .marker;
        let previous_epoch = data["marker_epoch"].clone();
        refresh_marker_epoch(&mut data, false);
        assert_ne!(data["marker_epoch"], previous_epoch);
        let changed =
            changed_spaces_from(&data, "local/reader", Some(&old)).expect("rebuilt index marker");
        assert!(changed.reread_all);
        assert_eq!(changed.spaces, ["a"]);
    }

    #[test]
    fn s608_ac2_old_epoch_marker_survives_until_rebuild() {
        let mut data = json!({
            "declarations": {"local/reader": {"reads": ["local/reader#item.x"], "writes": []}},
            "approvals": {"local/reader": {"a": {"reads": ["local/reader#item.x"], "writes": []}}},
            "space_revisions": {"a": 1},
            "marker_epoch": "0123456789abcdef0123456789abcdef"
        });
        let old = changed_spaces_from(&data, "local/reader", None)
            .unwrap()
            .marker;
        let same = changed_spaces_from(&data, "local/reader", Some(&old)).unwrap();
        assert!(!same.reread_all);
        assert!(same.spaces.is_empty());

        refresh_marker_epoch(&mut data, false);
        let rebuilt = changed_spaces_from(&data, "local/reader", Some(&old)).unwrap();
        // F-SAF-1: the rebuilt index invalidates a prior marker for this reader.
        assert!(rebuilt.reread_all);
        assert_eq!(rebuilt.spaces, ["a"]);

        let undeclared = changed_spaces_from(&data, "local/stranger", Some(&old)).unwrap();
        assert!(undeclared.spaces.is_empty());
    }

    #[test]
    fn adv_s590_two_fresh_indexes_get_distinct_epochs() {
        let home = || {
            let mut d = json!({"next":4,"subjects":[{"id":"x:1","space":"a","kind":"k"},{"id":"x:2","space":"b","kind":"k"}],
              "logs":[{"id":"a:3","space":"b","subject":"x:2","kind":"k","state":"stated"}],"claims":[],"declarations":{},"approvals":{}});
            d["declarations"]["local/reader"] =
                json!({"reads":["local/reader#item.x"],"writes":[]});
            d["approvals"]["local/reader"]["a"] =
                json!({"reads":["local/reader#item.x"],"writes":[]});
            d
        };
        let save = || {
            let captured = RefCell::new(BTreeMap::new());
            save_with(&home(), &|key, bytes| {
                captured
                    .borrow_mut()
                    .insert(key.to_string(), bytes.to_vec());
                Ok(())
            })
            .unwrap();
            let mut data = load_with(&|key| Ok(captured.borrow().get(key).cloned())).unwrap();
            bump_space(&mut data, "a").unwrap();
            data
        };
        let early = save();
        let late = save();
        let first = changed_spaces_from(&early, "local/reader", None).unwrap();
        let second = changed_spaces_from(&late, "local/reader", None).unwrap();
        assert_ne!(early["marker_epoch"], late["marker_epoch"]);
        assert_ne!(first.marker, second.marker); // a new epoch must invalidate old markers
    }

    #[test]
    fn s590_ac2_ac3_marker_reports_only_readable_spaces() {
        let mut data = two_spaces();
        data["marker_epoch"] = json!("fixed-nonce");
        data["declarations"]["local/reader"] = json!({"reads":["local/reader#item.x"],"writes":[]});
        data["approvals"]["local/reader"]["a"] =
            json!({"reads":["local/reader#item.x"],"writes":[]});
        data["approvals"]["local/reader"]["c"] =
            json!({"reads":["local/reader#item.x","local/other#undeclared"],"writes":[]});
        bump_space(&mut data, "a").unwrap();
        let first = changed_spaces_from(&data, "local/reader", None).unwrap();
        assert!(first.reread_all);
        assert_eq!(first.spaces, ["a", "c"]);
        let before = first.marker;
        bump_space(&mut data, "b").unwrap();
        let hidden = changed_spaces_from(&data, "local/reader", Some(&before)).unwrap();
        assert!(!hidden.reread_all);
        assert!(hidden.spaces.is_empty());
        assert_eq!(hidden.marker, before);
        bump_space(&mut data, "a").unwrap();
        bump_space(&mut data, "a").unwrap();
        bump_space(&mut data, "c").unwrap();
        let visible = changed_spaces_from(&data, "local/reader", Some(&before)).unwrap();
        assert!(!visible.reread_all);
        assert_eq!(visible.spaces, ["a", "c"]);
        assert!(
            changed_spaces_from(&data, "local/reader", Some("unknown"))
                .unwrap()
                .reread_all
        );
        for _ in 0..257 {
            bump_space(&mut data, "a").unwrap();
        }
        assert!(
            changed_spaces_from(&data, "local/reader", Some(&before))
                .unwrap()
                .reread_all
        );
        let mut regrant = two_spaces();
        regrant["marker_epoch"] = json!("fixed-nonce");
        regrant["declarations"]["local/reader"] =
            json!({"reads":["local/reader#item.x","local/other#undeclared"],"writes":[]});
        regrant["approvals"]["local/reader"]["a"] =
            json!({"reads":["local/reader#item.x","local/other#undeclared"],"writes":[]});
        regrant["approvals"]["local/reader"]["c"] =
            json!({"reads":["local/reader#item.x","local/other#undeclared"],"writes":[]});
        assert!(
            changed_spaces_from(&regrant, "local/reader", Some(&before))
                .unwrap()
                .reread_all
        );
        regrant["approvals"]["local/reader"]["d"] =
            json!({"reads":["local/reader#item.x"],"writes":[]});
        assert_eq!(
            changed_spaces_from(&regrant, "local/reader", Some(&before))
                .unwrap()
                .spaces,
            ["a", "c", "d"]
        );
        data["marker_epoch"] = json!("another-home");
        assert!(
            changed_spaces_from(&data, "local/reader", Some(&before))
                .unwrap()
                .reread_all
        );
    }

    #[test]
    fn s590_ac3_no_read_grant_gets_stable_marker_for_hidden_writes() {
        // F-SAF-1: even the marker must not reveal activity in an unreadable space.
        let mut data = two_spaces();
        let before = changed_spaces_from(&data, "local/stranger", None).unwrap();
        data["marker_epoch"] = json!("created-by-hidden-write");
        bump_space(&mut data, "b").unwrap();
        let after = changed_spaces_from(&data, "local/stranger", Some(&before.marker)).unwrap();
        assert!(after.spaces.is_empty());
        assert!(!after.reread_all);
        assert_eq!(before.marker, after.marker);
    }

    #[test]
    fn s590_ac3_legacy_marker_does_not_expose_unreadable_migration() {
        // F-SAF-1: the first hidden write can migrate a v1 home without
        // changing a subscriber's marker for an untouched readable space.
        let mut data = two_spaces();
        data["declarations"]["local/reader"] = json!({"reads":["local/reader#item.x"],"writes":[]});
        data["approvals"]["local/reader"]["a"] =
            json!({"reads":["local/reader#item.x"],"writes":[]});
        let before = changed_spaces_from(&data, "local/reader", None).unwrap();
        data["marker_epoch"] = json!("created-by-hidden-write");
        bump_space(&mut data, "b").unwrap();
        let after = changed_spaces_from(&data, "local/reader", Some(&before.marker)).unwrap();
        assert_eq!(before.marker, after.marker);
        assert!(after.spaces.is_empty());
        assert!(!after.reread_all);
    }

    #[test]
    fn s590_ac3_first_migration_bumps_only_the_changed_space() {
        // F-SAF-1: the v1 backup is the comparison baseline when v2 shards
        // have not yet been written; migrating an untouched space is silent.
        let legacy: BTreeMap<_, _> = shards(&two_spaces()).unwrap().into_iter().collect();
        let mut changed = two_spaces();
        changed["logs"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":"a:4","space":"b","subject":"x:2","kind":"k","state":"stated"}));
        let proposed: BTreeMap<_, _> = shards(&changed).unwrap().into_iter().collect();
        let a = keyed("attitudes-v2-space:", "a");
        let b = keyed("attitudes-v2-space:", "b");
        assert!(same_space_shard(None, Some(&legacy), &proposed, &a));
        assert!(!same_space_shard(None, Some(&legacy), &proposed, &b));
    }

    #[test]
    fn s282_ac1_subject_fetches_only_its_key_and_access() {
        let store: BTreeMap<_, _> = shards(&two_spaces()).unwrap().into_iter().collect();
        let asked = RefCell::new(Vec::new());
        let subject = read_subject_with(&recording(&store, &asked), "x:1")
            .unwrap()
            .unwrap();
        assert_eq!(subject["space"], "a");
        assert_eq!(asked.into_inner(), [keyed("attitudes-v2-subject:", "x:1")]);
    }

    #[test]
    fn s622_ac1_caller_grants_are_not_in_shared_access_record() {
        // F-SAF-1: adding approvals in other spaces does not enlarge the
        // access record that every local call reads and stages.
        let mut data = two_spaces();
        data["declarations"]["local/reader"] = json!({"reads":["local/reader#item.x"],"writes":[]});
        data["approvals"]["local/reader"]["a"] =
            json!({"reads":["local/reader#item.x"],"writes":[]});
        data["declarations"]["local/other"] = json!({"reads":["local/reader#item.x"],"writes":[]});
        data["approvals"]["local/other"]["a"] =
            json!({"reads":["local/reader#item.x"],"writes":[]});
        let one: BTreeMap<_, _> = shards(&data).unwrap().into_iter().collect();
        for n in 0..16 {
            data["approvals"]["local/other"][format!("extra-{n}")] =
                json!({"reads":["local/reader#item.x"],"writes":[]});
            data["role_enabled"]["local/other"][format!("extra-{n}")]["rater"] = json!(true);
            data["demo_spaces"][format!("extra-{n}")] = json!(true);
        }
        let many: BTreeMap<_, _> = shards(&data).unwrap().into_iter().collect();
        assert_eq!(one["attitudes-v2-access"], many["attitudes-v2-access"]);
        assert_eq!(
            one[&keyed("attitudes-v2-grants:", "local/reader")],
            many[&keyed("attitudes-v2-grants:", "local/reader")]
        );
        let measure = |store: &BTreeMap<String, Vec<u8>>| {
            let asked = RefCell::new(Vec::new());
            let _ = read_space_with(&recording(store, &asked), "a", "local/reader").unwrap();
            let keys = asked.into_inner();
            let bytes = keys
                .iter()
                .map(|key| store.get(key).map_or(0, Vec::len))
                .sum::<usize>();
            (keys, bytes)
        };
        let (one_keys, one_bytes) = measure(&one);
        let (many_keys, many_bytes) = measure(&many);
        assert_eq!(one_keys, many_keys);
        assert_eq!(
            many_bytes - one_bytes,
            many["attitudes-v2-index"].len() - one["attitudes-v2-index"].len()
        );
        let asked = RefCell::new(Vec::new());
        let access = read_access_with_identity(&recording(&many, &asked), "local/reader").unwrap();
        assert!(access::can_read(
            &access,
            "local/reader",
            "a",
            "local/reader#item.x"
        ));
        assert!(!access::can_read(
            &access,
            "local/other",
            "a",
            "local/reader#item.x"
        ));
        assert_eq!(
            asked.into_inner(),
            [
                "attitudes-v2-access".to_string(),
                "attitudes-v2-index".to_string(),
                keyed("attitudes-v2-grants:", "local/reader")
            ]
        );
    }

    #[test]
    fn s622_ac4_origin_main_home_survives_every_migration_prefix() {
        // F-SAF-1: s622_fixture::ORIGIN_MAIN_HOME was written by
        // origin/main 88c1b1c's save_with in a temporary unit test. It holds
        // sixteen spaces, three identities, stated and draft logs, a claim,
        // a role and its enablement, a demo flag and a shared-space record.
        let encoded: BTreeMap<String, String> =
            serde_json::from_str(s622_fixture::ORIGIN_MAIN_HOME).unwrap();
        let old: BTreeMap<String, Vec<u8>> = encoded
            .into_iter()
            .map(|(key, value)| (key, value.into_bytes()))
            .collect();
        let expected = decode_state(&old["attitudes-v1"]).unwrap();
        let semantic = |value: &Data| {
            let mut value = value.clone();
            for field in [
                "space_keys",
                "space_revisions",
                "marker_epoch",
                "meta_keys",
                "grant_keys",
            ] {
                value.as_object_mut().unwrap().remove(field);
            }
            for field in ["subjects", "logs", "claims"] {
                value[field]
                    .as_array_mut()
                    .unwrap()
                    .sort_by_key(|row| row["id"].as_str().unwrap_or("").to_string());
            }
            value
        };
        let read =
            |store: &BTreeMap<String, Vec<u8>>| load_with(&|key| Ok(store.get(key).cloned()));
        let before = read(&old).unwrap();
        assert_eq!(semantic(&before), semantic(&expected));
        let local =
            read_write_space_with(&|key| Ok(old.get(key).cloned()), "s0", "local/a").unwrap();
        let migrated = RefCell::new(old.clone());
        save_write_space_with(&local, "s0", &|key, bytes| {
            migrated.borrow_mut().insert(key.into(), bytes.to_vec());
            Ok(())
        })
        .unwrap();
        assert_eq!(
            semantic(&read(&migrated.borrow()).unwrap()),
            semantic(&expected)
        );
        for field in ["subjects", "logs", "claims"] {
            assert_eq!(
                read(&migrated.borrow()).unwrap()[field],
                before[field],
                "{field} stored order"
            );
        }
        let staged = RefCell::new(Vec::<(String, Vec<u8>)>::new());
        save_with(&before, &|key, bytes| {
            staged.borrow_mut().push((key.into(), bytes.to_vec()));
            Ok(())
        })
        .unwrap();
        let staged = staged.into_inner();
        for prefix in 0..=staged.len() {
            let mut partial = old.clone();
            for (key, bytes) in staged.iter().take(prefix) {
                partial.insert(key.clone(), bytes.clone());
            }
            match read(&partial) {
                Ok(actual) => {
                    assert_eq!(semantic(&actual), semantic(&expected), "prefix {prefix}");
                    for field in ["subjects", "logs", "claims"] {
                        assert_eq!(
                            actual[field], before[field],
                            "prefix {prefix} {field} stored order"
                        );
                    }
                }
                Err(error) => {
                    assert_eq!(error, "corrupt_store", "prefix {prefix}");
                    assert!(
                        staged[..prefix]
                            .iter()
                            .any(|(key, _)| key == "attitudes-v2-index")
                            && !staged[..prefix]
                                .iter()
                                .any(|(key, _)| key == "attitudes-v2-access"),
                        "unexpected unreadable prefix {prefix}"
                    );
                }
            }
        }
        let mut access_only = old.clone();
        let new_access = staged
            .iter()
            .find(|(key, _)| key == "attitudes-v2-access")
            .unwrap();
        access_only.insert(new_access.0.clone(), new_access.1.clone());
        assert!(matches!(read(&access_only), Err(ref error) if error == "corrupt_store"));
        let mut without_index = old.clone();
        for (key, bytes) in &staged {
            if key != "attitudes-v2-index" {
                without_index.insert(key.clone(), bytes.clone());
            }
        }
        assert!(matches!(read(&without_index), Err(ref error) if error == "corrupt_store"));
        let mut missing_grant = migrated.into_inner();
        missing_grant.remove(&keyed("attitudes-v2-grants:", "local/a"));
        assert!(matches!(read(&missing_grant), Err(ref error) if error == "corrupt_store"));
        let mut missing_meta = missing_grant.clone();
        missing_meta.insert(
            keyed("attitudes-v2-grants:", "local/a"),
            staged
                .iter()
                .find(|(key, _)| key == &keyed("attitudes-v2-grants:", "local/a"))
                .unwrap()
                .1
                .clone(),
        );
        missing_meta.remove(&keyed("attitudes-v2-meta:", "s0"));
        assert!(matches!(read(&missing_meta), Err(ref error) if error == "corrupt_store"));
    }

    fn s622_fixture_store() -> BTreeMap<String, Vec<u8>> {
        let encoded: BTreeMap<String, String> =
            serde_json::from_str(s622_fixture::ORIGIN_MAIN_HOME).unwrap();
        encoded
            .into_iter()
            .map(|(k, v)| (k, v.into_bytes()))
            .collect()
    }

    fn s622_staged(old: &BTreeMap<String, Vec<u8>>) -> Vec<(String, Vec<u8>)> {
        let before = load_with(&|key| Ok(old.get(key).cloned())).unwrap();
        let staged = RefCell::new(Vec::new());
        save_with(&before, &|key, bytes| {
            staged.borrow_mut().push((key.into(), bytes.to_vec()));
            Ok(())
        })
        .unwrap();
        staged.into_inner()
    }

    #[test]
    fn s622_r2_new_access_with_old_index_is_corrupt_for_local_write() {
        let old = s622_fixture_store();
        let mut partial = old.clone();
        for (key, bytes) in s622_staged(&old) {
            if key != "attitudes-v2-index" {
                partial.insert(key, bytes);
            }
        }
        let read = read_write_space_with(&|key| Ok(partial.get(key).cloned()), "s0", "local/a");
        assert!(
            matches!(read, Err(ref e) if e == "corrupt_store"),
            "{:?}",
            read.map(|_| ())
        );
        let get = |key: &str| Ok(partial.get(key).cloned());
        assert!(matches!(load_with(&get), Err(ref e) if e == "corrupt_store"));
        assert!(
            matches!(read_access_with_identity(&get, "local/a"), Err(ref e) if e == "corrupt_store")
        );
        assert!(
            matches!(read_space_with(&get, "s0", "local/a"), Err(ref e) if e == "corrupt_store")
        );
    }

    #[test]
    fn s622_r3_old_access_with_new_index_is_corrupt_for_every_reader() {
        let old = s622_fixture_store();
        let mut partial = old.clone();
        let (key, bytes) = s622_staged(&old)
            .into_iter()
            .find(|(key, _)| key == "attitudes-v2-index")
            .unwrap();
        partial.insert(key, bytes);
        let get = |key: &str| Ok(partial.get(key).cloned());
        assert!(matches!(load_with(&get), Err(ref e) if e == "corrupt_store"));
        assert!(
            matches!(read_access_with_identity(&get, "local/a"), Err(ref e) if e == "corrupt_store")
        );
        assert!(
            matches!(read_space_with(&get, "s0", "local/a"), Err(ref e) if e == "corrupt_store")
        );
        assert!(
            matches!(read_write_space_with(&get, "s0", "local/a"), Err(ref e) if e == "corrupt_store")
        );
    }

    #[test]
    fn s622_r2_failed_withdrawal_meta_tombstone_does_not_restore_role() {
        const K: &str = "local/b#item.x";
        let mut data = json!({"next":4,"subjects":[{"id":"x:1","space":"a","kind":K}],
            "logs":[],"claims":[],"declarations":{},"approvals":{}});
        access::declare(&mut data, "local/b", vec![K.into()], vec![]).unwrap();
        access::approve(&mut data, "local/b", "a", vec![K.into()], vec![]).unwrap();
        data["roles"]["local/b"]["rater"] = json!({"profile":"p"});
        data["role_enabled"]["local/b"]["a"]["rater"] = json!(true);
        let store = RefCell::new(BTreeMap::<String, Vec<u8>>::new());
        let put = |k: &str, b: &[u8]| {
            store.borrow_mut().insert(k.into(), b.to_vec());
            Ok(())
        };
        let get = |k: &str| Ok(store.borrow().get(k).cloned());
        save_with(&data, &put).unwrap();
        let mut withdrawn = load_with(&get).unwrap();
        withdrawn["approvals"]["local/b"]
            .as_object_mut()
            .unwrap()
            .remove("a");
        roles::withdraw(&mut withdrawn, "local/b", "a");
        let lost_meta = keyed("attitudes-v2-meta:", "a");
        save_with(&withdrawn, &|k, b| {
            if k == lost_meta { Ok(()) } else { put(k, b) }
        })
        .unwrap();
        let mut approved = load_with(&get).unwrap();
        access::approve(&mut approved, "local/b", "a", vec![K.into()], vec![]).unwrap();
        save_with(&approved, &put).unwrap();
        assert_ne!(
            load_with(&get).unwrap()["role_enabled"]["local/b"]["a"]["rater"],
            json!(true)
        );
        assert_ne!(
            read_space_with(&get, "a", "local/b").unwrap()["role_enabled"]["local/b"]["a"]["rater"],
            json!(true)
        );
    }

    #[test]
    fn s622_r2_changed_declare_stages_grant_before_access() {
        const K: &str = "local/b#item.x";
        let mut data = json!({"next":4,"subjects":[],"logs":[],"claims":[],
            "declarations":{},"approvals":{}});
        access::declare(&mut data, "local/b", vec![K.into()], vec![]).unwrap();
        access::approve(&mut data, "local/b", "a", vec![K.into()], vec![]).unwrap();
        let store: BTreeMap<_, _> = shards(&data).unwrap().into_iter().collect();
        let staged = RefCell::new(Vec::<(String, Vec<u8>)>::new());
        declare_with(
            &|key| Ok(store.get(key).cloned()),
            &|key, bytes| {
                staged.borrow_mut().push((key.into(), bytes.to_vec()));
                Ok(())
            },
            "local/b",
            vec![],
            vec![],
        )
        .unwrap();
        let staged = staged.into_inner();
        assert_eq!(
            staged
                .iter()
                .map(|(key, _)| key.as_str())
                .collect::<Vec<_>>(),
            [
                keyed("attitudes-v2-grants:", "local/b").as_str(),
                "attitudes-v2-access"
            ]
        );
        let mut prefix = store.clone();
        prefix.insert(staged[0].0.clone(), staged[0].1.clone());
        assert!(!access::can_read(
            &read_access_with_identity(&|key| Ok(prefix.get(key).cloned()), "local/b").unwrap(),
            "local/b",
            "a",
            K
        ));
    }

    #[test]
    fn s622_r2_refused_local_write_checks_access_before_shard_and_arguments() {
        const K: &str = "local/b#score.v";
        let mut data = json!({"next":4,"subjects":[],"logs":[],"claims":[],
            "declarations":{},"approvals":{}});
        access::declare(&mut data, "local/b", vec![K.into()], vec![K.into()]).unwrap();
        let store: BTreeMap<_, _> = shards(&data).unwrap().into_iter().collect();
        let asked = RefCell::new(Vec::new());
        let result = append_write_with(
            &recording(&store, &asked),
            &|_, _| Ok(()),
            "local/b",
            "a",
            "x:1",
            K,
            &[0; 4097],
            "invalid",
            "probe",
            "agent:local/b",
            "stated",
        );
        assert_eq!(result, Err("not_granted".into()));
        assert_eq!(
            asked.into_inner(),
            [
                "attitudes-v2-access".to_string(),
                "attitudes-v2-index".to_string(),
                keyed("attitudes-v2-grants:", "local/b")
            ]
        );
    }

    #[test]
    fn s622_r3_partly_granted_writes_refuse_before_space_shard() {
        const ITEM: &str = "local/b#item.x";
        const SCORE: &str = "local/b#score.v";
        const WORK: &str = "local/b#work.x";
        let mut data = json!({"next":4,"subjects":[{"id":"x:1","space":"a","kind":ITEM}],
            "logs":[],"claims":[],"declarations":{},"approvals":{}});
        access::declare(
            &mut data,
            "local/b",
            vec![ITEM.into(), SCORE.into(), WORK.into()],
            vec![ITEM.into(), SCORE.into(), WORK.into()],
        )
        .unwrap();
        access::approve(
            &mut data,
            "local/b",
            "a",
            vec![ITEM.into(), SCORE.into(), WORK.into()],
            vec![ITEM.into()],
        )
        .unwrap();
        let store: BTreeMap<_, _> = shards(&data).unwrap().into_iter().collect();
        for call in ["append", "retract", "claim"] {
            let asked = RefCell::new(Vec::new());
            let get = recording(&store, &asked);
            let put = |_: &str, _: &[u8]| panic!("refused write staged a key");
            let result = match call {
                "append" => append_write_with(
                    &get,
                    &put,
                    "local/b",
                    "a",
                    "x:1",
                    SCORE,
                    &[1],
                    "opinion",
                    "probe",
                    "agent:local/b",
                    "stated",
                )
                .map(|_| ()),
                "retract" => {
                    retract_write_with(&get, &put, "local/b", "a", "x:1", SCORE, "agent:local/b")
                }
                _ => claim_write_with(&get, &put, "local/b", "a", WORK, "x:1", 10, 1),
            };
            assert_eq!(result, Err("not_granted".into()), "{call}");
            drop(get);
            assert_eq!(
                asked.into_inner(),
                [
                    "attitudes-v2-access".to_string(),
                    "attitudes-v2-index".to_string(),
                    keyed("attitudes-v2-grants:", "local/b")
                ],
                "{call}"
            );
        }
        data["declarations"]["local/b"]["writes"] = json!([ITEM, SCORE]);
        let store: BTreeMap<_, _> = shards(&data).unwrap().into_iter().collect();
        let asked = RefCell::new(Vec::new());
        assert_eq!(
            claim_write_with(
                &recording(&store, &asked),
                &|_, _| panic!("undeclared claim staged a key"),
                "local/b",
                "a",
                WORK,
                "x:1",
                10,
                1,
            ),
            Err("not_declared".into())
        );
        assert!(!asked.borrow().contains(&keyed("attitudes-v2-space:", "a")));
    }

    #[test]
    fn s622_r3_granted_claim_refuses_invalid_ttl() {
        const ITEM: &str = "local/b#item.x";
        const WORK: &str = "local/b#work.x";
        let mut data = json!({"next":4,"subjects":[{"id":"x:1","space":"a","kind":ITEM}],
            "logs":[],"claims":[],"declarations":{},"approvals":{}});
        access::declare(
            &mut data,
            "local/b",
            vec![ITEM.into(), WORK.into()],
            vec![WORK.into()],
        )
        .unwrap();
        access::approve(
            &mut data,
            "local/b",
            "a",
            vec![ITEM.into(), WORK.into()],
            vec![WORK.into()],
        )
        .unwrap();
        let store: BTreeMap<_, _> = shards(&data).unwrap().into_iter().collect();
        for ttl in [0, MAX_CLAIM_TTL_MS + 1] {
            let staged = RefCell::new(Vec::new());
            let result = claim_write_with(
                &|key| Ok(store.get(key).cloned()),
                &|key, _| {
                    staged.borrow_mut().push(key.to_string());
                    Ok(())
                },
                "local/b",
                "a",
                WORK,
                "x:1",
                ttl,
                1,
            );
            assert_eq!(result, Err("invalid_ttl".into()), "{ttl}");
            assert!(staged.borrow().is_empty());
        }
    }

    #[test]
    fn adv_s622_failed_migration_meta_revives_role() {
        const K: &str = "local/b#item.x";
        let mut data = json!({"next":4,"subjects":[{"id":"x:1","space":"a","kind":K}],
            "logs":[],"claims":[],"declarations":{},"approvals":{}});
        access::declare(&mut data, "local/b", vec![K.into()], vec![]).unwrap();
        access::approve(&mut data, "local/b", "a", vec![K.into()], vec![]).unwrap();
        data["roles"]["local/b"]["rater"] = json!({"profile":"p"});
        data["role_enabled"]["local/b"]["a"]["rater"] = json!(true);
        let store = RefCell::new(BTreeMap::<String, Vec<u8>>::new());
        let put = |k: &str, b: &[u8]| {
            store.borrow_mut().insert(k.into(), b.to_vec());
            Ok(())
        };
        let get = |k: &str| Ok(store.borrow().get(k).cloned());
        store
            .borrow_mut()
            .insert("attitudes-v1".into(), serde_json::to_vec(&data).unwrap());
        let meta = keyed("attitudes-v2-meta:", "a");
        let only_meta = |k: &str, b: &[u8]| if k == meta { put(k, b) } else { Ok(()) };
        save_with(&load_with(&get).unwrap(), &only_meta).unwrap();
        let mut d = load_with(&get).unwrap();
        d["approvals"]["local/b"]
            .as_object_mut()
            .unwrap()
            .remove("a");
        roles::withdraw(&mut d, "local/b", "a");
        save_with(&d, &put).unwrap();
        let mut d = load_with(&get).unwrap();
        access::approve(&mut d, "local/b", "a", vec![K.into()], vec![]).unwrap();
        save_with(&d, &put).unwrap();
        assert_ne!(
            load_with(&get).unwrap()["role_enabled"]["local/b"]["a"]["rater"],
            json!(true)
        );
        assert_ne!(
            read_space_with(&get, "a", "local/b").unwrap()["role_enabled"]["local/b"]["a"]["rater"],
            json!(true)
        );
    }

    #[test]
    fn s622_ac2_unchanged_declare_never_reads_or_writes_space_shards() {
        // F-SAF-1: an unchanged declaration reads the shared record only.
        let mut data = two_spaces();
        let kind = "local/reader#item.x";
        data["declarations"]["local/reader"] = json!({"reads":[kind],"writes":[]});
        data["approvals"]["local/reader"]["a"] = json!({"reads":[kind],"writes":[]});
        let one: BTreeMap<_, _> = shards(&data).unwrap().into_iter().collect();
        for n in 0..16 {
            data["subjects"]
                .as_array_mut()
                .unwrap()
                .push(json!({"id":format!("extra:{n}"),
                "space":format!("extra-{n}"),"kind":kind}));
        }
        let many: BTreeMap<_, _> = shards(&data).unwrap().into_iter().collect();
        let exercise = |store: &BTreeMap<String, Vec<u8>>| {
            let asked = RefCell::new(Vec::new());
            let written = RefCell::new(BTreeMap::new());
            declare_with(
                &recording(store, &asked),
                &|key, bytes| {
                    written.borrow_mut().insert(key.to_string(), bytes.to_vec());
                    Ok(())
                },
                "local/reader",
                vec![kind.into()],
                vec![],
            )
            .unwrap();
            (asked.into_inner(), written.into_inner())
        };
        let (one_reads, one_writes) = exercise(&one);
        let (many_reads, many_writes) = exercise(&many);
        assert_eq!(one_reads, many_reads);
        assert_eq!(one_writes, many_writes);
        assert_eq!(one_reads, ["attitudes-v2-access".to_string()]);
        assert!(one_writes.is_empty());
    }

    #[test]
    fn s622_ac3_page_role_replay_loads_selected_identity_grant() {
        // F-SAF-1: the page acts for the selected role identity; its own
        // caller grant shard must not substitute for that identity's grant.
        let mut data = two_spaces();
        let kind = "local/reader#item.x";
        data["declarations"]["local/reader"] = json!({"reads":[kind],"writes":[]});
        data["approvals"]["local/reader"]["a"] = json!({"reads":[kind],"writes":[]});
        let store: BTreeMap<_, _> = shards(&data).unwrap().into_iter().collect();
        let get = |key: &str| Ok(store.get(key).cloned());
        let mut page_data = read_write_space_with(&get, "a", "page").unwrap();
        assert!(!access::can_read(&page_data, "local/reader", "a", kind));
        include_identity_grants(&mut page_data, &get, "local/reader").unwrap();
        assert!(access::can_read(&page_data, "local/reader", "a", kind));
        assert!(!access::can_read(&page_data, "local/reader", "b", kind));
    }

    #[test]
    fn s622_removed_identity_redeclare_has_no_grant() {
        const K: &str = "local/b#item.x";
        let mut data = json!({"next":4,"subjects":[{"id":"x:1","space":"a","kind":K}],
            "logs":[],"claims":[],"declarations":{},"approvals":{},
            "space_keys":[],"space_revisions":{},"marker_epoch":"e"});
        access::declare(&mut data, "local/b", vec![K.into()], vec![]).unwrap();
        access::approve(&mut data, "local/b", "a", vec![K.into()], vec![]).unwrap();
        let store = RefCell::new(BTreeMap::<String, Vec<u8>>::new());
        let put = |k: &str, b: &[u8]| {
            store.borrow_mut().insert(k.into(), b.to_vec());
            Ok(())
        };
        save_with(&data, &put).unwrap();
        let get = |k: &str| Ok(store.borrow().get(k).cloned());
        let mut d = load_with(&get).unwrap();
        access::remove(&mut d, "local/b").unwrap();
        roles::remove(&mut d, "local/b");
        save_with(&d, &put).unwrap();
        assert_eq!(
            store.borrow()[&keyed("attitudes-v2-grants:", "local/b")],
            b"{}".to_vec()
        );
        declare_with(&get, &put, "local/b", vec![K.into()], vec![]).unwrap();
        assert_eq!(
            access::require(
                &read_access_with_identity(&get, "local/b").unwrap(),
                "local/b",
                "a",
                &[K.into()],
                false
            ),
            Err("not_granted".into())
        );
    }

    #[test]
    fn s622_withdrawn_role_setting_does_not_survive() {
        const K: &str = "local/b#item.x";
        let mut data = json!({"next":4,"subjects":[{"id":"x:1","space":"a","kind":K}],
            "logs":[],"claims":[],"declarations":{},"approvals":{},
            "space_keys":[],"space_revisions":{},"marker_epoch":"e"});
        access::declare(&mut data, "local/b", vec![K.into()], vec![]).unwrap();
        access::approve(&mut data, "local/b", "a", vec![K.into()], vec![]).unwrap();
        data["roles"]["local/b"]["rater"] = json!({"profile":"p"});
        data["role_enabled"]["local/b"]["a"]["rater"] = json!(true);
        let store = RefCell::new(BTreeMap::<String, Vec<u8>>::new());
        let put = |k: &str, b: &[u8]| {
            store.borrow_mut().insert(k.into(), b.to_vec());
            Ok(())
        };
        save_with(&data, &put).unwrap();
        let get = |k: &str| Ok(store.borrow().get(k).cloned());
        let mut d = load_with(&get).unwrap();
        d["approvals"]["local/b"]
            .as_object_mut()
            .unwrap()
            .remove("a");
        roles::withdraw(&mut d, "local/b", "a");
        save_with(&d, &put).unwrap();
        let mut d = load_with(&get).unwrap();
        access::approve(&mut d, "local/b", "a", vec![K.into()], vec![]).unwrap();
        save_with(&d, &put).unwrap();
        assert_ne!(
            read_space_with(&get, "a", "page").unwrap()["role_enabled"]["local/b"]["a"]["rater"],
            json!(true)
        );
    }

    #[test]
    fn s622_r1_removed_then_approved_only_in_new_space() {
        // F-SAF-1: the page and the caller agree after removal, redeclare,
        // and a fresh approval for one of two formerly approved spaces.
        const K: &str = "local/b#item.x";
        let mut data = json!({"next":1,"subjects":[],"logs":[],"claims":[],
            "declarations":{},"approvals":{}});
        access::declare(&mut data, "local/b", vec![K.into()], vec![]).unwrap();
        for space in ["a", "b"] {
            access::approve(&mut data, "local/b", space, vec![K.into()], vec![]).unwrap();
        }
        let store = RefCell::new(BTreeMap::<String, Vec<u8>>::new());
        let put = |key: &str, bytes: &[u8]| {
            store.borrow_mut().insert(key.into(), bytes.to_vec());
            Ok(())
        };
        save_with(&data, &put).unwrap();
        let get = |key: &str| Ok(store.borrow().get(key).cloned());
        let mut removed = load_with(&get).unwrap();
        access::remove(&mut removed, "local/b").unwrap();
        roles::remove(&mut removed, "local/b");
        save_with(&removed, &put).unwrap();
        declare_with(&get, &put, "local/b", vec![K.into()], vec![]).unwrap();
        let mut approved = load_with(&get).unwrap();
        access::approve(&mut approved, "local/b", "b", vec![K.into()], vec![]).unwrap();
        save_with(&approved, &put).unwrap();
        let caller = read_access_with_identity(&get, "local/b").unwrap();
        let page = load_with(&get).unwrap();
        assert_eq!(caller["approvals"], page["approvals"]);
        assert_eq!(
            access::require(&caller, "local/b", "a", &[K.into()], false),
            Err("not_granted".into())
        );
        assert_eq!(
            access::require(&caller, "local/b", "b", &[K.into()], false),
            Ok(())
        );
    }

    #[test]
    fn s622_r1_withdraw_then_approve_keeps_role_disabled() {
        const K: &str = "local/b#item.x";
        let mut data = json!({"next":1,"subjects":[],"logs":[],"claims":[],
            "declarations":{},"approvals":{}});
        access::declare(&mut data, "local/b", vec![K.into()], vec![]).unwrap();
        access::approve(&mut data, "local/b", "a", vec![K.into()], vec![]).unwrap();
        data["roles"]["local/b"]["rater"] = json!({"profile":"p"});
        data["role_enabled"]["local/b"]["a"]["rater"] = json!(true);
        let store = RefCell::new(BTreeMap::<String, Vec<u8>>::new());
        let put = |key: &str, bytes: &[u8]| {
            store.borrow_mut().insert(key.into(), bytes.to_vec());
            Ok(())
        };
        save_with(&data, &put).unwrap();
        let get = |key: &str| Ok(store.borrow().get(key).cloned());
        let mut withdrawn = load_with(&get).unwrap();
        withdrawn["approvals"]["local/b"]
            .as_object_mut()
            .unwrap()
            .remove("a");
        roles::withdraw(&mut withdrawn, "local/b", "a");
        save_with(&withdrawn, &put).unwrap();
        let mut approved = load_with(&get).unwrap();
        access::approve(&mut approved, "local/b", "a", vec![K.into()], vec![]).unwrap();
        save_with(&approved, &put).unwrap();
        let caller = read_space_with(&get, "a", "local/b").unwrap();
        assert!(matches!(roles::enabled(&caller, "local/b", "a", "rater"),
            Err(ref error) if error == "role_disabled"));
        let mut enabled = load_with(&get).unwrap();
        enabled["role_enabled"]["local/b"]["a"]["rater"] = json!(true);
        save_with(&enabled, &put).unwrap();
        roles::enabled(
            &read_space_with(&get, "a", "local/b").unwrap(),
            "local/b",
            "a",
            "rater",
        )
        .unwrap();
    }

    #[test]
    fn regress_s622_unchanged_declare_cost_independent_of_approved_spaces() {
        // F-SAF-1: an unchanged proposal is free of per-space grant I/O.
        let kind = "local/reader#item.x";
        let home = |spaces: usize| {
            let mut data = json!({"next":1,"subjects":[],"logs":[],"claims":[],
                "declarations":{"local/reader":{"reads":[kind],"writes":[]}},"approvals":{}});
            for n in 0..spaces {
                data["subjects"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!({"id":format!("{kind}:{n}"),"space":format!("s{n}"),"kind":kind}));
                data["approvals"]["local/reader"][format!("s{n}")] =
                    json!({"reads":[kind],"writes":[]});
            }
            shards(&data)
                .unwrap()
                .into_iter()
                .collect::<BTreeMap<_, _>>()
        };
        let cost = |store: &BTreeMap<String, Vec<u8>>| {
            let (read, written) = (RefCell::new(0usize), RefCell::new(0usize));
            declare_with(
                &|key| {
                    let v = store.get(key).cloned();
                    *read.borrow_mut() += v.as_ref().map_or(0, Vec::len);
                    Ok(v)
                },
                &|_, bytes| {
                    *written.borrow_mut() += bytes.len();
                    Ok(())
                },
                "local/reader",
                vec![kind.into()],
                vec![],
            )
            .unwrap();
            (read.into_inner(), written.into_inner())
        };
        assert_eq!(cost(&home(1)), cost(&home(16)));
        assert_eq!(cost(&home(16)).1, 0);
    }

    #[test]
    fn s622_r1_named_calls_count_one_and_sixteen_spaces() {
        // V6 / F-SAF-1: get, current, subject, state and draft use identical
        // key sets. Only the revision index grows with the home on writes.
        const ITEM: &str = "local/a#item.x";
        const SCORE: &str = "local/a#score.v";
        let home = |spaces: usize| {
            let mut data = json!({"next":500,"subjects":[],"logs":[],"claims":[],
                "declarations":{},"approvals":{}});
            for identity in ["local/a", "local/b", "local/c"] {
                data["declarations"][identity] = json!({"reads":[ITEM, SCORE],
                    "writes":if identity == "local/a" {vec![ITEM, SCORE]} else {vec![]}});
            }
            for n in 0..spaces {
                let space = format!("s{n}");
                for id in 0..2 {
                    let subject = format!("{ITEM}:{n}:{id}");
                    data["subjects"]
                        .as_array_mut()
                        .unwrap()
                        .push(json!({"id":subject,
                        "space":space,"kind":ITEM,"title":"Item","body":"", "refs":[],
                        "origin":{"capability":"local/a","space":space}}));
                    data["logs"]
                        .as_array_mut()
                        .unwrap()
                        .push(json!({"id":format!("a:{n}:{id}"),
                        "space":space,"subject":subject,"kind":SCORE,"state":"stated",
                        "author":"self","voice":"agent:local/a","seq":id,
                        "value":[1],"basis":"opinion","prov":{"capability":"local/a",
                        "space":space,"source":"fixture"}}));
                }
                for identity in ["local/b", "local/c"] {
                    data["approvals"][identity][&space] =
                        json!({"reads":[ITEM, SCORE],"writes":[]});
                }
            }
            data["approvals"]["local/a"]["s0"] =
                json!({"reads":[ITEM, SCORE],"writes":[ITEM, SCORE]});
            shards(&data)
                .unwrap()
                .into_iter()
                .collect::<BTreeMap<_, _>>()
        };
        let measure = |store: &BTreeMap<String, Vec<u8>>, call: &str| {
            let reads = RefCell::new(Vec::<(String, usize)>::new());
            let writes = RefCell::new(Vec::<(String, usize)>::new());
            let get = |key: &str| {
                let value = store.get(key).cloned();
                reads
                    .borrow_mut()
                    .push((key.into(), value.as_ref().map_or(0, Vec::len)));
                Ok(value)
            };
            let put = |key: &str, bytes: &[u8]| {
                writes.borrow_mut().push((key.into(), bytes.len()));
                Ok(())
            };
            let subject = format!("{ITEM}:0:0");
            match call {
                "get" => {
                    assert!(read_subject_with(&get, &subject).unwrap().is_some());
                    access::require(
                        &read_access_with_identity(&get, "local/a").unwrap(),
                        "local/a",
                        "s0",
                        &[ITEM.into()],
                        false,
                    )
                    .unwrap();
                }
                "current" => {
                    let data = read_space_with(&get, "s0", "local/a").unwrap();
                    access::require(&data, "local/a", "s0", &[SCORE.into()], false).unwrap();
                    assert_eq!(
                        array(&data, "logs")
                            .unwrap()
                            .iter()
                            .filter(|row| visible(&data, "local/a", "s0", row))
                            .count(),
                        2
                    );
                }
                "subject" => {
                    let mut data = read_write_space_with(&get, "s0", "local/a").unwrap();
                    access::require(&data, "local/a", "s0", &[ITEM.into()], true).unwrap();
                    let id = format!("{ITEM}:{}", next(&mut data).unwrap());
                    array_mut(&mut data, "subjects")
                        .unwrap()
                        .push(json!({"id":id,"space":"s0",
                        "kind":ITEM,"title":"New","body":"", "refs":[],
                        "origin":{"capability":"local/a","space":"s0"}}));
                    save_write_space_with(&data, "s0", &put).unwrap();
                }
                "state" | "draft" => {
                    let state = if call == "state" { "stated" } else { "draft" };
                    append_write_with(
                        &get,
                        &put,
                        "local/a",
                        "s0",
                        &subject,
                        SCORE,
                        &[2],
                        "opinion",
                        "test",
                        "agent:local/a",
                        state,
                    )
                    .unwrap();
                }
                _ => panic!("unknown case"),
            }
            (reads.into_inner(), writes.into_inner())
        };
        let small = home(1);
        let large = home(16);
        for call in ["get", "current", "subject", "state", "draft"] {
            let (small_reads, small_writes) = measure(&small, call);
            let (large_reads, large_writes) = measure(&large, call);
            assert_eq!(
                small_reads.iter().map(|(key, _)| key).collect::<Vec<_>>(),
                large_reads.iter().map(|(key, _)| key).collect::<Vec<_>>(),
                "{call} reads"
            );
            assert_eq!(
                small_writes.iter().map(|(key, _)| key).collect::<Vec<_>>(),
                large_writes.iter().map(|(key, _)| key).collect::<Vec<_>>(),
                "{call} writes"
            );
            for key in [
                "attitudes-v2-access",
                &keyed("attitudes-v2-grants:", "local/a"),
            ] {
                assert_eq!(
                    small_reads.iter().filter(|(name, _)| name == key).count(),
                    1
                );
            }
            for (small, large) in [(small_reads, large_reads), (small_writes, large_writes)] {
                for ((key, bytes), (other, other_bytes)) in small.iter().zip(&large) {
                    assert_eq!(key, other);
                    if key != "attitudes-v2-index" {
                        assert_eq!(bytes, other_bytes, "{call} {key}");
                    }
                }
            }
        }
    }

    #[test]
    fn s282_ac2_space_fetches_only_its_shard_and_access() {
        let data = two_spaces();
        let store: BTreeMap<_, _> = shards(&data).unwrap().into_iter().collect();
        let asked = RefCell::new(Vec::new());
        let read = read_space_with(&recording(&store, &asked), "a", "page").unwrap();
        assert_eq!(read["subjects"], json!([data["subjects"][0]]));
        assert_eq!(read["logs"], json!([]));
        assert_eq!(
            asked.into_inner(),
            [
                "attitudes-v2-access".to_string(),
                "attitudes-v2-index".to_string(),
                keyed("attitudes-v2-space:", "a")
            ]
        );
    }

    #[test]
    fn s282_ac3_v1_fallback_and_migration() {
        let mut data = two_spaces();
        data["logs"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":"a:4","space":"a"}));
        data["claims"] = json!([{"space":"b","item":"x:2"},{"space":"a","item":"x:1"}]);
        let mut store = BTreeMap::from([(
            "attitudes-v1".to_string(),
            serde_json::to_vec(&data).unwrap(),
        )]);
        let asked = RefCell::new(Vec::new());
        let get = recording(&store, &asked);
        assert_eq!(
            read_subject_with(&get, "x:2").unwrap().unwrap()["space"],
            "b"
        );
        assert_eq!(
            read_space_with(&get, "b", "page").unwrap()["logs"],
            json!([data["logs"][0]])
        );
        assert_eq!(
            read_space_with(&get, "b", "page").unwrap()["subjects"],
            json!([data["subjects"][1]])
        );
        assert_eq!(
            read_space_with(&get, "b", "page").unwrap()["claims"],
            json!([data["claims"][0]])
        );
        assert!(asked.borrow().contains(&"attitudes-v1".to_string()));
        drop(get);
        store.extend(shards(&data).unwrap()); // first write migrates the read keys
        let asked = RefCell::new(Vec::new());
        let get = recording(&store, &asked);
        assert_eq!(
            read_subject_with(&get, "x:2").unwrap().unwrap()["space"],
            "b"
        );
        assert_eq!(
            read_space_with(&get, "b", "page").unwrap()["logs"],
            json!([data["logs"][0]])
        );
        assert_eq!(
            read_space_with(&get, "b", "page").unwrap()["claims"],
            json!([data["claims"][0]])
        );
        assert!(!asked.borrow().contains(&"attitudes-v1".to_string()));
    }

    #[test]
    fn s282_ac1_unrelated_thousands_do_not_grow_read_bytes() {
        let mut data = two_spaces();
        let base: BTreeMap<_, _> = shards(&data).unwrap().into_iter().collect();
        for space_number in 0..20 {
            for item_number in 0..50 {
                let space = format!("space-{space_number}");
                let id = format!("item-{space_number}-{item_number}");
                data["subjects"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!({"id":id,"space":space,"kind":"k"}));
                for attitude in 0..3 {
                    data["logs"].as_array_mut().unwrap().push(json!({"id":format!("a:{space_number}:{item_number}:{attitude}"),"space":space,"subject":id,"kind":"k","state":"stated"}));
                }
            }
        }
        let full: BTreeMap<_, _> = shards(&data).unwrap().into_iter().collect();
        let measure = |store: &BTreeMap<String, Vec<u8>>| {
            let asked = RefCell::new(Vec::new());
            let get = recording(store, &asked);
            assert_eq!(
                read_subject_with(&get, "x:1").unwrap().unwrap()["space"],
                "a"
            );
            assert_eq!(
                read_space_with(&get, "a", "page").unwrap()["subjects"]
                    .as_array()
                    .unwrap()
                    .len(),
                1
            );
            drop(get);
            let keys = asked.into_inner();
            assert_eq!(keys.len(), 4);
            keys.iter()
                .map(|key| store.get(key).map_or(0, Vec::len))
                .sum::<usize>()
        };
        let before = measure(&base);
        let after = measure(&full);
        assert_eq!(
            after - before,
            full["attitudes-v2-index"].len() - base["attitudes-v2-index"].len()
        );
        assert!(full["attitudes-v1"].len() > base["attitudes-v1"].len() * 100);
    }

    #[test]
    fn s282_ac3_pre_slice_long_space_can_save() {
        let space = "s".repeat(510);
        let data = json!({"next":2,"subjects":[{"id":"x:1","space":space,"kind":"k"}],"logs":[],"claims":[],"declarations":{},"approvals":{}});
        let old = BTreeMap::from([(
            "attitudes-v1".to_string(),
            serde_json::to_vec(&data).unwrap(),
        )]);
        assert_eq!(
            read_space_with(&|key| Ok(old.get(key).cloned()), &space, "page").unwrap()["subjects"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        let new: BTreeMap<_, _> = shards(&data).unwrap().into_iter().collect();
        assert!(new.keys().all(|key| key.len() <= 1024));
        assert_eq!(
            read_space_with(&|key| Ok(new.get(key).cloned()), &space, "page").unwrap()["subjects"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
    }

    fn colliding_names() -> (String, String) {
        let long = format!("{}1482", "s".repeat(510));
        let mut short = "s".repeat(240).into_bytes();
        short.extend([
            0x3d, 0x04, 0x30, 0x69, 0x02, 0x27, 0x79, 0x6c, 0x6b, 0x04, 0x64, 0x6b, 0x75, 0x30,
            0x28, 0x49,
        ]);
        (long, String::from_utf8(short).unwrap())
    }

    #[test]
    fn adv_s282_short_space_aliases_long_space_key() {
        let (long, short) = colliding_names();
        let data = json!({"next":3,
            "subjects":[{"id":"x:1","space":long,"kind":"k"},{"id":"x:2","space":short,"kind":"k"}],
            "logs":[],"claims":[],"declarations":{},"approvals":{}});
        let store: BTreeMap<_, _> = shards(&data).unwrap().into_iter().collect();
        let in_long = read_space_with(&|key| Ok(store.get(key).cloned()), &long, "page").unwrap();
        let in_short = read_space_with(&|key| Ok(store.get(key).cloned()), &short, "page").unwrap();
        let mine = |read: &Data, space: &str| {
            read["subjects"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|s| s["space"] == space)
                .count()
        };
        assert_eq!((mine(&in_long, &long), mine(&in_short, &short)), (1, 1));
    }

    #[test]
    fn adv_s282_subject_read_returns_other_id() {
        let (long, short) = colliding_names();
        let data = json!({"next":3,
            "subjects":[{"id":long,"space":"a","kind":"k"},{"id":short,"space":"b","kind":"k"}],
            "logs":[],"claims":[],"declarations":{},"approvals":{}});
        let store: BTreeMap<_, _> = shards(&data).unwrap().into_iter().collect();
        let got = read_subject_with(&|key| Ok(store.get(key).cloned()), &long).unwrap();
        assert_eq!(got.map(|s| s["id"].clone()), Some(json!(long)));
    }

    #[test]
    fn s282_space_read_omits_subjects_from_another_space() {
        let mut store: BTreeMap<_, _> = shards(&two_spaces()).unwrap().into_iter().collect();
        let wrong = json!({"subjects":[{"id":"x:2","space":"b","kind":"k"}],"logs":[{"id":"a:3","space":"b"}],"claims":[{"space":"b","item":"x:2"}]});
        store.insert(
            keyed("attitudes-v2-space:", "a"),
            serde_json::to_vec(&wrong).unwrap(),
        );
        assert_eq!(
            read_space_with(&|key| Ok(store.get(key).cloned()), "a", "page").unwrap()["subjects"],
            json!([])
        );
        assert_eq!(
            read_space_with(&|key| Ok(store.get(key).cloned()), "a", "page").unwrap()["logs"],
            json!([])
        );
        assert_eq!(
            read_space_with(&|key| Ok(store.get(key).cloned()), "a", "page").unwrap()["claims"],
            json!([])
        );
    }

    #[test]
    fn s282_keys_never_exceed_host_limit() {
        for n in 490..=520 {
            for prefix in ["attitudes-v2-space:", "attitudes-v2-subject:"] {
                let key = keyed(prefix, &"s".repeat(n));
                assert!(key.len() <= 1024, "{prefix} n={n} len={}", key.len());
            }
        }
    }

    #[test]
    fn s282_duplicate_state_key_is_refused() {
        let mut data = two_spaces();
        let duplicate = data["subjects"][0].clone();
        data["subjects"].as_array_mut().unwrap().push(duplicate);
        assert_eq!(shards(&data).unwrap_err(), "state_key_collision");
    }

    #[test]
    fn s282_missing_subject_and_empty_space_skip_v1() {
        let store: BTreeMap<_, _> = shards(&two_spaces()).unwrap().into_iter().collect();
        let asked = RefCell::new(Vec::new());
        let get = recording(&store, &asked);
        assert_eq!(read_subject_with(&get, "x:9").unwrap(), None);
        assert_eq!(
            read_space_with(&get, "c", "page").unwrap()["subjects"],
            json!([])
        );
        drop(get);
        assert!(!asked.into_inner().contains(&"attitudes-v1".to_string()));
    }

    #[test]
    fn adv_s243_claim_survives_owner_remove() {
        let mut data = json!({"next":3,"subjects":[{"id":"local/a#subject.item:1","space":"demo","kind":"local/a#subject.item"}],"logs":[],
          "claims":[{"space":"demo","worklist":"local/b#rating.todo","item":"local/a#subject.item:1","holder":"local/b","expires":u64::MAX}],
          "declarations":{"local/b":{"reads":["local/a#subject.item"],"writes":["local/b#rating.todo"]}},
          "approvals":{"local/b":{"demo":{"reads":["local/a#subject.item"],"writes":["local/b#rating.todo"]}}}});
        access::remove(&mut data, "local/b").unwrap();
        roles::remove(&mut data, "local/b");
        assert!(
            !array(&data, "claims")
                .unwrap()
                .iter()
                .any(|c| c["item"] == "local/a#subject.item:1" && claim_active(c, 1_000))
        );
    }

    #[test]
    fn p1_2_claim_ttl_is_bounded() {
        assert!(valid_claim_ttl(1));
        assert!(valid_claim_ttl(MAX_CLAIM_TTL_MS));
        assert!(!valid_claim_ttl(0));
        assert!(!valid_claim_ttl(MAX_CLAIM_TTL_MS + 1));
        assert!(!claim_active(&json!({"expires": u64::MAX}), 1_000));
        assert!(claim_active(&json!({"expires": MAX_CLAIM_TTL_MS}), 0));
        assert!(!claim_active(&json!({"expires": MAX_CLAIM_TTL_MS + 1}), 0));
    }

    #[test]
    fn ac2_page_caller_needs_matching_who_and_identity() {
        // F-APP-5 (part: its exception only; nothing pins that every other page action has an interface
        // call): only a page caller with a matching identity passes this check, the one the owner calls
        // such as `owner.confirm` use.
        assert!(page_caller("page", "page"));
        assert!(!page_caller("mod:other", "page"));
        assert!(!page_caller("page", "local/other"));
    }

    #[test]
    fn f1_2_in_flight_answer_uses_saved_draft_declaration() {
        let old = json!({"profile":"careful","worklist":"local/rating#rating.todo","item_kind":"local/rating#rating.item","output_kind":"local/rating#rating.score","basis":"assessment","mode":"draft"});
        let mut data = json!({"next":1,"subjects":[{"id":"local/rating#rating.item:1","space":"demo","kind":"local/rating#rating.item"}],"logs":[],"declarations":{"local/rating":{"reads":["local/rating#rating.todo","local/rating#rating.item"],"writes":["local/rating#rating.todo","local/rating#rating.score"]}},"approvals":{"local/rating":{"demo":{"reads":["local/rating#rating.todo","local/rating#rating.item"],"writes":["local/rating#rating.todo","local/rating#rating.score"]}}},"roles":{"local/rating":{"rater":{"profile":"other","mode":"stated","basis":"opinion"}}}});
        let id = role_attitude(
            &mut data,
            "demo",
            "local/rating",
            "rater",
            "local/rating#rating.item:1",
            &old,
            vec![42],
            "session:mock-1",
        )
        .unwrap();
        assert_eq!(id, "a:1");
        assert_eq!(data["logs"][0]["voice"], "agent:local/rating/rater/careful");
        assert_eq!(data["logs"][0]["basis"], "assessment");
        assert_eq!(data["logs"][0]["state"], "draft");
        assert!(data["logs"][0]["drafted_at"].as_u64().is_some());
    }

    fn judge_store(mode: &str) -> Data {
        let reads = json!(["local/delib#delib.todo", "local/delib#delib.claim"]);
        let writes = json!(["local/delib#delib.todo", "local/delib#delib.impression"]);
        json!({"next": 5, "logs": [], "claims": [],
            "subjects": [
                {"id": "local/delib#delib.claim:1", "space": "demo", "kind": "local/delib#delib.claim"},
                {"id": "local/delib#delib.claim:2", "space": "elsewhere", "kind": "local/delib#delib.claim"},
                {"id": "local/delib#delib.edge:3", "space": "demo", "kind": "local/delib#delib.edge"}
            ],
            "declarations": {"local/delib": {"reads": reads, "writes": writes}},
            "approvals": {"local/delib": {"demo": {"reads": reads, "writes": writes}}},
            "roles": {"local/delib": {"judge": {"profile": "jev", "worklist": "local/delib#delib.todo",
                "item_kind": "local/delib#delib.claim", "output_kind": "local/delib#delib.impression",
                "basis": "assessment", "mode": mode}}},
            "role_enabled": {"local/delib": {"demo": {"judge": true}}}})
    }

    const CLAIM: &str = "local/delib#delib.claim:1";

    #[test]
    fn adv_s278_ungranted_replay_probes_live_attitudes() {
        // local/spy has no declaration, no grant and no role in "demo".
        let mut quiet = judge_store("stated");
        let mut busy = judge_store("stated");
        busy["logs"].as_array_mut().unwrap().push(json!({"id":"a:4","space":"demo",
            "subject":CLAIM,"kind":"local/delib#delib.impression","author":"self","voice":"self",
            "value":[1],"basis":"opinion","prov":{"capability":"page","space":"demo","source":"page"},
            "seq":4,"state":"stated"}));
        let probe = |data: &mut Data| {
            capability_replay(
                data,
                "local/spy",
                "demo",
                "x",
                "local/spy#spy.item:1",
                vec![],
            )
        };
        assert_eq!(probe(&mut quiet), probe(&mut busy));
        quiet["approvals"]["local/delib"]["demo"]["reads"] = json!([]);
        busy["approvals"]["local/delib"]["demo"]["reads"] = json!([]);
        let denied = |data: &mut Data| {
            capability_replay(data, "local/delib", "demo", "judge", CLAIM, vec![])
        };
        assert_eq!(denied(&mut quiet), Err("not_granted".into()));
        assert_eq!(denied(&mut busy), Err("not_granted".into()));
        quiet["approvals"]["local/delib"]["demo"]["reads"] =
            json!(["local/delib#delib.todo", "local/delib#delib.claim"]);
        busy["approvals"]["local/delib"]["demo"]["reads"] =
            json!(["local/delib#delib.todo", "local/delib#delib.claim"]);
        quiet["approvals"]["local/delib"]["demo"]["writes"] = json!([]);
        busy["approvals"]["local/delib"]["demo"]["writes"] = json!([]);
        assert_eq!(denied(&mut quiet), Err("not_granted".into()));
        assert_eq!(denied(&mut busy), Err("not_granted".into()));
    }

    #[test]
    fn f_shw_1_s278_ac1_ac2_capability_replay_gate() {
        // F-SHW-1: replay is allowed before live attitudes and refused afterward.
        let mut data = judge_store("stated");
        data["subjects"][0]["origin"] = json!({"capability":"local/delib","space":"demo"});
        assert_eq!(
            capability_replay(&mut data, "local/delib", "demo", "judge", CLAIM, vec![7]),
            Ok("a:5".into())
        );
        assert_eq!(data["logs"][0]["prov"]["source"], "recorded");
        assert_eq!(
            capability_replay(&mut data, "local/delib", "demo", "judge", CLAIM, vec![8]),
            Ok("a:6".into())
        );
        assert!(recorded_role_attitude(&data["logs"][0]));
        assert!(!recorded_role_attitude(
            &json!({"prov":{"capability":"local/delib","source":"recorded"},
            "voice":"agent:local/delib"})
        ));
        assert!(!recorded_role_attitude(
            &json!({"prov":{"capability":"local/delib","source":"relay:c8:1"},
            "voice":"agent:local/delib/judge/careful"})
        ));
        data["logs"]
            .as_array_mut()
            .unwrap()
            .push(json!({"space":"elsewhere","prov":{"source":"live"}}));
        assert_eq!(
            capability_replay(&mut data, "local/delib", "demo", "judge", CLAIM, vec![8]),
            Ok("a:7".into())
        );
        data["logs"]
            .as_array_mut()
            .unwrap()
            .push(json!({"space":"demo","prov":{"source":"live"}}));
        assert_eq!(
            capability_replay(&mut data, "local/delib", "demo", "judge", CLAIM, vec![9]),
            Err("live_attitudes_present".into())
        );
    }

    #[test]
    fn s278_ac2_replay_refusals() {
        let mut data = judge_store("stated");
        data["subjects"][0]["origin"] = json!({"capability":"local/other","space":"demo"});
        assert_eq!(
            capability_replay(&mut data, "local/delib", "demo", "judge", CLAIM, vec![7]),
            Err("item_not_owned".into())
        );
        data["subjects"][0]["origin"]["capability"] = json!("local/delib");
        assert_eq!(
            capability_replay(&mut data, "local/delib", "demo", "other", CLAIM, vec![7]),
            Err("role_missing".into())
        );
        data["role_enabled"]["local/delib"]["demo"]["judge"] = json!(false);
        assert_eq!(
            capability_replay(&mut data, "local/delib", "demo", "judge", CLAIM, vec![7]),
            Err("role_disabled".into())
        );
        data["role_enabled"]["local/delib"]["demo"]["judge"] = json!(true);
        data["approvals"]["local/delib"]["demo"]["writes"] = json!([]);
        assert_eq!(
            capability_replay(&mut data, "local/delib", "demo", "judge", CLAIM, vec![7]),
            Err("not_granted".into())
        );
    }

    #[test]
    fn s273_2_ac1_relay_states_in_judge_role_voice() {
        for mode in ["stated", "draft"] {
            let mut data = judge_store(mode);
            let id = relay(
                &mut data,
                "local/delib",
                "demo",
                "judge",
                CLAIM,
                vec![7],
                "c8:req-7",
            );
            assert_eq!(id, Ok("a:5".into()));
            let entry = &data["logs"][0];
            assert_eq!(entry["voice"], "agent:local/delib/judge/jev");
            assert_eq!(entry["kind"], "local/delib#delib.impression");
            assert_eq!(entry["basis"], "assessment");
            assert_eq!(entry["state"], mode);
            assert_eq!(entry["author"], "self");
            assert_eq!(entry["value"], json!([7]));
            assert_eq!(
                entry["prov"],
                json!({"capability": "local/delib", "space": "demo", "source": "relay:c8:req-7"})
            );
        }
    }

    #[test]
    fn s582_ac1_ac3_judges_stay_distinct_and_cannot_cross_identity() {
        // C1-JV, F-AGT-1, F-ATT-2: a second judge remains current beside the first.
        let mut data = judge_store("stated");
        assert_eq!(
            relay_labelled(
                &mut data,
                "local/delib",
                "demo",
                "judge",
                CLAIM,
                vec![7],
                "r1",
                "jev"
            ),
            Ok("a:5".into())
        );
        assert_eq!(
            relay_labelled(
                &mut data,
                "local/delib",
                "demo",
                "judge",
                CLAIM,
                vec![8],
                "r2",
                "outside"
            ),
            Ok("a:6".into())
        );
        assert_eq!(
            relay_labelled(
                &mut data,
                "local/delib",
                "demo",
                "judge",
                CLAIM,
                vec![9],
                "r3",
                "jev"
            ),
            Ok("a:7".into())
        );
        assert_eq!(
            data["logs"][0]["voice"],
            "agent:local/delib/judge/jev/judge/jev"
        );
        assert_eq!(
            data["logs"][1]["voice"],
            "agent:local/delib/judge/jev/judge/outside"
        );
        assert_eq!(data["logs"][2]["voice"], data["logs"][0]["voice"]);
        assert_eq!(
            relay_labelled(
                &mut data,
                "local/other",
                "demo",
                "judge",
                CLAIM,
                vec![1],
                "r4",
                "jev"
            ),
            Err("role_missing".into())
        );
    }

    #[test]
    fn s582_ac2_invalid_judge_labels_are_refused() {
        // C1-JV: reject a voice separator or invalid text before any write.
        let mut data = judge_store("stated");
        for label in [
            "",
            "-first",
            "other/mod",
            "agent:other",
            "a.b",
            "é",
            "x\n",
            &"x".repeat(65),
        ] {
            assert_eq!(
                relay_labelled(
                    &mut data,
                    "local/delib",
                    "demo",
                    "judge",
                    CLAIM,
                    vec![7],
                    "r",
                    label
                ),
                Err("invalid_judge_label".into())
            );
        }
        assert_eq!(data["logs"], json!([]));
    }

    #[test]
    fn s582_r1_label_edges_and_request_validation() {
        // C1-JV: the full allowed label range is accepted; both relay paths check request ids.
        for label in ["a", "J_2-b", &"x".repeat(64)] {
            let mut data = judge_store("stated");
            assert!(
                relay_labelled(
                    &mut data,
                    "local/delib",
                    "demo",
                    "judge",
                    CLAIM,
                    vec![7],
                    "r",
                    label
                )
                .is_ok(),
                "{label}"
            );
        }
        let mut data = judge_store("stated");
        assert_eq!(
            relay_labelled(
                &mut data,
                "local/delib",
                "demo",
                "judge",
                CLAIM,
                vec![7],
                "",
                "jev"
            ),
            Err("invalid_request".into())
        );
        assert_eq!(
            relay_labelled(
                &mut data,
                "local/delib",
                "demo",
                "judge",
                CLAIM,
                vec![7],
                "r\n",
                "jev"
            ),
            Err("invalid_request".into())
        );
        assert_eq!(data["logs"], json!([]));
    }

    #[test]
    fn adv_s582_mod_cannot_state_under_another_mods_judge_voice() {
        // C1-JV: the host caller, not any label, selects the namespace and role.
        let mut data = judge_store("stated");
        for label in ["local/delib/judge/jev", "agent:local/delib", "../judge/jev"] {
            assert_eq!(
                relay_labelled(
                    &mut data,
                    "local/other",
                    "demo",
                    "judge",
                    CLAIM,
                    vec![1],
                    "r",
                    label
                ),
                Err("invalid_judge_label".into())
            );
        }
        assert_eq!(
            relay_labelled(
                &mut data,
                "local/other",
                "demo",
                "judge",
                CLAIM,
                vec![1],
                "r",
                "jev"
            ),
            Err("role_missing".into())
        );
        assert_eq!(data["logs"], json!([]));
    }

    #[test]
    fn s273_2_ac2_role_must_be_declared_by_caller_and_enabled() {
        let mut data = judge_store("stated");
        for (identity, space, name, error) in [
            ("local/delib", "demo", "rater", "role_missing"),
            ("local/other", "demo", "judge", "role_missing"),
            ("page", "demo", "judge", "role_missing"),
            ("local/delib", "elsewhere", "judge", "role_disabled"),
        ] {
            assert_eq!(
                relay(&mut data, identity, space, name, CLAIM, vec![1], "r"),
                Err(error.into())
            );
        }
        roles::disable(&mut data, "local/delib", "demo", "judge");
        assert_eq!(
            relay(
                &mut data,
                "local/delib",
                "demo",
                "judge",
                CLAIM,
                vec![1],
                "r"
            ),
            Err("role_disabled".into())
        );
        assert_eq!(data["logs"], json!([]));
    }

    #[test]
    fn s273_2_ac3_item_grants_and_value_are_checked() {
        // F-WRK-4: a role takes an item only inside the participant's grants: revoked write,
        // worklist-read or item-read approvals each refuse it with `not_granted`.
        let mut data = judge_store("stated");
        for item in [
            "local/delib#delib.claim:2",
            "local/delib#delib.edge:3",
            "local/delib#delib.claim:404",
        ] {
            assert_eq!(
                relay(
                    &mut data,
                    "local/delib",
                    "demo",
                    "judge",
                    item,
                    vec![1],
                    "r"
                ),
                Err("subject_missing".into())
            );
        }
        assert_eq!(
            relay(
                &mut data,
                "local/delib",
                "demo",
                "judge",
                CLAIM,
                vec![1; 4097],
                "r"
            ),
            Err("value_too_large".into())
        );
        data["approvals"]["local/delib"]["demo"]["writes"] = json!(["local/delib#delib.todo"]);
        assert_eq!(
            relay(
                &mut data,
                "local/delib",
                "demo",
                "judge",
                CLAIM,
                vec![1],
                "r"
            ),
            Err("not_granted".into())
        );
        assert_eq!(data["logs"], json!([]));
        // P1.1: a revoked worklist or item read approval refuses the relay too.
        for kept in ["local/delib#delib.claim", "local/delib#delib.todo"] {
            let mut data = judge_store("stated");
            data["approvals"]["local/delib"]["demo"]["reads"] = json!([kept]);
            assert_eq!(
                relay(
                    &mut data,
                    "local/delib",
                    "demo",
                    "judge",
                    CLAIM,
                    vec![1],
                    "r"
                ),
                Err("not_granted".into())
            );
            assert_eq!(data["logs"], json!([]));
        }
    }

    #[test]
    fn s273_2_ac4_request_id_is_checked() {
        let mut data = judge_store("stated");
        let long = "r".repeat(257);
        for request in ["", long.as_str(), "req\n7", "req\u{202e}7"] {
            assert_eq!(
                relay(
                    &mut data,
                    "local/delib",
                    "demo",
                    "judge",
                    CLAIM,
                    vec![1],
                    request
                ),
                Err("invalid_request".into())
            );
        }
        assert_eq!(data["logs"], json!([]));
        relay(
            &mut data,
            "local/delib",
            "demo",
            "judge",
            CLAIM,
            vec![1],
            &"r".repeat(256),
        )
        .unwrap();
    }

    fn draft_data() -> Data {
        json!({"next": 2, "subjects": [], "claims": [], "logs": [{
            "id": "a:1", "space": "demo", "subject": "item:1", "kind": "rating.score",
            "author": "self", "voice": "agent:local/rating", "value": [2], "basis": "assessment",
            "prov": {"capability": "local/rating", "source": "note:4"},
            "seq": 1, "state": "draft"
        }]})
    }

    #[test]
    fn s661_ac1_f_agt_2_old_draft_date_is_optional() {
        let mut data = draft_data();
        assert_eq!(draft_dates(&data, "demo").unwrap()[0].drafted_at, None);
        data["logs"][0]["drafted_at"] = json!(1_798_500_000_000_u64);
        assert_eq!(
            draft_dates(&data, "demo").unwrap()[0].drafted_at,
            Some(1_798_500_000_000)
        );
        assert!(draft_dates(&data, "other").unwrap().is_empty());
        data["logs"][0]["prov"]["space"] = json!("demo");
        assert_eq!(api_attitude(&data["logs"][0]).unwrap().id, "a:1");
    }

    #[test]
    fn s661_r2_p2_1_draft_replaces_self_tracks_statement_and_retraction() {
        let mut data = draft_data();
        assert!(!draft_dates(&data, "demo").unwrap()[0].replaces_self);
        data["logs"].as_array_mut().unwrap().push(json!({
            "id":"a:2", "space":"demo", "subject":"item:1", "kind":"rating.score",
            "author":"self", "voice":"self", "state":"stated"
        }));
        assert!(draft_dates(&data, "demo").unwrap()[0].replaces_self);
        data["logs"].as_array_mut().unwrap().push(json!({
            "id":"a:3", "space":"demo", "subject":"item:1", "kind":"rating.score",
            "author":"self", "voice":"self", "state":"retracted"
        }));
        assert!(!draft_dates(&data, "demo").unwrap()[0].replaces_self);
    }

    #[test]
    fn s661_r1_f1_4_confirm_refuses_current_self_statement_and_replace_is_explicit() {
        // F-AGT-2: a plain confirm never silently replaces the person's current statement.
        let mut data = draft_data();
        data["next"] = json!(3);
        data["logs"].as_array_mut().unwrap().push(json!({
            "id":"a:2", "space":"demo", "subject":"item:1", "kind":"rating.score",
            "author":"self", "voice":"self", "value":[7], "basis":"opinion",
            "prov":{"capability":"page","source":"page"}, "seq":2, "state":"stated"
        }));
        let before = data.clone();
        let decision = owner::DraftDecision {
            id: "a:1".into(),
            action: "confirm".into(),
            value: None,
        };
        assert_eq!(
            resolve_drafts(&mut data, "demo", vec![decision]),
            Err("self_statement_exists".into())
        );
        assert_eq!(data, before);
        let decision = owner::DraftDecision {
            id: "a:1".into(),
            action: "replace".into(),
            value: None,
        };
        assert_eq!(resolve_drafts(&mut data, "demo", vec![decision]), Ok(()));
        assert_eq!(data["logs"][2]["voice"], "self");
    }

    #[test]
    fn s661_r1_f1_4_rejected_batch_keeps_every_draft_pending() {
        let mut data = draft_data();
        data["next"] = json!(4);
        data["logs"].as_array_mut().unwrap().extend([
            json!({"id":"a:2", "space":"demo", "subject":"item:2", "kind":"rating.score", "author":"self", "voice":"agent:local/rating", "value":[2], "basis":"opinion", "prov":{"capability":"local/rating","source":"test"}, "seq":2, "state":"draft"}),
            json!({"id":"a:3", "space":"demo", "subject":"item:2", "kind":"rating.score", "author":"self", "voice":"self", "value":[3], "basis":"opinion", "prov":{"capability":"page","source":"page"}, "seq":3, "state":"stated"}),
        ]);
        let before = data.clone();
        let decisions = vec![
            owner::DraftDecision {
                id: "a:1".into(),
                action: "drop".into(),
                value: None,
            },
            owner::DraftDecision {
                id: "a:2".into(),
                action: "confirm".into(),
                value: None,
            },
        ];
        assert_eq!(
            resolve_drafts(&mut data, "demo", decisions),
            Err("self_statement_exists".into())
        );
        assert_eq!(data, before);
    }

    #[test]
    fn s661_r2_p2_9_same_pair_twice_is_refused_before_any_change() {
        let mut data = draft_data();
        data["logs"].as_array_mut().unwrap().push(json!({
            "id":"a:2", "space":"demo", "subject":"item:1", "kind":"rating.score",
            "author":"self", "voice":"agent:local/rating", "value":[3], "basis":"opinion",
            "prov":{"capability":"local/rating","source":"test"}, "state":"draft"
        }));
        let before = data.clone();
        assert_eq!(
            resolve_drafts(
                &mut data,
                "demo",
                vec![
                    owner::DraftDecision {
                        id: "a:1".into(),
                        action: "confirm".into(),
                        value: None
                    },
                    owner::DraftDecision {
                        id: "a:2".into(),
                        action: "confirm".into(),
                        value: None
                    },
                ],
            ),
            Err("self_statement_exists".into())
        );
        assert_eq!(data, before);
    }

    #[test]
    fn f_agt_2_ac1_confirm_creates_agent_assisted_participant_attitude() {
        // F-AGT-2: confirmation creates an agent-assisted participant attitude.
        let mut data = draft_data();
        let decision = owner::DraftDecision {
            id: "a:1".into(),
            action: "confirm".into(),
            value: None,
        };
        assert_eq!(resolve_drafts(&mut data, "demo", vec![decision]), Ok(()));
        assert_eq!(data["logs"][0]["state"], "resolved");
        assert_eq!(data["logs"][1]["author"], "self");
        assert_eq!(data["logs"][1]["voice"], "self");
        assert_eq!(data["logs"][1]["basis"], "assessment");
        assert_eq!(data["logs"][1]["prov"]["source"], "agent-assisted:a:1");
        let attribution = statement_attribution(&data["logs"][1]).unwrap();
        assert_eq!(attribution.stated_by, "page");
        assert_eq!(attribution.named_mod, None);
    }

    #[test]
    fn f_agt_3_ac2_edit_and_drop_resolve_independently() {
        // F-AGT-3: edit and drop decisions resolve independently.
        let mut edited = draft_data();
        let decision = owner::DraftDecision {
            id: "a:1".into(),
            action: "confirm".into(),
            value: Some(vec![9]),
        };
        assert_eq!(resolve_drafts(&mut edited, "demo", vec![decision]), Ok(()));
        assert_eq!(edited["logs"][1]["value"], json!([9]));
        let mut dropped = draft_data();
        let decision = owner::DraftDecision {
            id: "a:1".into(),
            action: "drop".into(),
            value: None,
        };
        assert_eq!(resolve_drafts(&mut dropped, "demo", vec![decision]), Ok(()));
        assert_eq!(dropped["logs"].as_array().map(Vec::len), Some(1));
    }

    #[test]
    fn s665_p34_drop_corrupt_draft_without_reading_its_pair() {
        let mut data = draft_data();
        data["logs"][0]["subject"] = json!(null);
        data["logs"][0]["kind"] = json!(null);
        let drop = owner::DraftDecision {
            id: "a:1".into(),
            action: "drop".into(),
            value: None,
        };
        assert_eq!(resolve_drafts(&mut data, "demo", vec![drop]), Ok(()));
        assert_eq!(data["logs"][0]["state"], "resolved");
    }

    #[test]
    fn ac3_stale_draft_is_refused() {
        let mut data = draft_data();
        let decision = owner::DraftDecision {
            id: "a:0".into(),
            action: "confirm".into(),
            value: None,
        };
        assert_eq!(
            resolve_drafts(&mut data, "demo", vec![decision]),
            Err("draft_missing".into())
        );
    }

    #[test]
    fn f_agt_1_ac1_agents_cannot_state_in_participant_voice() {
        // F-AGT-1: agents cannot state in the participant's voice.
        assert_eq!(
            validate_voice("mod:rating", "local/rating", "self", false),
            Err("invalid_voice".into())
        );
        assert_eq!(
            validate_voice("mod:rating", "local/rating", "agent:local/rating", false),
            Ok("agent:local/rating".into())
        );
        assert_eq!(
            validate_voice("page", "page", "self", false),
            Ok("self".into())
        );
        assert_eq!(
            validate_voice("mod:rating", "local/rating", "agent:local/other", false),
            Err("invalid_voice".into())
        );
        assert_eq!(
            validate_voice("agent:rater", "agent:rater", "self", false),
            Err("invalid_voice".into())
        );
        assert_eq!(
            validate_voice("agent:rater", "agent:rater", "agent:other", false),
            Err("invalid_voice".into())
        );
        assert_eq!(
            validate_voice("page", "page", "agent:rater", false),
            Err("invalid_voice".into())
        );
    }

    #[test]
    fn f_agt_6_a_mod_cannot_state_in_the_participant_voice() {
        // F-AGT-6: until Q6 is answered no mod is guaranteed to be the participant, so a mod's
        // own `self` voice is refused as a stated attitude and as a draft; its agent voice works.
        for draft in [false, true] {
            assert_eq!(
                validate_voice("mod:rating", "local/rating", "self", draft),
                Err("invalid_voice".into())
            );
            assert_eq!(
                validate_voice("mod:rating", "local/rating", "agent:local/rating", draft),
                Ok("agent:local/rating".into())
            );
        }
    }

    #[test]
    fn regress_s240_page_voice_needs_page_who_and_identity() {
        // F-AGT-6: only the participant's own page states in the `self` voice.
        assert_eq!(
            validate_voice("page", "local/rating", "self", false),
            Err("invalid_voice".into())
        );
        assert_eq!(
            validate_voice("mod:rating", "page", "self", false),
            Err("invalid_voice".into())
        );
    }

    #[test]
    fn ac2_invalid_caller_identity_is_refused() {
        assert_eq!(
            validate_voice("agent:other", "agent:rater", "agent:rater", false),
            Err("invalid_voice".into())
        );
        assert_eq!(
            validate_voice("mod:/", "/", "agent:/", false),
            Err("invalid_voice".into())
        );
    }

    #[test]
    fn ac2_mod_voice_follows_identity_not_local_name() {
        assert_eq!(
            validate_voice(
                "mod:rating-2",
                "pubkey/rating",
                "agent:pubkey/rating",
                false
            ),
            Ok("agent:pubkey/rating".into())
        );
        assert_eq!(
            validate_voice(
                "mod:collective-delibera",
                "pub/collective-deliberation",
                "agent:pub/collective-deliberation",
                true
            ),
            Ok("agent:pub/collective-deliberation".into())
        );
        assert_eq!(
            validate_voice("mod:rating", "/rating", "agent:/rating", false),
            Err("invalid_voice".into())
        );
        assert_eq!(
            validate_voice("mod:x", "local/", "agent:local/", false),
            Err("invalid_voice".into())
        );
        assert_eq!(
            validate_voice("mod:", "local/rating", "agent:local/rating", false),
            Err("invalid_voice".into())
        );
        assert_eq!(
            validate_voice("agent:", "agent:", "agent:", false),
            Err("invalid_voice".into())
        );
    }

    #[test]
    fn ac2_only_mods_draft_for_participant() {
        assert_eq!(
            validate_voice("page", "page", "self", true),
            Err("invalid_voice".into())
        );
        assert_eq!(
            validate_voice("agent:rater", "agent:rater", "agent:rater", true),
            Err("invalid_voice".into())
        );
        assert_eq!(
            validate_voice("mod:rating", "local/rating", "agent:local/rating", true),
            Ok("agent:local/rating".into())
        );
    }

    #[test]
    fn f_wrk_3_ac2_expired_claim_is_not_active() {
        // F-WRK-3: a claim stops being active after expiry.
        let claim = json!({"expires": 100});
        assert!(claim_active(&claim, 99));
        assert!(!claim_active(&claim, 100));
    }

    #[test]
    fn ac2_claims_do_not_expose_items_from_another_space() {
        let data =
            json!({"subjects": [{"id": "item:1", "space": "private", "kind": "rating.item"}]});
        let claim = json!({"item": "item:1", "space": "public"});
        assert_eq!(claim_item_kind(&data, &claim, "public"), None);
        assert_eq!(
            claim_item_kind(&data, &claim, "private"),
            Some("rating.item")
        );
    }

    #[test]
    fn adv_s236_subject_ref_leak() {
        let identity = "alice/rating";
        let score = "alice/rating#rating.score";
        let item = "alice/rating#subject.item";
        let mut data = json!({"subjects": [{"id": "item:1", "space": "s", "kind": item}],
            "declarations": {}, "approvals": {}});
        access::declare(&mut data, identity, vec![score.into()], vec![]).unwrap();
        access::approve(&mut data, identity, "s", vec![score.into()], vec![]).unwrap();
        let entry = json!({"space": "s", "subject": "item:1", "kind": score});
        assert!(!visible(&data, identity, "s", &entry));
        access::declare(&mut data, identity, vec![score.into(), item.into()], vec![]).unwrap();
        access::approve(
            &mut data,
            identity,
            "s",
            vec![score.into(), item.into()],
            vec![],
        )
        .unwrap();
        assert!(visible(&data, identity, "s", &entry));
        assert!(!visible(&data, identity, "other", &entry));
        assert!(!visible(
            &data,
            identity,
            "s",
            &json!({"space": "other", "subject": "item:1", "kind": score})
        ));
        assert!(!visible(
            &data,
            identity,
            "s",
            &json!({"space": "s", "subject": "item:1", "kind": "alice/rating#rating.hidden"})
        ));
        data["subjects"][0]["space"] = json!("other");
        assert!(!visible(&data, identity, "s", &entry));
    }
}
