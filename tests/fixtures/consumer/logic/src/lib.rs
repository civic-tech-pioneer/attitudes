//! Capability side of the C1 contract, owned by design/TECHNICAL.md section 7.
#![expect(unsafe_code, reason = "wit-bindgen generates component ABI exports")]
wit_bindgen::generate!({ path: "../wit", world: "attitudes-consumer", generate_all });
use exports::mods::attitudes_consumer::probe::Guest;
use mods::attitudes::api;
struct Consumer;
impl Guest for Consumer {
    fn run() -> bool {
        let item_kind = "local/attitudes-consumer#subject.item";
        let score_kind = "local/attitudes-consumer#rating.score";
        let work_kind = "local/attitudes-consumer#rating.todo";
        let Ok(()) = api::declare(&[item_kind.into(), score_kind.into(), work_kind.into()], &[item_kind.into(), score_kind.into(), work_kind.into()]) else { return false; };
        let Ok(subject) = api::subject("demo", item_kind, "A", "", &[]) else { return false; };
        let Ok(Some(found)) = api::get(&subject) else { return false; };
        let prov = api::SourceProvenance { source: "probe".into() };
        let Ok(attitude) = api::state("demo", &subject, score_kind, &[42], &prov, "agent:rater/test") else { return false; };
        let Ok(draft) = api::draft("demo", &subject, score_kind, &[43], &prov, "agent:rater/test") else { return false; };
        let Ok(current) = api::current("demo", &[score_kind.into()], None) else { return false; };
        let Ok(pending) = api::drafts("demo") else { return false; };
        let Ok(()) = api::claim("demo", work_kind, &subject, 1000) else { return false; };
        let Ok(claims) = api::claims("demo") else { return false; };
        let Ok(()) = api::retract("demo", &subject, score_kind, "agent:rater/test") else { return false; };
        subject == "local/attitudes-consumer#subject.item:1" && found.refs.is_empty() && attitude == "a:2" && draft == "a:3"
            && current.len() == 1 && current[0].prov.capability == "local/attitudes-consumer"
            && pending.len() == 1 && claims.len() == 1
    }
}
export!(Consumer);
