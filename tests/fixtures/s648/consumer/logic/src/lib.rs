//! Published-identity consumer of the C1 store (TECHNICAL 10, store/TECHNICAL 7).
#![expect(unsafe_code, reason = "wit-bindgen generates component ABI exports")]
wit_bindgen::generate!({ path: "../wit", world: "s648-probe", generate_all });
use exports::mods::s648_probe::probe::Guest;
use mods::attitudes::{api, owner, sharing};
use watane::host::caller;

struct Probe;
fn own() -> Result<String, String> {
    caller::self_identity().map_err(|error| format!("identity:{error:?}"))
}
impl Guest for Probe {
    async fn owner_refusals() -> Vec<String> {
        // The owner WIT record refers to sharing's shared-batch type; import its interface too.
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
    async fn identity() -> String {
        own().unwrap_or_else(|error| error)
    }
    async fn declare() -> String {
        let id = match own() {
            Ok(id) => id,
            Err(error) => return error,
        };
        let item = format!("{id}#subject.item");
        let score = format!("{id}#rating.score");
        let work = format!("{id}#rating.todo");
        match api::declare(
            vec![item.clone(), score.clone(), work.clone()],
            vec![item, score, work],
        )
        .await
        {
            Ok(()) => "ok".into(),
            Err(error) => error,
        }
    }
    async fn round_trip(space: String) -> String {
        let id = match own() {
            Ok(id) => id,
            Err(error) => return error,
        };
        let item = format!("{id}#subject.item");
        let score = format!("{id}#rating.score");
        let subject =
            match api::subject(space.clone(), item, "S648 item".into(), "".into(), vec![]).await {
                Ok(subject) => subject,
                Err(error) => return error,
            };
        let attitude = match api::state(
            space.clone(),
            subject.clone(),
            score.clone(),
            vec![7],
            "opinion".into(),
            api::SourceProvenance {
                source: "s648".into(),
            },
            format!("agent:{id}"),
        )
        .await
        {
            Ok(attitude) => attitude,
            Err(error) => return error,
        };
        match api::current(space, vec![score], Some(vec![subject.clone()])).await {
            Ok(rows) if rows.len() == 1 && rows[0].id == attitude => {
                format!("{subject}|{attitude}")
            }
            Ok(_) => "current_mismatch".into(),
            Err(error) => error,
        }
    }
    async fn make_item(space: String) -> String {
        let id = match own() {
            Ok(id) => id,
            Err(error) => return error,
        };
        api::subject(
            space,
            format!("{id}#subject.item"),
            "S648 item".into(),
            "".into(),
            vec![],
        )
        .await
        .unwrap_or_else(|error| error)
    }
    async fn draft(space: String, subject: String) -> String {
        let id = match own() {
            Ok(id) => id,
            Err(error) => return error,
        };
        api::draft(
            space,
            subject,
            format!("{id}#rating.score"),
            vec![8],
            "opinion".into(),
            api::SourceProvenance {
                source: "s648-draft".into(),
            },
            format!("agent:{id}"),
        )
        .await
        .unwrap_or_else(|error| error)
    }
    async fn role_declare() -> String {
        let id = match own() {
            Ok(id) => id,
            Err(error) => return error,
        };
        api::declare_role(
            "rater".into(),
            "fixture-rater".into(),
            format!("{id}#rating.todo"),
            format!("{id}#subject.item"),
            format!("{id}#rating.score"),
            "assessment".into(),
            "stated".into(),
        )
        .await
        .map(|()| "ok".into())
        .unwrap_or_else(|error| error)
    }
    async fn replay(space: String, item: String) -> String {
        api::replay(space, "rater".into(), item, vec![8])
            .await
            .unwrap_or_else(|error| error)
    }
    async fn role_turn(space: String, item: String) -> String {
        api::role_turn(space, "rater".into(), item, 60_000)
            .await
            .unwrap_or_else(|error| format!("error:{error:?}"))
    }
    async fn foreign_kind() -> String {
        match api::declare(vec![], vec!["local/other#rating.score".into()]).await {
            Ok(()) => "wrongly_accepted".into(),
            Err(error) => error,
        }
    }
    async fn write_kind(kind: String) -> String {
        api::declare(vec![], vec![kind])
            .await
            .map(|()| "ok".into())
            .unwrap_or_else(|error| error)
    }
    async fn constant_declare() -> String {
        api::declare(
            vec!["local/s648-probe#subject.item".into()],
            vec![
                "local/s648-probe#subject.item".into(),
                "local/s648-probe#rating.score".into(),
            ],
        )
        .await
        .map(|()| "ok".into())
        .unwrap_or_else(|error| error)
    }
    async fn constant_round_trip(space: String) -> String {
        api::subject(
            space,
            "local/s648-probe#subject.item".into(),
            "S648 item".into(),
            "".into(),
            vec![],
        )
        .await
        .map(|_| "ok".into())
        .unwrap_or_else(|error| error)
    }
    async fn read_score(space: String, subject: String) -> String {
        let id = match own() {
            Ok(id) => id,
            Err(error) => return error,
        };
        match api::current(
            space,
            vec![format!("{id}#rating.score")],
            Some(vec![subject]),
        )
        .await
        {
            Ok(rows) if rows.len() == 1 && rows[0].value == [7] => "ok".into(),
            Ok(_) => "missing_score".into(),
            Err(error) => error,
        }
    }
}
export!(Probe);
