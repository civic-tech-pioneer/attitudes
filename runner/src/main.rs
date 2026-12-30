//! Temporary signed-release host for local and publisher identity checks (TECHNICAL 10).
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use watane_host::watane_log::Log;
use watane_host::watane_pkg::{self as pkg, Mod, RELEASE_KIND, Release};
use watane_host::{Answer, Confirm, Host, InstallRequest, Limits, Mode, Requester, Source};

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
    let temp = tempfile::tempdir_in(std::env::current_dir()?)?;
    let host = Host::open(
        &temp.path().join("home"),
        Mode::Home {
            app: Some(Arc::new(Approve)),
        },
        Limits::default(),
    )?;
    let mut sources = Vec::new();
    let mut logs = Vec::new();
    for (index, folder) in config.folders.iter().enumerate() {
        if !folder.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("mod folder missing: {}", folder.display()),
            )
            .into());
        }
        if config.mode == IdentityMode::Local {
            sources.push(Source::Folder(folder.clone()));
            continue;
        }
        let log_index = if config.mode == IdentityMode::Shared {
            if logs.is_empty() {
                logs.push(Log::open(&temp.path().join("publisher-shared"))?);
            }
            0
        } else {
            logs.push(Log::open(&temp.path().join(format!("publisher-{index}")))?);
            logs.len() - 1
        };
        let log = &logs[log_index];
        let package = pkg::pack(folder, false)?;
        let release = Release::new(&Mod::read(folder)?, &package)?;
        let entry = log.append(RELEASE_KIND, &release.encode())?;
        sources.push(Source::Release { package, entry });
    }
    let plan = host.plan(sources)?;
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
    let result = parse_args(std::env::args().skip(1))
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))
        .map_err(Into::into)
        .and_then(|config| Ok(config));
    let result: Result<Config, Box<dyn std::error::Error>> = result;
    let result = match result {
        Ok(config) => run(config).await,
        Err(error) => Err(error),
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
        assert!(parse_args(["built".into()]).is_err());
        assert!(parse_args(["--identity".into(), "unknown".into(), "built".into()]).is_err());
    }
}
