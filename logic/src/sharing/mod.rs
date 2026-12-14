//! Shared batch signature checks owned by design/TECHNICAL.md 8.2 and 8.4.

const KEY_ALPHABET: &[u8; 32] = b"ybndrfg8ejkmcpqxot1uwisza345h769";
const SIGN_PREFIX: &[u8] = b"watane/mod-sign/1\0";
pub const BATCH_PURPOSE: &str = "attitudes/space-batch/1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subject {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub body: String,
    pub refs: Vec<String>,
    pub capability: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attitude {
    pub voice: String,
    pub subject: String,
    pub kind: String,
    pub value: Vec<u8>,
    pub basis: u8,
    pub capability: String,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Batch {
    pub space: String,
    pub author: String,
    pub seq: u64,
    pub roster: Option<(String, Vec<String>)>,
    pub subjects: Vec<Subject>,
    pub attitudes: Vec<Attitude>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    pub asker: String,
    pub signature: Vec<u8>,
    pub payload: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held<'a> {
    pub batch: &'a Batch,
    pub bytes: &'a [u8],
}

/// Checks a candidate before any store mutation. `expected_author` is set
/// only for a fetch; an offered file may name any roster member.
#[expect(
    clippy::too_many_arguments,
    reason = "ordered 8.4 checks need the candidate and its trust context"
)]
pub fn check_candidate(
    space: &str,
    asker: Option<&str>,
    own_key: &str,
    expected_author: Option<&str>,
    members: &[String],
    followed: &[(String, bool)],
    held: Option<Held<'_>>,
    bytes: &[u8],
) -> Result<Batch, &'static str> {
    let file = decode_file(bytes)?;
    if asker.is_some_and(|known| known != file.asker) {
        return Err("asker_mismatch");
    }
    let batch = decode_payload(&file.payload)?;
    if batch.space != space {
        return Err("foreign_space");
    }
    if let Some(expected) = expected_author {
        if batch.author != expected {
            return Err("wrong_author");
        }
    } else if batch.author != own_key && !members.contains(&batch.author) {
        return Err("not_member");
    }
    if batch.author != own_key {
        let (_, compromised) = followed
            .iter()
            .find(|(key, _)| key == &batch.author)
            .ok_or("not_followed")?;
        if *compromised {
            return Err("compromised");
        }
    }
    verify(&batch.author, &file.asker, &file.payload, &file.signature)?;
    if batch.author != own_key && !members.contains(&batch.author) {
        return Err("not_member");
    }
    if let Some(previous) = &held {
        if let (Some((_, former)), Some((_, current))) = (&previous.batch.roster, &batch.roster)
            && former.iter().any(|key| {
                !current.contains(key)
                    && !followed
                        .iter()
                        .find(|(trusted, _)| trusted == key)
                        .is_some_and(|(_, compromised)| *compromised)
            })
        {
            return Err("roster_shrunk");
        }
        if batch.seq < previous.batch.seq {
            return Err("stale");
        }
        if batch.seq == previous.batch.seq {
            return if bytes == previous.bytes {
                Err("unchanged")
            } else {
                Err("equivocation")
            };
        }
    }
    Ok(batch)
}

fn push_str(out: &mut Vec<u8>, value: &str) -> Result<(), &'static str> {
    if value
        .chars()
        .any(|character| character.is_control() || crate::access::format_character(character))
    {
        return Err("form");
    }
    let len = u16::try_from(value.len()).map_err(|_| "form")?;
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(value.as_bytes());
    Ok(())
}

fn push_bytes(out: &mut Vec<u8>, value: &[u8]) -> Result<(), &'static str> {
    let len = u16::try_from(value.len()).map_err(|_| "form")?;
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(value);
    Ok(())
}

