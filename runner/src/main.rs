//! Signed-release host for local and publisher identity checks (TECHNICAL 10).
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use watane_host::watane_log::Log;
use watane_host::watane_pkg::{self as pkg, Deps, Mod, RELEASE_KIND, Release};
use watane_host::{
    Answer, Bind, Change, Confirm, FollowedKey, FollowedKeyError, FollowedKeySource, Host,
    IdentitySignAsk, IdentitySignError, IdentitySignResult, IdentitySigner, InstallRequest, Limits,
    Mode, Requester, Source,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IdentityMode {
    Local,
    Shared,
    PerMod,
}

#[derive(Debug, PartialEq, Eq)]
struct Config {
    mode: IdentityMode,
    port: u16,
    home: Option<PathBuf>,
    pick_providers: bool,
    folders: Vec<PathBuf>,
}

const USAGE: &str = "Usage: attitudes-release-runner --identity local|shared|per-mod [--port PORT] [--home DIR] [--pick-providers] MOD_FOLDER...\n\n--port 0 asks the OS for an available port (default). --home keeps the host state and publisher keys across starts. --pick-providers explicitly binds a missing provider to the one supplied mod of its slug.";

fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Config, String> {
    let mut args = args.into_iter();
    let mut mode = None;
    let mut port = 0;
    let mut home = None;
    let mut pick_providers = false;
    let mut folders = Vec::new();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--identity" => {
                mode = Some(match args.next().as_deref() {
                    Some("local") => IdentityMode::Local,
                    Some("shared") => IdentityMode::Shared,
                    Some("per-mod") => IdentityMode::PerMod,
                    _ => return Err("--identity needs local, shared or per-mod".into()),
                });
            }
            "--port" => {
                port = args
                    .next()
                    .ok_or("--port needs a number")?
                    .parse()
                    .map_err(|_| "--port needs a number from 0 to 65535")?;
            }
            "--home" => {
                home = Some(PathBuf::from(
                    args.next().ok_or("--home needs a directory")?,
                ))
            }
            "--pick-providers" => pick_providers = true,
            _ if arg.starts_with('-') => return Err(format!("unknown option: {arg}")),
            _ => folders.push(PathBuf::from(arg)),
        }
    }
    let mode = mode.ok_or("--identity is required")?;
    if folders.is_empty() {
        return Err("at least one built mod folder is required".into());
    }
    Ok(Config {
        mode,
        port,
        home,
        pick_providers,
        folders,
    })
}

struct TestSigner(Log);
impl IdentitySigner for TestSigner {
    fn public_key(&self, _asker: &str) -> Result<String, IdentitySignError> {
        self.0
            .identity()
            .map(|key| key.to_string())
            .ok_or(IdentitySignError::NoIdentity)
    }

    fn sign(
        &self,
        ask: IdentitySignAsk,
        still_granted: Arc<dyn Fn() -> bool + Send + Sync>,
    ) -> Result<IdentitySignResult, IdentitySignError> {
        if !still_granted() {
            return Err(IdentitySignError::NotGranted);
        }
        let key = self.0.identity().ok_or(IdentitySignError::NoIdentity)?;
        let signature = self
            .0
            .sign_mod_message(&ask.asker, &ask.purpose, &ask.bytes, &key)
            .map_err(|_| IdentitySignError::Unavailable)?;
        if !still_granted() {
            return Err(IdentitySignError::NotGranted);
        }
        Ok(IdentitySignResult {
            asker: ask.asker,
            signature,
        })
    }
}

struct EmptyFollowedKeys;
impl FollowedKeySource for EmptyFollowedKeys {
    fn list(&self) -> Result<Vec<FollowedKey>, FollowedKeyError> {
        Ok(vec![])
    }
}

