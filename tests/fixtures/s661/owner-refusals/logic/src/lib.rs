//! Non-page owner-call refusal probe (TECHNICAL 10, store/TECHNICAL 7).
#![expect(unsafe_code, reason = "wit-bindgen generates component ABI exports")]
wit_bindgen::generate!({ path: "../wit", world: "s661-owner-probe", generate_all });
use exports::mods::s661_owner_probe::probe::Guest;
use mods::attitudes::{api, owner, sharing};

struct Probe;
impl Guest for Probe {
    async fn ping() -> bool {
        true
    }
    async fn owner_refusals() -> Vec<String> {
        // The owner WIT record refers to sharing's shared-batch type.
        let _ = api::roles("s648".into()).await;
        let _ = sharing::spaces().await;
        vec![
            owner::self_identity()
                .await
                .err()
                .unwrap_or_else(|| "allowed".into()),
            owner::draft_dates("s648".into())
                .await
                .err()
                .unwrap_or_else(|| "allowed".into()),
        ]
    }
}
export!(Probe);