pub fn encode_payload(batch: &Batch) -> Result<Vec<u8>, &'static str> {
    if batch.seq == 0 || decode_key(&batch.author).is_err() || !batch.space.starts_with("shared:") {
        return Err("form");
    }
    let (convener, nonce) = batch
        .space
        .strip_prefix("shared:")
        .and_then(|s| s.split_once('.'))
        .ok_or("form")?;
    if nonce.len() != 32
        || !nonce
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err("form");
    }
    if decode_key(convener).is_err() || batch.roster.is_some() != (batch.author == convener) {
        return Err("form");
    }
    let mut out = vec![1];
    push_str(&mut out, &batch.space)?;
    push_str(&mut out, &batch.author)?;
    out.extend_from_slice(&batch.seq.to_be_bytes());
    if let Some((title, keys)) = &batch.roster {
        if title.len() > 1024
            || keys.len() > 15
            || keys.windows(2).any(|w| w[0] >= w[1])
            || keys
                .iter()
                .any(|key| key == convener || decode_key(key).is_err())
        {
            return Err("form");
        }
        out.push(1);
        push_str(&mut out, title)?;
        out.extend_from_slice(&u16::try_from(keys.len()).map_err(|_| "form")?.to_be_bytes());
        for key in keys {
            push_str(&mut out, key)?;
        }
    } else {
        out.push(0);
    }
    out.extend_from_slice(
        &u16::try_from(batch.subjects.len())
            .map_err(|_| "form")?
            .to_be_bytes(),
    );
    let mut previous = "";
    for subject in &batch.subjects {
        if subject.id.as_str() <= previous
            || !subject
                .id
                .starts_with(&format!("{}:{}.", subject.kind, batch.author))
            || subject.title.len() > 1024
            || subject.body.len() > 8192
            || !crate::access::valid_kind(&subject.kind)
        {
            return Err("form");
        }
        previous = &subject.id;
        for field in [&subject.id, &subject.kind, &subject.title, &subject.body] {
            push_str(&mut out, field)?;
        }
        out.extend_from_slice(
            &u16::try_from(subject.refs.len())
                .map_err(|_| "form")?
                .to_be_bytes(),
        );
        for reference in &subject.refs {
            push_str(&mut out, reference)?;
        }
        push_str(&mut out, &subject.capability)?;
    }
    out.extend_from_slice(
        &u16::try_from(batch.attitudes.len())
            .map_err(|_| "form")?
            .to_be_bytes(),
    );
    let mut previous = None;
    for attitude in &batch.attitudes {
        let key = (&attitude.voice, &attitude.subject, &attitude.kind);
        if previous.is_some_and(|earlier| earlier >= key)
            || attitude.voice != "self"
            || attitude.basis > 1
            || attitude.value.len() > 4096
            || !crate::access::valid_kind(&attitude.kind)
        {
            return Err("form");
        }
        previous = Some(key);
        for field in [&attitude.voice, &attitude.subject, &attitude.kind] {
            push_str(&mut out, field)?;
        }
        push_bytes(&mut out, &attitude.value)?;
        out.push(attitude.basis);
        push_str(&mut out, &attitude.capability)?;
        push_str(&mut out, &attitude.source)?;
    }
    if out.len() > 65_536 {
        return Err("batch_too_large");
    }
    Ok(out)
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}
impl<'a> Reader<'a> {
    fn take(&mut self, len: usize) -> Result<&'a [u8], &'static str> {
        let end = self.at.checked_add(len).ok_or("form")?;
        let slice = self.bytes.get(self.at..end).ok_or("form")?;
        self.at = end;
        Ok(slice)
    }
    fn u8(&mut self) -> Result<u8, &'static str> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, &'static str> {
        Ok(u16::from_be_bytes(
            self.take(2)?.try_into().map_err(|_| "form")?,
        ))
    }
    fn u32(&mut self) -> Result<u32, &'static str> {
        Ok(u32::from_be_bytes(
            self.take(4)?.try_into().map_err(|_| "form")?,
        ))
    }
    fn u64(&mut self) -> Result<u64, &'static str> {
        Ok(u64::from_be_bytes(
            self.take(8)?.try_into().map_err(|_| "form")?,
        ))
    }
    fn string(&mut self) -> Result<String, &'static str> {
        let len = usize::from(self.u16()?);
        let string = std::str::from_utf8(self.take(len)?).map_err(|_| "form")?;
        if string
            .chars()
            .any(|c| c.is_control() || crate::access::format_character(c))
        {
            return Err("form");
        }
        Ok(string.to_string())
    }
    fn bytes(&mut self) -> Result<Vec<u8>, &'static str> {
        let len = usize::from(self.u16()?);
        Ok(self.take(len)?.to_vec())
    }
    fn done(&self) -> bool {
        self.at == self.bytes.len()
    }
}

