//! 同步、初始化并更新当前仓库的 Git 子模块。
//!
//! 每次运行都会从 `.gitmodules` 重新发现子模块，因此新增子模块后命令仍然可用。
//! 诊断日志通过 `tracing` 输出；既可直接运行，也可通过根目录的
//! `cargo update-submodules` 别名运行。

use std::env;
use std::ffi::OsString;
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use tracing::{error, info};
use tracing_subscriber::filter::EnvFilter;

const USAGE: &str = "\
Update the git submodules of the current repository.

Usage:
    update-submodules [OPTIONS] [PATH]...

With no PATH, every submodule configured in .gitmodules is synced, initialized
and updated recursively. Newly added submodules are picked up automatically.

Options:
    --remote        Update to the latest commit of each submodule's tracked
                    remote branch instead of the commit recorded in the superproject
    --jobs <N>      Fetch submodules in parallel with up to N jobs (N >= 1)
    -h, --help      Show this help

Exit status:
    0  all requested submodules were updated (or none are configured)
    1  git failed or the repository could not be determined
    2  invalid arguments
";

#[derive(Debug, Default, PartialEq, Eq)]
struct Options {
    remote: bool,
    jobs: Option<usize>,
    paths: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
enum Invocation {
    Help,
    Run(Options),
}

fn main() -> ExitCode {
    init_tracing();

    let invocation = match parse_args(env::args_os().skip(1)) {
        Ok(invocation) => invocation,
        Err(message) => {
            error!("{message}");
            eprintln!("\n{USAGE}");
            return ExitCode::from(2);
        }
    };

    match invocation {
        Invocation::Help => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        Invocation::Run(options) => match run(options) {
            Ok(()) => ExitCode::SUCCESS,
            Err(message) => {
                error!("{message}");
                ExitCode::FAILURE
            }
        },
    }
}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .with_ansi(std::io::stderr().is_terminal())
        .with_target(false)
        .compact()
        .init();
}

fn parse_args<I>(args: I) -> Result<Invocation, String>
where
    I: IntoIterator<Item = OsString>,
{
    let mut options = Options::default();
    let mut args = args.into_iter();
    let mut positional_only = false;

    while let Some(raw) = args.next() {
        let arg = raw
            .into_string()
            .map_err(|_| "arguments must be valid UTF-8".to_string())?;

        if positional_only {
            options.paths.push(normalize_submodule_path(&arg)?);
            continue;
        }

        match arg.as_str() {
            "-h" | "--help" => return Ok(Invocation::Help),
            "--" => positional_only = true,
            "--remote" => options.remote = true,
            "--jobs" => {
                let value = args
                    .next()
                    .ok_or_else(|| "--jobs requires a value".to_string())?
                    .into_string()
                    .map_err(|_| "--jobs value must be valid UTF-8".to_string())?;
                options.jobs = Some(parse_jobs(&value)?);
            }
            _ if arg.starts_with("--jobs=") => {
                options.jobs = Some(parse_jobs(&arg["--jobs=".len()..])?);
            }
            _ if arg.starts_with('-') => return Err(format!("unknown option: {arg}")),
            _ => options.paths.push(normalize_submodule_path(&arg)?),
        }
    }

    Ok(Invocation::Run(options))
}

fn parse_jobs(value: &str) -> Result<usize, String> {
    match value.parse::<usize>() {
        Ok(jobs) if jobs >= 1 => Ok(jobs),
        _ => Err(format!(
            "invalid --jobs value {value:?}: expected a positive integer"
        )),
    }
}

/// 同时接受用户在 Windows 上习惯的路径写法（`vendor\foo`）和 git 在
/// `.gitmodules` 中保存的斜杠分隔写法（`vendor/foo`）。
fn normalize_submodule_path(raw: &str) -> Result<String, String> {
    let mut path = raw.replace('\\', "/");
    while let Some(stripped) = path.strip_prefix("./") {
        path = stripped.to_string();
    }
    while path.len() > 1 && path.ends_with('/') {
        path.pop();
    }
    if path.is_empty() || path == "." {
        return Err(format!("invalid submodule path: {raw:?}"));
    }
    Ok(path)
}

