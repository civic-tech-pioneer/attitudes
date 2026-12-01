//! Capability side of the C1 contract, owned by design/TECHNICAL.md section 7.
#![expect(unsafe_code, reason = "wit-bindgen generates component ABI exports")]
wit_bindgen::generate!({ path: "../wit", world: "attitudes-consumer", generate_all });
use exports::mods::attitudes_consumer::probe::Guest;
use mods::attitudes::api;
struct Consumer;
impl Guest for Consumer {
    fn run() -> bool {
        let Ok(subject) = api::subject("demo", "item", "A", "", &[]) else { return false; };
        let Ok(Some(found)) = api::get(&subject) else { return false; };
        let prov = api::Provenance { capability: "consumer".into(), source: "probe".into() };
        let Ok(attitude) = api::state("demo", &subject, "rating.score", &[42], &prov, "agent:rater/test") else { return false; };
        let Ok(draft) = api::draft("demo", &subject, "rating.score", &[43], &prov, "agent:rater/test") else { return false; };
        let Ok(current) = api::current("demo", &["rating.score".into()], None) else { return false; };
        let Ok(pending) = api::drafts("demo") else { return false; };
        let Ok(()) = api::claim("demo", "rating.todo", &subject, 1000) else { return false; };
        let Ok(claims) = api::claims("demo") else { return false; };
        let Ok(()) = api::retract("demo", &subject, "rating.score", "agent:rater/test") else { return false; };
        subject == "item:1" && found.refs.is_empty() && attitude == "a:2" && draft == "a:3"
            && current.len() == 1 && current[0].prov.capability == "mod:attitudes-consumer"
            && pending.len() == 1 && claims.len() == 1
    }
}
export!(Consumer);