struct Approve {
    signer: Arc<dyn IdentitySigner>,
}
impl Confirm for Approve {
    fn followed_keys(&self) -> Option<Arc<dyn FollowedKeySource>> {
        Some(Arc::new(EmptyFollowedKeys))
    }
    fn identity_signer(&self) -> Option<Arc<dyn IdentitySigner>> {
        Some(Arc::clone(&self.signer))
    }
    fn install(
        &self,
        request: InstallRequest,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Answer> + Send>> {
        Box::pin(async move {
            Answer::Approve {
                digest: request.digest,
                withhold: vec![],
            }
        })
    }
}

async fn run(config: Config) -> Result<(), Box<dyn std::error::Error>> {
    let temp = if config.home.is_none() {
        Some(tempfile::tempdir()?)
    } else {
        None
    };
    let root = config.home.as_deref().unwrap_or_else(|| {
        temp.as_ref()
            .expect("temporary home exists without --home")
            .path()
    });
    std::fs::create_dir_all(root)?;
    let signer: Arc<dyn IdentitySigner> =
        Arc::new(TestSigner(Log::open(&root.join("owner-signing"))?));
    let host = Host::open(
        &root.join("home"),
        Mode::Home {
            app: Some(Arc::new(Approve { signer })),
        },
        Limits::default(),
    )?;
    let mut slugs = Vec::new();
    for folder in &config.folders {
        if !folder.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("mod folder missing: {}", folder.display()),
            )
            .into());
        }
        if !folder.join("logic.wasm").is_file() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!(
                    "mod folder unbuilt: {} (logic.wasm missing)",
                    folder.display()
                ),
            )
            .into());
        }
        slugs.push(Mod::read(folder)?.slug().to_string());
    }
    let mut logs = Vec::new();
    let mut log_indices = Vec::new();
    let mut keys = Vec::new();
    let mut slug_counts = std::collections::BTreeMap::new();
    if config.mode != IdentityMode::Local {
        for slug in &slugs {
            let log_index = if config.mode == IdentityMode::Shared {
                if logs.is_empty() {
                    logs.push(Log::open(&root.join("publisher-shared"))?);
                }
                0
            } else {
                let count = slug_counts.entry(slug.clone()).or_insert(0usize);
                *count += 1;
                let suffix = if *count == 1 {
                    String::new()
                } else {
                    format!("-{count}")
                };
                logs.push(Log::open(&root.join(format!("publisher-{slug}{suffix}")))?);
                logs.len() - 1
            };
            keys.push(
                logs[log_index]
                    .identity()
                    .ok_or_else(|| io::Error::other("temporary publisher has no identity"))?
                    .to_string(),
            );
            log_indices.push(log_index);
        }
    }
    let mut sources = Vec::new();
    let mut stages = Vec::new();
    for (index, folder) in config.folders.iter().enumerate() {
        if config.mode == IdentityMode::Local {
            sources.push(Source::Folder(folder.clone()));
            continue;
        }
        // Publish resolves a null pin to the publishing key, even when the
        // provider is supplied by another publisher.
        let original = pkg::pack(folder, false)?;
        let stage = tempfile::tempdir()?;
        let staged = stage.path().join("package");
        original.unpack(&staged)?;
        let mut deps = Deps::read(&staged)?;
        let nulls: Vec<_> = deps
            .iter()
            .filter(|(_, pin)| pin.is_none())
            .map(|(slug, _)| slug.clone())
            .collect();
        if !nulls.is_empty() {
            let key: pkg::PublisherKey = keys[index].parse()?;
            for slug in nulls {
                deps.set(slug, Some(key.clone()));
            }
            deps.write(&staged)?;
        }
        let package = pkg::pack(&staged, false)?;
        let release = Release::new(&Mod::read(&staged)?, &package)?;
        let entry = logs[log_indices[index]].append(RELEASE_KIND, &release.encode())?;
        sources.push(Source::Release { package, entry });
        stages.push(stage);
    }
    let copied = || {
        sources
            .iter()
            .map(|source| match source {
                Source::Folder(path) => Source::Folder(path.clone()),
                Source::Release { package, entry } => Source::Release {
                    package: package.clone(),
                    entry: entry.clone(),
                },
            })
            .collect()
    };
    let first = host.plan(copied())?;
    let supplied: std::collections::BTreeSet<_> = slugs
        .iter()
        .enumerate()
        .map(|(index, slug)| {
            format!(
                "{}/{}",
                if config.mode == IdentityMode::Local {
                    "local"
                } else {
                    &keys[index]
                },
                slug
            )
        })
        .collect();
    let mut binds = Vec::new();
    if config.pick_providers {
        for missing in first.missing() {
            let candidates: Vec<_> = first
                .entries()
                .iter()
                .filter(|entry| {
                    entry.slug == missing.provider.slug && supplied.contains(&entry.identity)
                })
                .collect();
            if candidates.len() != 1 {
                continue;
            }
            eprintln!(
                "runner: bind {} pin {} to {}",
                missing.needed_by, missing.provider, candidates[0].identity
            );
            binds.push(Bind {
                consumer: missing.needed_by.clone(),
                provider: missing.provider.clone(),
                to: candidates[0].identity.clone(),
            });
        }
    }
    let plan = if binds.is_empty() {
        first
    } else {
        host.plan_with(sources, binds)?
    };
    let changes: std::collections::BTreeMap<_, _> = plan
        .entries()
        .iter()
        .map(|e| {
            (
                e.identity.clone(),
                match e.change {
                    Change::New => "new",
                    Change::Update { .. } => "update",
                    Change::Unchanged => "unchanged",
                },
            )
        })
        .collect();
    let installed = host.install(plan, Requester::App).await?;
    let served = host.serve(config.port, axum::Router::new()).await?;
    let mods: Vec<_> = installed
        .iter()
        .map(|m| {
            serde_json::json!({
                "identity": m.identity,
                "local": m.local.to_string(),
                "url": served.page_url(&m.local),
                "change": changes.get(&m.identity).copied().unwrap_or("unchanged"),
            })
        })
        .collect();
    println!("{}", serde_json::json!({"port": served.port, "mods": mods}));
    std::future::pending::<()>().await;
    served.shutdown().await;
    Ok(())
}