/// 解析 `git config --file .gitmodules --get-regexp '^submodule\..*\.path$'`
/// 的输出。每行格式为 `submodule.<name>.path <path>`。
fn parse_submodule_paths(output: &str) -> Vec<String> {
    let mut paths = Vec::new();
    for line in output.lines() {
        let line = line.trim_end_matches('\r');
        let Some((key, value)) = line.split_once(' ') else {
            continue;
        };
        if !(key.starts_with("submodule.") && key.ends_with(".path")) {
            continue;
        }
        let value = value.trim();
        if !value.is_empty() && !paths.iter().any(|known| known == value) {
            paths.push(value.to_string());
        }
    }
    paths
}

fn run(options: Options) -> Result<(), String> {
    let root = find_repo_root()?;
    let submodules = list_submodules(&root)?;

    if submodules.is_empty() {
        info!(root = %root.display(), "no git submodules are configured");
        return Ok(());
    }

    if options.paths.is_empty() {
        info!(count = submodules.len(), "found configured submodules");
        for path in &submodules {
            info!(submodule = %path, "configured submodule");
        }
    } else {
        let unknown: Vec<&str> = options
            .paths
            .iter()
            .map(String::as_str)
            .filter(|path| !submodules.iter().any(|known| known == path))
            .collect();
        if !unknown.is_empty() {
            return Err(format!(
                "unknown submodule path(s): {}\nconfigured submodules:\n{}",
                unknown.join(", "),
                submodules
                    .iter()
                    .map(|path| format!("  - {path}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            ));
        }
        info!(count = options.paths.len(), "updating selected submodules");
        for path in &options.paths {
            info!(submodule = %path, "selected submodule");
        }
    }

    run_git(
        &root,
        &[
            OsString::from("submodule"),
            OsString::from("sync"),
            OsString::from("--recursive"),
        ],
    )?;

    let mut update_args: Vec<OsString> = ["submodule", "update", "--init", "--recursive"]
        .into_iter()
        .map(OsString::from)
        .collect();
    if options.remote {
        update_args.push(OsString::from("--remote"));
    }
    if let Some(jobs) = options.jobs {
        update_args.push(OsString::from("--jobs"));
        update_args.push(OsString::from(jobs.to_string()));
    }
    if !options.paths.is_empty() {
        update_args.push(OsString::from("--"));
        update_args.extend(options.paths.iter().map(OsString::from));
    }
    run_git(&root, &update_args)?;

    if options.remote {
        info!(
            "updated to the latest remote commits; review and commit any changed submodule pointers in the superproject"
        );
    } else {
        info!("submodules updated to the commits recorded in the superproject");
    }
    Ok(())
}

fn find_repo_root() -> Result<PathBuf, String> {
    let output = Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .map_err(|error| format!("failed to run `git rev-parse --show-toplevel`: {error}"))?;

    if !output.status.success() {
        return Err(format!(
            "not inside a git repository: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }

    let root = String::from_utf8(output.stdout)
        .map_err(|_| "repository path is not valid UTF-8".to_string())?;
    let root = root.trim();
    if root.is_empty() {
        return Err("git returned an empty repository path".to_string());
    }
    Ok(PathBuf::from(root))
}

fn list_submodules(root: &Path) -> Result<Vec<String>, String> {
    if !root.join(".gitmodules").is_file() {
        return Ok(Vec::new());
    }

    let output = Command::new("git")
        .current_dir(root)
        .args([
            "config",
            "--file",
            ".gitmodules",
            "--get-regexp",
            r"^submodule\..*\.path$",
        ])
        .output()
        .map_err(|error| format!("failed to run git config: {error}"))?;

    if !output.status.success() {
        // 没有匹配项时，`git config --get-regexp` 会以退出码 1 结束且不输出任何内容。
        if output.status.code() == Some(1) && output.stdout.is_empty() {
            return Ok(Vec::new());
        }
        return Err(format!(
            "failed to read .gitmodules: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }

    let stdout = String::from_utf8(output.stdout)
        .map_err(|_| ".gitmodules contains non-UTF-8 data".to_string())?;
    Ok(parse_submodule_paths(&stdout))
}

fn run_git(root: &Path, args: &[OsString]) -> Result<(), String> {
    let printable = std::iter::once("git".to_string())
        .chain(args.iter().map(|arg| arg.to_string_lossy().into_owned()))
        .collect::<Vec<_>>()
        .join(" ");
    info!(command = %printable, "running git");

    let status = Command::new("git")
        .current_dir(root)
        .args(args)
        .status()
        .map_err(|error| format!("failed to run `{printable}`: {error}"))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("`{printable}` failed with {status}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Invocation, String> {
        parse_args(args.iter().map(OsString::from))
    }

    fn run_options(args: &[&str]) -> Options {
        match parse(args).expect("arguments should parse") {
            Invocation::Run(options) => options,
            Invocation::Help => panic!("expected run options, got help"),
        }
    }

    #[test]
    fn defaults_to_updating_every_submodule() {
        assert_eq!(run_options(&[]), Options::default());
    }

    #[test]
    fn accepts_remote_jobs_and_multiple_paths() {
        let options = run_options(&["--remote", "--jobs", "4", "vendor/a", "vendor/b"]);
        assert_eq!(
            options,
            Options {
                remote: true,
                jobs: Some(4),
                paths: vec!["vendor/a".into(), "vendor/b".into()],
            }
        );
    }

    #[test]
    fn accepts_equals_form_for_jobs() {
        assert_eq!(run_options(&["--jobs=8"]).jobs, Some(8));
    }

    #[test]
    fn normalizes_paths_from_other_platforms() {
        let options = run_options(&[r".\vendor\a\", "./vendor/b/"]);
        assert_eq!(options.paths, vec!["vendor/a", "vendor/b"]);
    }

    #[test]
    fn double_dash_treats_following_arguments_as_paths() {
        let options = run_options(&["--", "--odd-path"]);
        assert_eq!(options.paths, vec!["--odd-path"]);
    }

    #[test]
    fn rejects_invalid_jobs_values() {
        for args in [
            vec!["--jobs"],
            vec!["--jobs", "0"],
            vec!["--jobs", "many"],
            vec!["--jobs="],
        ] {
            assert!(parse(&args).is_err(), "expected {args:?} to be rejected");
        }
    }

    #[test]
    fn rejects_unknown_options_and_empty_paths() {
        assert!(parse(&["--force"]).is_err());
        assert!(parse(&[""]).is_err());
        assert!(parse(&["."]).is_err());
    }

    #[test]
    fn help_stops_argument_parsing() {
        assert_eq!(
            parse(&["--help", "--jobs", "bad"]).unwrap(),
            Invocation::Help
        );
        assert_eq!(parse(&["--jobs", "4", "--help"]).unwrap(), Invocation::Help);
        assert_eq!(parse(&["-h"]).unwrap(), Invocation::Help);
    }

    #[test]
    fn parses_every_submodule_path_from_git_config_output() {
        let output = "\
submodule.vendor/a.path vendor/a
submodule.vendor/b.path vendor/b
submodule.other.name value
submodule.vendor/a.path vendor/a
";
        assert_eq!(
            parse_submodule_paths(output),
            vec!["vendor/a".to_string(), "vendor/b".to_string()]
        );
    }

    #[test]
    fn ignores_empty_config_output() {
        assert!(parse_submodule_paths("").is_empty());
    }
}