pub fn decode_payload(payload: &[u8]) -> Result<Batch, &'static str> {
    if payload.len() > 65_536 {
        return Err("batch_too_large");
    }
    let mut reader = Reader {
        bytes: payload,
        at: 0,
    };
    if reader.u8()? != 1 {
        return Err("form");
    }
    let space = reader.string()?;
    let author = reader.string()?;
    let seq = reader.u64()?;
    let roster = match reader.u8()? {
        0 => None,
        1 => {
            let title = reader.string()?;
            let count = reader.u16()?;
            let mut keys = Vec::new();
            for _ in 0..count {
                keys.push(reader.string()?);
            }
            Some((title, keys))
        }
        _ => return Err("form"),
    };
    let count = reader.u16()?;
    let mut subjects = Vec::new();
    for _ in 0..count {
        let id = reader.string()?;
        let kind = reader.string()?;
        let title = reader.string()?;
        let body = reader.string()?;
        let refs_count = reader.u16()?;
        let mut refs = Vec::new();
        for _ in 0..refs_count {
            refs.push(reader.string()?);
        }
        let capability = reader.string()?;
        subjects.push(Subject {
            id,
            kind,
            title,
            body,
            refs,
            capability,
        });
    }
    let count = reader.u16()?;
    let mut attitudes = Vec::new();
    for _ in 0..count {
        let voice = reader.string()?;
        let subject = reader.string()?;
        let kind = reader.string()?;
        attitudes.push(Attitude {
            voice,
            subject,
            kind,
            value: reader.bytes()?,
            basis: reader.u8()?,
            capability: reader.string()?,
            source: reader.string()?,
        });
    }
    if !reader.done() {
        return Err("form");
    }
    let batch = Batch {
        space,
        author,
        seq,
        roster,
        subjects,
        attitudes,
    };
    if encode_payload(&batch)? != payload {
        return Err("form");
    }
    Ok(batch)
}

pub fn encode_file(file: &File) -> Result<Vec<u8>, &'static str> {
    if file.signature.len() != 64 || file.payload.len() > 65_536 {
        return Err("form");
    }
    let mut out = b"attitudes-batch/1\n".to_vec();
    push_str(&mut out, &file.asker)?;
    out.extend_from_slice(&file.signature);
    out.extend_from_slice(
        &u32::try_from(file.payload.len())
            .map_err(|_| "form")?
            .to_be_bytes(),
    );
    out.extend_from_slice(&file.payload);
    Ok(out)
}

pub fn decode_file(bytes: &[u8]) -> Result<File, &'static str> {
    let mut reader = Reader { bytes, at: 0 };
    if reader.take(b"attitudes-batch/1\n".len())? != b"attitudes-batch/1\n" {
        return Err("form");
    }
    let asker = reader.string()?;
    let signature = reader.take(64)?.to_vec();
    let len = usize::try_from(reader.u32()?).map_err(|_| "form")?;
    if len > 65_536 {
        return Err("form");
    }
    let payload = reader.take(len)?.to_vec();
    if !reader.done() {
        return Err("form");
    }
    Ok(File {
        asker,
        signature,
        payload,
    })
}

pub fn decode_key(text: &str) -> Result<[u8; 32], &'static str> {
    if text.len() != 52 {
        return Err("form");
    }
    let mut result = [0_u8; 32];
    let mut bits = 0_u64;
    let mut count = 0;
    let mut written = 0;
    for symbol in text.bytes() {
        let value = KEY_ALPHABET
            .iter()
            .position(|candidate| *candidate == symbol)
            .ok_or("form")?;
        bits = (bits << 5) | value as u64;
        count += 5;
        if count >= 8 {
            count -= 8;
            result[written] = (bits >> count) as u8;
            written += 1;
            bits &= (1 << count) - 1;
        }
    }
    if written != 32 || bits != 0 {
        return Err("form");
    }
    Ok(result)
}

pub fn signed_message(asker: &str, payload: &[u8]) -> Result<Vec<u8>, &'static str> {
    let asker_len = u16::try_from(asker.len()).map_err(|_| "form")?;
    let purpose_len = u16::try_from(BATCH_PURPOSE.len()).map_err(|_| "form")?;
    let payload_len = u32::try_from(payload.len()).map_err(|_| "form")?;
    if payload.len() > 65_536 {
        return Err("batch_too_large");
    }
    let mut message = Vec::with_capacity(
        SIGN_PREFIX.len() + 8 + asker.len() + BATCH_PURPOSE.len() + payload.len(),
    );
    message.extend_from_slice(SIGN_PREFIX);
    message.extend_from_slice(&asker_len.to_be_bytes());
    message.extend_from_slice(asker.as_bytes());
    message.extend_from_slice(&purpose_len.to_be_bytes());
    message.extend_from_slice(BATCH_PURPOSE.as_bytes());
    message.extend_from_slice(&payload_len.to_be_bytes());
    message.extend_from_slice(payload);
    Ok(message)
}

pub fn verify(
    key_text: &str,
    asker: &str,
    payload: &[u8],
    signature: &[u8],
) -> Result<(), &'static str> {
    let key = decode_key(key_text).map_err(|_| "bad_signature")?;
    let public = ed25519_compact::PublicKey::from_slice(&key).map_err(|_| "bad_signature")?;
    let signature =
        ed25519_compact::Signature::from_slice(signature).map_err(|_| "bad_signature")?;
    let message = signed_message(asker, payload)?;
    public
        .verify(&message, &signature)
        .map_err(|_| "bad_signature")
}