#[tokio::main]
async fn main() {
    if std::env::args()
        .skip(1)
        .any(|arg| arg == "--help" || arg == "-h")
    {
        println!("{USAGE}");
        return;
    }
    let result = match parse_args(std::env::args().skip(1)) {
        Ok(config) => {
            #[cfg(unix)]
            {
                use tokio::signal::unix::{SignalKind, signal};
                let mut term = signal(SignalKind::terminate()).expect("install SIGTERM handler");
                tokio::select! { biased; _ = tokio::signal::ctrl_c() => Ok(()), _ = term.recv() => Ok(()), result = run(config) => result }
            }
            #[cfg(not(unix))]
            {
                tokio::select! { biased; _ = tokio::signal::ctrl_c() => Ok(()), result = run(config) => result }
            }
        }
        Err(error) => Err(io::Error::new(io::ErrorKind::InvalidInput, error).into()),
    };
    if let Err(error) = result {
        eprintln!("runner: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    // F-SAF-1: all three identity modes are explicit so a gate cannot silently test only local.
    fn modes_and_port_parse() {
        for (input, mode) in [
            ("local", IdentityMode::Local),
            ("shared", IdentityMode::Shared),
            ("per-mod", IdentityMode::PerMod),
        ] {
            let config =
                parse_args(["--identity", input, "--port", "47342", "built"].map(str::to_string))
                    .expect("mode");
            assert_eq!(config.mode, mode);
            assert_eq!(config.port, 47342);
            assert_eq!(config.home, None);
            assert!(!config.pick_providers);
            assert_eq!(config.folders, vec![PathBuf::from("built")]);
        }
        let kept = parse_args(
            [
                "--identity",
                "shared",
                "--home",
                "kept",
                "--pick-providers",
                "built",
            ]
            .map(str::to_string),
        )
        .unwrap();
        assert_eq!(kept.home, Some(PathBuf::from("kept")));
        assert!(kept.pick_providers);
        parse_args(["built".into()]).unwrap_err();
        parse_args(["--identity".into(), "unknown".into(), "built".into()]).unwrap_err();
    }
}
