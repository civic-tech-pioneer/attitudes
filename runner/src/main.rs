//! Temporary signed-release host for local and publisher identity checks (TECHNICAL 10).
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use watane_host::watane_log::Log;
use watane_host::watane_pkg::{self as pkg, Mod, RELEASE_KIND, Release};
use watane_host::{Answer, Bind, Confirm, Host, InstallRequest, Limits, Mode, Requester, Source};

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
    folders: Vec<PathBuf>,
}

fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Config, String> {
    let mut args = args.into_iter();
    let mut mode = None;
    let mut port = 0;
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
        folders,
    })
}

struct Approve;
impl Confirm for Approve {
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
    let cwd = std::env::current_dir()?;
    let temp = tempfile::tempdir_in(cwd.parent().unwrap_or(&cwd))?;
    let host = Host::open(
        &temp.path().join("home"),
        Mode::Home {
            app: Some(Arc::new(Approve)),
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
        slugs.push(Mod::read(folder)?.slug().to_string());
    }
    let mut logs = Vec::new();
    let mut log_indices = Vec::new();
    let mut keys = Vec::new();
    if config.mode != IdentityMode::Local {
        for index in 0..config.folders.len() {
            let log_index = if config.mode == IdentityMode::Shared {
                if logs.is_empty() {
                    logs.push(Log::open(&temp.path().join("publisher-shared"))?);
                }
                0
            } else {
                logs.push(Log::open(&temp.path().join(format!("publisher-{index}")))?);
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
    for (index, folder) in config.folders.iter().enumerate() {
        if config.mode == IdentityMode::Local {
            sources.push(Source::Folder(folder.clone()));
            continue;
        }
        // Releases cannot pin a folder-local provider. Rewrite only null pins
        // in a temporary packed copy, to the exact supplied provider key.
        let original = pkg::pack(folder, false)?;
        let staged = temp.path().join(format!("package-{index}"));
        original.unpack(&staged)?;
        let deps_path = staged.join("deps.json");
        if deps_path.is_file() {
            let mut deps: serde_json::Value = serde_json::from_slice(&std::fs::read(&deps_path)?)?;
            let entries = deps.as_object_mut().ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "deps.json must be an object")
            })?;
            for (name, pin) in entries {
                if !pin.is_null() {
                    continue;
                }
                let Some(slug) = name.strip_prefix("mods:") else {
                    continue;
                };
                let candidates: Vec<_> = slugs
                    .iter()
                    .enumerate()
                    .filter(|(_, supplied)| supplied.as_str() == slug)
                    .map(|(candidate, _)| candidate)
                    .collect();
                if candidates.len() != 1 {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        format!(
                            "{} needs local/{slug}; supply exactly one matching provider",
                            slugs[index]
                        ),
                    )
                    .into());
                }
                *pin = serde_json::Value::String(keys[candidates[0]].clone());
            }
            std::fs::write(&deps_path, serde_json::to_vec(&deps)?)?;
        }
        let package = pkg::pack(&staged, false)?;
        let release = Release::new(&Mod::read(&staged)?, &package)?;
        let entry = logs[log_indices[index]].append(RELEASE_KIND, &release.encode())?;
        sources.push(Source::Release { package, entry });
    }
    // A built mod may pin `local/<provider>` in deps.json. A test install can
    // bind that import to the one supplied released provider of the same slug.
    // Refuse ambiguous candidates instead of guessing across publishers.
    let copied = sources
        .iter()
        .map(|source| match source {
            Source::Folder(path) => Source::Folder(path.clone()),
            Source::Release { package, entry } => Source::Release {
                package: package.clone(),
                entry: entry.clone(),
            },
        })
        .collect();
    let first = host.plan(copied)?;
    let mut binds = Vec::new();
    for missing in first.missing() {
        let candidates: Vec<_> = first
            .entries()
            .iter()
            .filter(|entry| entry.slug == missing.provider.slug)
            .collect();
        if missing.provider.publisher.is_some() || candidates.len() != 1 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "{} needs {}; supply exactly one matching provider",
                    missing.needed_by, missing.provider
                ),
            )
            .into());
        }
        binds.push(Bind {
            consumer: missing.needed_by.clone(),
            provider: missing.provider.clone(),
            to: candidates[0].identity.clone(),
        });
    }
    let plan = if binds.is_empty() {
        first
    } else {
        host.plan_with(sources, binds)?
    };
    let installed = host.install(plan, Requester::App).await?;
    let served = host.serve(config.port, axum::Router::new()).await?;
    let mods: Vec<_> = installed
        .iter()
        .map(|m| {
            serde_json::json!({
                "identity": m.identity,
                "local": m.local.to_string(),
                "url": served.page_url(&m.local),
            })
        })
        .collect();
    println!("{}", serde_json::json!({"port": served.port, "mods": mods}));
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut term = signal(SignalKind::terminate())?;
        tokio::select! { _ = tokio::signal::ctrl_c() => {}, _ = term.recv() => {} }
    }
    #[cfg(not(unix))]
    tokio::signal::ctrl_c().await?;
    served.shutdown().await;
    drop(host);
    drop(temp);
    Ok(())
}

#[tokio::main]
async fn main() {
    let result = match parse_args(std::env::args().skip(1)) {
        Ok(config) => run(config).await,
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
            assert_eq!(config.folders, vec![PathBuf::from("built")]);
        }
        parse_args(["built".into()]).unwrap_err();
        parse_args(["--identity".into(), "unknown".into(), "built".into()]).unwrap_err();
    }
}