#[cfg(test)]
pub(crate) mod goldens;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ac5_independent_signed_goldens_match_wire_and_keys() {
        for bytes in [
            goldens::CONVENER_1.as_slice(),
            goldens::CONVENER_EMPTY.as_slice(),
            goldens::MEMBER_1.as_slice(),
            goldens::MEMBER_MISSING.as_slice(),
        ] {
            let file = decode_file(bytes).expect("file");
            let batch = decode_payload(&file.payload).expect("payload");
            assert_eq!(encode_payload(&batch).expect("encode"), file.payload);
            assert_eq!(encode_file(&file).expect("encode file"), bytes);
            verify(&batch.author, &file.asker, &file.payload, &file.signature)
                .expect("independent signature");
        }
    }

    #[test]
    fn ac6_f_shr_10_rejects_attacker_goldens_in_order() {
        // F-SHR-10: each attack is rejected before the held batch can change.
        let alice = "8iybxo9eeqriirizbkuw4g56z1qjomgxf5njpdgy3ik9nkzwcagy";
        let bob = "47pjoycnsrfmxikm95jh13y88e8qnhzu5kungjpxyepgt7a8krpy";
        let cleo = "9teh5dundno48dprx5eyrc8omyrbp5euze3o8mn77qetk1rooy1o";
        let space = format!("shared:{alice}.00112233445566778899aabbccddeeff");
        let members = vec![alice.into(), bob.into(), cleo.into()];
        let followed = vec![
            (alice.into(), false),
            (bob.into(), false),
            (cleo.into(), false),
        ];
        let check = |bytes, held| {
            check_candidate(
                &space,
                Some("local/attitudes"),
                alice,
                None,
                &members,
                &followed,
                held,
                bytes,
            )
        };
        let first = goldens::MEMBER_1;
        let second = goldens::MEMBER_2;
        let first_batch =
            decode_payload(&decode_file(first).expect("first file").payload).expect("first batch");
        let second_batch = decode_payload(&decode_file(second).expect("second file").payload)
            .expect("second batch");
        assert_eq!(
            check(
                second,
                Some(Held {
                    batch: &first_batch,
                    bytes: first
                })
            ),
            Ok(second_batch.clone())
        );
        assert_eq!(
            check(
                first,
                Some(Held {
                    batch: &second_batch,
                    bytes: second
                })
            ),
            Err("stale")
        );
        assert_eq!(
            check(
                goldens::MEMBER_1_EQUIVOCAL,
                Some(Held {
                    batch: &first_batch,
                    bytes: first
                })
            ),
            Err("equivocation")
        );
        for (bytes, expected) in [
            (goldens::MEMBER_1_FLIPPED.as_slice(), "bad_signature"),
            (goldens::MEMBER_1_OTHER_SPACE.as_slice(), "foreign_space"),
            (goldens::MEMBER_1_AS_CLEO.as_slice(), "bad_signature"),
            (goldens::MEMBER_1_ASKER.as_slice(), "asker_mismatch"),
            (goldens::MEMBER_1_NONCANONICAL.as_slice(), "form"),
            (goldens::STRANGER_1.as_slice(), "not_member"),
            // S406: the convener's batch altered, and one signed by another key.
            (goldens::CONVENER_1_FLIPPED.as_slice(), "bad_signature"),
            (goldens::CONVENER_1_FORGED.as_slice(), "bad_signature"),
        ] {
            assert_eq!(check(bytes, None), Err(expected));
        }
        let convener2 = goldens::CONVENER_2;
        let convener2_batch =
            decode_payload(&decode_file(convener2).expect("convener file").payload)
                .expect("convener batch");
        assert_eq!(
            check(
                goldens::CONVENER_2_SHRUNK,
                Some(Held {
                    batch: &convener2_batch,
                    bytes: convener2
                })
            ),
            Err("roster_shrunk")
        );
        let shrunk = goldens::CONVENER_2_SHRUNK;
        let shrunk_batch =
            decode_payload(&decode_file(shrunk).expect("file").payload).expect("payload");
        let removed = convener2_batch
            .roster
            .as_ref()
            .expect("old roster")
            .1
            .iter()
            .find(|key| {
                !shrunk_batch
                    .roster
                    .as_ref()
                    .expect("new roster")
                    .1
                    .contains(key)
            })
            .expect("removed key");
        let compromised = vec![(alice.to_string(), false), (removed.clone(), true)];
        let earlier = Batch {
            seq: 1,
            ..convener2_batch.clone()
        };
        assert_eq!(
            check_candidate(
                &space,
                Some("local/attitudes"),
                alice,
                None,
                &members,
                &compromised,
                Some(Held {
                    batch: &earlier,
                    bytes: convener2
                }),
                shrunk,
            ),
            Ok(shrunk_batch.clone()),
            "F-SHR-5 / F-SHR-6: a reader accepts removal of a compromised key"
        );
        assert_eq!(
            check_candidate(
                &space,
                Some("local/attitudes"),
                alice,
                None,
                &members,
                &compromised,
                Some(Held {
                    batch: &convener2_batch,
                    bytes: convener2
                }),
                shrunk,
            ),
            Err("equivocation"),
        );
        assert_eq!(
            check_candidate(
                &space,
                Some("local/attitudes"),
                alice,
                None,
                &members,
                &[(alice.into(), false), ("other".into(), true)],
                Some(Held {
                    batch: &earlier,
                    bytes: convener2
                }),
                shrunk,
            ),
            Err("roster_shrunk"),
            "an unrelated compromised key cannot permit roster removal"
        );
    }

    #[test]
    fn adv_s529_duplicate_followed_entry_lets_convener_drop_trusted_member() {
        let alice = "8iybxo9eeqriirizbkuw4g56z1qjomgxf5njpdgy3ik9nkzwcagy";
        let bob = "47pjoycnsrfmxikm95jh13y88e8qnhzu5kungjpxyepgt7a8krpy";
        let cleo = "9teh5dundno48dprx5eyrc8omyrbp5euze3o8mn77qetk1rooy1o";
        let space = format!("shared:{alice}.00112233445566778899aabbccddeeff");
        let members: Vec<String> = vec![alice.into(), bob.into(), cleo.into()];
        let convener2 = goldens::CONVENER_2;
        let c2 = decode_payload(&decode_file(convener2).expect("file").payload).expect("payload");
        let shrunk = goldens::CONVENER_2_SHRUNK;
        let sb = decode_payload(&decode_file(shrunk).expect("file").payload).expect("payload");
        let removed = c2
            .roster
            .as_ref()
            .expect("roster")
            .1
            .iter()
            .find(|key| !sb.roster.as_ref().expect("roster").1.contains(key))
            .expect("removed")
            .clone();
        let followed = vec![
            (alice.into(), false),
            (bob.into(), false),
            (cleo.into(), false),
            (removed, true),
        ];
        let earlier = Batch { seq: 1, ..c2 };
        assert_eq!(
            check_candidate(
                &space,
                Some("local/attitudes"),
                "own",
                Some(alice),
                &members,
                &followed,
                Some(Held {
                    batch: &earlier,
                    bytes: convener2
                }),
                shrunk
            ),
            Err("roster_shrunk"),
            "a first followed entry that trusts the removed key must refuse shrink"
        );
    }

    #[test]
    fn f_shr_7_trust_and_expected_author_refuse_before_storing() {
        let alice = "8iybxo9eeqriirizbkuw4g56z1qjomgxf5njpdgy3ik9nkzwcagy";
        let bob = "47pjoycnsrfmxikm95jh13y88e8qnhzu5kungjpxyepgt7a8krpy";
        let cleo = "9teh5dundno48dprx5eyrc8omyrbp5euze3o8mn77qetk1rooy1o";
        let space = format!("shared:{alice}.00112233445566778899aabbccddeeff");
        let members: Vec<String> = vec![alice.into(), bob.into(), cleo.into()];
        let held_bytes = goldens::MEMBER_1;
        let held_batch =
            decode_payload(&decode_file(held_bytes).expect("file").payload).expect("batch");
        let check = |expected: Option<&str>, followed: &[(String, bool)]| {
            check_candidate(
                &space,
                Some("local/attitudes"),
                cleo,
                expected,
                &members,
                followed,
                Some(Held {
                    batch: &held_batch,
                    bytes: held_bytes,
                }),
                goldens::MEMBER_2,
            )
        };
        let trusted = vec![(alice.to_string(), false), (bob.to_string(), false)];
        check(None, &trusted).expect("trusted candidate");
        assert_eq!(check(Some(cleo), &trusted), Err("wrong_author"));
        assert_eq!(
            check(None, &[(alice.to_string(), false)]),
            Err("not_followed")
        );
        assert_eq!(
            check(None, &[(alice.to_string(), false), (bob.to_string(), true)]),
            Err("compromised")
        );
        let roster_less: Vec<String> = vec![alice.into(), cleo.into()];
        assert_eq!(
            check_candidate(
                &space,
                Some("local/attitudes"),
                cleo,
                Some(bob),
                &roster_less,
                &trusted,
                None,
                goldens::MEMBER_2
            ),
            Err("not_member")
        );
    }

    #[test]
    fn ac3_snapshot_form_roundtrips_and_rejects_trailing_bytes() {
        let alice = "8iybxo9eeqriirizbkuw4g56z1qjomgxf5njpdgy3ik9nkzwcagy";
        let bob = "47pjoycnsrfmxikm95jh13y88e8qnhzu5kungjpxyepgt7a8krpy";
        let space = format!("shared:{alice}.00112233445566778899aabbccddeeff");
        let batch = Batch {
            space,
            author: bob.into(),
            seq: 1,
            roster: None,
            subjects: vec![],
            attitudes: vec![Attitude {
                voice: "self".into(),
                subject: format!("local/rating#rating.item:{alice}.1"),
                kind: "local/rating#rating.score".into(),
                value: vec![7],
                basis: 0,
                capability: "local/rating".into(),
                source: String::new(),
            }],
        };
        let payload = encode_payload(&batch).expect("encode");
        assert_eq!(payload.len(), 296);
        assert_eq!(decode_payload(&payload), Ok(batch));
        let mut bad = payload.clone();
        bad.push(0);
        assert_eq!(decode_payload(&bad), Err("form"));
        let file = File {
            asker: "local/attitudes".into(),
            signature: vec![0; 64],
            payload,
        };
        let bytes = encode_file(&file).expect("file");
        assert_eq!(bytes.len(), 399);
        assert_eq!(decode_file(&bytes), Ok(file));
    }

    #[test]
    fn form_refuses_invalid_batch_fields() {
        let member = decode_payload(&decode_file(goldens::MEMBER_1).unwrap().payload).unwrap();
        let convener = decode_payload(&decode_file(goldens::CONVENER_1).unwrap().payload).unwrap();
        let mut bad = member.clone();
        bad.attitudes.push(bad.attitudes[0].clone());
        assert_eq!(encode_payload(&bad), Err("form"), "duplicate attitude");
        bad = member.clone();
        let mut earlier = bad.attitudes[0].clone();
        earlier.kind = "local/rating#rating.a".into();
        bad.attitudes.push(earlier);
        assert_eq!(encode_payload(&bad), Err("form"), "attitude order");
        bad = member.clone();
        bad.attitudes[0].value = vec![0; 4097];
        assert_eq!(encode_payload(&bad), Err("form"), "value bound");
        bad = member.clone();
        bad.attitudes[0].basis = 2;
        assert_eq!(encode_payload(&bad), Err("form"), "basis bound");
        bad = member.clone();
        bad.attitudes[0].voice = "other".into();
        assert_eq!(encode_payload(&bad), Err("form"), "voice");
        bad = member.clone();
        bad.roster = convener.roster.clone();
        assert_eq!(encode_payload(&bad), Err("form"), "non-convener roster");
        bad = convener.clone();
        bad.roster.as_mut().unwrap().0 = "x".repeat(1025);
        assert_eq!(encode_payload(&bad), Err("form"), "roster title bound");
        bad = convener.clone();
        let duplicate = bad.roster.as_ref().unwrap().1[0].clone();
        bad.roster.as_mut().unwrap().1.push(duplicate);
        assert_eq!(encode_payload(&bad), Err("form"), "roster order");
        bad = convener.clone();
        bad.roster.as_mut().unwrap().1 = (0..16).map(|index| format!("{:052}", index)).collect();
        assert_eq!(encode_payload(&bad), Err("form"), "roster count bound");
        bad = convener.clone();
        bad.subjects[0].title = "x".repeat(1025);
        assert_eq!(encode_payload(&bad), Err("form"), "subject title bound");
        bad = convener.clone();
        bad.subjects[0].body = "x".repeat(8193);
        assert_eq!(encode_payload(&bad), Err("form"), "subject body bound");
        bad = convener.clone();
        bad.subjects[0].id = bad.subjects[0].id.replace(&convener.author, &member.author);
        assert_eq!(encode_payload(&bad), Err("form"), "subject maker");
        bad = convener.clone();
        bad.subjects.push(bad.subjects[0].clone());
        assert_eq!(encode_payload(&bad), Err("form"), "duplicate subject");
    }

    #[test]
    fn form_refuses_payloads_over_65536_bytes() {
        let mut batch =
            decode_payload(&decode_file(goldens::MEMBER_1).expect("file").payload).expect("batch");
        let base = batch.attitudes[0].clone();
        batch.attitudes = (0..15)
            .map(|index| {
                let mut item = base.clone();
                item.kind = format!("local/rating#rating.score{index:02}");
                item.value = vec![0; 4096];
                item
            })
            .collect();
        assert!(encode_payload(&batch).is_ok(), "15 bounded values fit");
        batch.attitudes.push({
            let mut item = base;
            item.kind = "local/rating#rating.score15".into();
            item.value = vec![0; 4096];
            item
        });
        assert_eq!(encode_payload(&batch), Err("batch_too_large"));
        assert_eq!(decode_payload(&vec![0; 65_537]), Err("batch_too_large"));
    }

    #[test]
    fn f_shr_10_encode_refuses_kinds_a_reader_refuses() {
        let convener = decode_payload(&decode_file(goldens::CONVENER_1).expect("file").payload)
            .expect("batch");
        let author = convener.author.clone();
        for kind in ["local/rating#rating:item.bad", "foo", "page#item"] {
            let mut bad = convener.clone();
            bad.subjects[0].kind = kind.into();
            bad.subjects[0].id = format!("{kind}:{author}.1");
            assert_eq!(encode_payload(&bad), Err("form"), "subject kind {kind}");
        }
        let member =
            decode_payload(&decode_file(goldens::MEMBER_1).expect("file").payload).expect("batch");
        for kind in ["local/rating#rating:score.bad", "foo", "page#item"] {
            let mut bad = member.clone();
            bad.attitudes[0].kind = kind.into();
            assert_eq!(encode_payload(&bad), Err("form"), "attitude kind {kind}");
        }
    }

    /// Swaps every `from` in `bytes` for `to`, of the same length, to build a wire the encoder refuses.
    fn swapped(bytes: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
        assert_eq!(from.len(), to.len());
        let mut out = bytes.to_vec();
        let mut found = false;
        let mut at = 0;
        while at + from.len() <= out.len() {
            if &out[at..at + from.len()] == from {
                out[at..at + from.len()].copy_from_slice(to);
                found = true;
                at += from.len();
            } else {
                at += 1;
            }
        }
        assert!(found, "nothing swapped");
        out
    }

    #[test]
    fn f_shr_10_decode_rejects_kind_delimiters_inside_batch() {
        let convener = decode_file(goldens::CONVENER_1).expect("file").payload;
        let bad = swapped(&convener, b"rating#rating.item", b"rating#ra:ing.item");
        assert_eq!(decode_payload(&bad), Err("form"), "subject kind");
        let member = decode_file(goldens::MEMBER_1).expect("file").payload;
        let bad = swapped(&member, b"rating#rating.score", b"rating#ra:ing.score");
        assert_eq!(decode_payload(&bad), Err("form"), "attitude kind");
    }

    #[test]
    fn p17_payload_of_exactly_65536_bytes_fits() {
        let mut batch =
            decode_payload(&decode_file(goldens::MEMBER_1).expect("file").payload).expect("batch");
        let base = batch.attitudes[0].clone();
        batch.attitudes = (0..16)
            .map(|index| {
                let mut item = base.clone();
                item.kind = format!("local/rating#rating.score{index:02}");
                item.value = if index < 15 { vec![0; 4096] } else { vec![] };
                item
            })
            .collect();
        let short = encode_payload(&batch).expect("short").len();
        assert!(short < 65_536 && 65_536 - short <= 4096, "{short}");
        batch.attitudes[15].value = vec![0; 65_536 - short];
        let payload = encode_payload(&batch).expect("exactly 65,536 bytes fit");
        assert_eq!(payload.len(), 65_536);
        assert_eq!(decode_payload(&payload), Ok(batch.clone()));
        batch.attitudes[15].value.push(0);
        assert_eq!(encode_payload(&batch), Err("batch_too_large"));
    }

    #[test]
    fn form_refuses_bad_wire_versions_and_lengths() {
        let file = decode_file(goldens::MEMBER_1).unwrap();
        let mut payload = file.payload.clone();
        payload[0] = 2;
        assert_eq!(decode_payload(&payload), Err("form"), "payload version");
        let mut bytes = goldens::MEMBER_1.to_vec();
        bytes[16] = b'2';
        assert_eq!(decode_file(&bytes), Err("form"), "file version");
        let mut bytes = goldens::MEMBER_1.to_vec();
        bytes.push(0);
        assert_eq!(decode_file(&bytes), Err("form"), "trailing byte");
        let mut bytes = goldens::MEMBER_1.to_vec();
        bytes.pop();
        assert_eq!(decode_file(&bytes), Err("form"), "truncated payload");
        assert_eq!(
            decode_file(&goldens::MEMBER_1[..20]),
            Err("form"),
            "truncated header"
        );
    }

    #[test]
    fn ac4_candidate_rejects_forgery_and_replay() {
        let seed = [
            0x9d, 0x61, 0xb1, 0x9d, 0xef, 0xfd, 0x5a, 0x60, 0xba, 0x84, 0x4a, 0xf4, 0x92, 0xec,
            0x2c, 0xc4, 0x44, 0x49, 0xc5, 0x69, 0x7b, 0x32, 0x69, 0x19, 0x70, 0x3b, 0xac, 0x03,
            0x1c, 0xae, 0x7f, 0x60,
        ];
        let pair = ed25519_compact::KeyPair::from_seed(ed25519_compact::Seed::new(seed));
        let own = encode_key(pair.pk.as_ref());
        let alice = "8iybxo9eeqriirizbkuw4g56z1qjomgxf5njpdgy3ik9nkzwcagy";
        let space = format!("shared:{alice}.00112233445566778899aabbccddeeff");
        let batch = Batch {
            space: space.clone(),
            author: own.clone(),
            seq: 1,
            roster: None,
            subjects: vec![],
            attitudes: vec![],
        };
        let payload = encode_payload(&batch).expect("payload");
        let signature = pair.sk.sign(
            signed_message("local/attitudes", &payload).expect("message"),
            None,
        );
        let bytes = encode_file(&File {
            asker: "local/attitudes".into(),
            signature: signature.as_ref().to_vec(),
            payload,
        })
        .expect("file");
        let members = vec![own.clone()];
        let followed = vec![(own.clone(), false)];
        let check = |candidate: &[u8], held| {
            check_candidate(
                &space,
                Some("local/attitudes"),
                alice,
                None,
                &members,
                &followed,
                held,
                candidate,
            )
        };
        assert_eq!(check(&bytes, None), Ok(batch.clone()));
        assert_eq!(
            check(
                &bytes,
                Some(Held {
                    batch: &batch,
                    bytes: &bytes
                })
            ),
            Err("unchanged")
        );
        let mut forged = bytes.clone();
        // Flip a signature byte while keeping the envelope and payload valid.
        let signature_start = b"attitudes-batch/1\n".len() + 2 + "local/attitudes".len();
        forged[signature_start] ^= 1;
        assert_eq!(check(&forged, None), Err("bad_signature"));
    }

    #[test]
    fn ac1_rfc8032_test_one_key_decodes() {
        let key = decode_key("47pjoycnsrfmxikm95jh13y88e8qnhzu5kungjpxyepgt7a8krpy").expect("key");
        assert_eq!(
            key,
            [
                0xd7, 0x5a, 0x98, 0x01, 0x82, 0xb1, 0x0a, 0xb7, 0xd5, 0x4b, 0xfe, 0xd3, 0xc9, 0x64,
                0x07, 0x3a, 0x0e, 0xe1, 0x72, 0xf3, 0xda, 0xa6, 0x23, 0x25, 0xaf, 0x02, 0x1a, 0x68,
                0xf7, 0x07, 0x51, 0x1a
            ]
        );
    }

    #[test]
    fn ac2_signing_domain_and_payload_are_bound() {
        let seed = [
            0x9d, 0x61, 0xb1, 0x9d, 0xef, 0xfd, 0x5a, 0x60, 0xba, 0x84, 0x4a, 0xf4, 0x92, 0xec,
            0x2c, 0xc4, 0x44, 0x49, 0xc5, 0x69, 0x7b, 0x32, 0x69, 0x19, 0x70, 0x3b, 0xac, 0x03,
            0x1c, 0xae, 0x7f, 0x60,
        ];
        let pair = ed25519_compact::KeyPair::from_seed(ed25519_compact::Seed::new(seed));
        let key = "47pjoycnsrfmxikm95jh13y88e8qnhzu5kungjpxyepgt7a8krpy";
        // Only a valid signature over this domain and payload is accepted.
        assert!(verify(key, "local/attitudes", b"x", &[0_u8; 64]).is_err());
        let message = signed_message("local/attitudes", b"x").expect("message");
        let signature = pair.sk.sign(&message, None);
        let own_key = pair.pk.as_ref();
        let own_key_text = encode_key(own_key);
        verify(&own_key_text, "local/attitudes", b"x", signature.as_ref()).expect("valid");
        assert_eq!(
            verify(&own_key_text, "local/other", b"x", signature.as_ref()),
            Err("bad_signature")
        );
        assert_eq!(
            verify(&own_key_text, "local/attitudes", b"y", signature.as_ref()),
            Err("bad_signature")
        );
    }

    fn encode_key(bytes: &[u8]) -> String {
        let mut output = String::new();
        let mut bits = 0_u64;
        let mut count = 0;
        for byte in bytes {
            bits = (bits << 8) | u64::from(*byte);
            count += 8;
            while count >= 5 {
                count -= 5;
                output.push(char::from(KEY_ALPHABET[((bits >> count) & 31) as usize]));
                bits &= (1 << count) - 1;
            }
        }
        if count > 0 {
            output.push(char::from(KEY_ALPHABET[(bits << (5 - count)) as usize]));
        }
        output
    }
}
