use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use encoding_rs::GBK;
use jx_pak::{file_name_to_id, read_first, read_package_list};

const DEFAULT_PATH: &str = r"\settings\武器物理攻击对照表.txt";
const USAGE: &str = "\
usage: pak-unpack [--root <GAME>] [--list <package.ini>] [--out <FILE>] [\\virtual\\path]

Options:
  --root <PATH>  game client root (or env JX_GAME_ROOT)
  --list <FILE>  package list file (default: auto-detected under --root)
  --out <FILE>   output file (also accepted as --out=<FILE>)
  -h, --help     show this help
Forms --root=<PATH>, --list=<FILE>, --out=<FILE> are also accepted.";

#[derive(Debug, PartialEq)]
struct Args {
    root: Option<PathBuf>,
    list: Option<PathBuf>,
    out: Option<PathBuf>,
    virtual_path: String,
    help: bool,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(1)
        }
    }
}

fn parse_args(args: &[String]) -> Result<Args, String> {
    let mut parsed = Args {
        root: None,
        list: None,
        out: None,
        virtual_path: DEFAULT_PATH.to_string(),
        help: false,
    };
    let mut i = 0;
    while let Some(arg) = args.get(i) {
        match arg.as_str() {
            "--root" => {
                i += 1;
                let value = args
                    .get(i)
                    .ok_or_else(|| format!("--root needs a directory\n{USAGE}"))?;
                if value.starts_with('-') {
                    return Err(format!("--root needs a directory\n{USAGE}"));
                }
                parsed.root = Some(PathBuf::from(value));
            }
            "--list" => {
                i += 1;
                let value = args
                    .get(i)
                    .ok_or_else(|| format!("--list needs a file\n{USAGE}"))?;
                if value.starts_with('-') {
                    return Err(format!("--list needs a file\n{USAGE}"));
                }
                if value.trim().is_empty() {
                    return Err(format!("--list needs a file\n{USAGE}"));
                }
                parsed.list = Some(PathBuf::from(value));
            }
            "--out" => {
                i += 1;
                let value = args
                    .get(i)
                    .ok_or_else(|| format!("--out needs a file\n{USAGE}"))?;
                if value.starts_with('-') {
                    return Err(format!("--out needs a file\n{USAGE}"));
                }
                if value.trim().is_empty() {
                    return Err(format!("--out needs a file\n{USAGE}"));
                }
                parsed.out = Some(PathBuf::from(value));
            }
            "--help" | "-h" => {
                parsed.help = true;
                break;
            }
            _ if arg.starts_with("--root=") => {
                let value = &arg["--root=".len()..];
                if value.is_empty() {
                    return Err(format!("--root needs a directory\n{USAGE}"));
                }
                parsed.root = Some(PathBuf::from(value));
            }
            _ if arg.starts_with("--list=") => {
                let value = &arg["--list=".len()..];
                if value.is_empty() {
                    return Err(format!("--list needs a file\n{USAGE}"));
                }
                parsed.list = Some(PathBuf::from(value));
            }
            _ if arg.starts_with("--out=") => {
                let value = &arg["--out=".len()..];
                if value.is_empty() {
                    return Err(format!("--out needs a file\n{USAGE}"));
                }
                parsed.out = Some(PathBuf::from(value));
            }
            other if other.starts_with('-') => return Err(format!("unknown flag {other}")),
            other => parsed.virtual_path = other.to_string(),
        }
        i += 1;
    }
    Ok(parsed)
}

fn resolve_root(cli_root: Option<PathBuf>, env_root: Option<String>) -> Result<PathBuf, String> {
    if let Some(root) = cli_root {
        if root.to_string_lossy().trim().is_empty() {
            return Err(format!("--root needs a directory\n{USAGE}"));
        }
        return Ok(root);
    }
    if let Some(env_root) = env_root.filter(|v| !v.trim().is_empty()) {
        return Ok(PathBuf::from(env_root.trim()));
    }
    Err(format!(
        "no game root: pass --root <PATH> or set JX_GAME_ROOT\n{USAGE}"
    ))
}

fn run() -> Result<(), String> {
    let raw_args: Vec<String> = env::args().skip(1).collect();
    let args = parse_args(&raw_args)?;
    if args.help {
        println!("{USAGE}");
        return Ok(());
    }
    let root = resolve_root(args.root, env::var("JX_GAME_ROOT").ok())?;

    let list_path = match args.list {
        Some(path) => path,
        None => default_list(&root)?,
    };
    let packages = read_package_list(&root, &list_path)?;
    let gbk = encode_virtual_path(&args.virtual_path)?;
    let id = file_name_to_id(&gbk);
    let (pak_path, bytes) = read_first(&packages, id)?;

    eprintln!(
        "list: {}\npak: {}\nid: {id:#x}\nbytes: {}",
        packages.source.display(),
        pak_path.display(),
        bytes.len()
    );

    let out_path = args.out.unwrap_or_else(|| default_out(&args.virtual_path));
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(&out_path, &bytes).map_err(|e| format!("write {}: {e}", out_path.display()))?;
    eprintln!("wrote: {}", out_path.display());

    let (text, _, had_errors) = GBK.decode(&bytes);
    if had_errors {
        println!("{}", String::from_utf8_lossy(&bytes));
    } else {
        print!("{text}");
        if !text.ends_with('\n') {
            println!();
        }
    }
    Ok(())
}

fn default_list(root: &Path) -> Result<PathBuf, String> {
    let config = root.join("config.ini");
    if config.is_file() {
        let text = fs::read_to_string(&config).map_err(|e| e.to_string())?;
        if text.to_ascii_lowercase().contains("[package]") {
            return Ok(config);
        }
    }
    for name in ["packagexp.ini", "package.ini"] {
        let path = root.join(name);
        if path.is_file() {
            return Ok(path);
        }
    }
    Err(format!(
        "no [Package] list under {} (looked for config.ini, packagexp.ini, package.ini)",
        root.display()
    ))
}

fn encode_virtual_path(path: &str) -> Result<Vec<u8>, String> {
    let mut normalized = path.replace('/', "\\");
    if !normalized.starts_with('\\') {
        normalized.insert(0, '\\');
    }
    let (encoded, _, had_errors) = GBK.encode(&normalized);
    if had_errors {
        return Err(format!("path is not GBK-encodable: {path}"));
    }
    Ok(encoded.into_owned())
}

fn default_out(virtual_path: &str) -> PathBuf {
    let name = virtual_path
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or("unpacked.bin");
    PathBuf::from("out").join(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|v| v.to_string()).collect()
    }

    #[test]
    fn root_separated_and_virtual_path() {
        let parsed = parse_args(&args(&["--root", "/game", r"\settings\test.txt"])).unwrap();
        assert_eq!(parsed.root, Some(PathBuf::from("/game")));
        assert_eq!(parsed.virtual_path, r"\settings\test.txt");
    }

    #[test]
    fn equals_forms() {
        let parsed = parse_args(&args(&[
            "--root=/game",
            "--list=/list.ini",
            "--out=/out.bin",
            r"\settings\test.txt",
        ]))
        .unwrap();
        assert_eq!(parsed.root, Some(PathBuf::from("/game")));
        assert_eq!(parsed.list, Some(PathBuf::from("/list.ini")));
        assert_eq!(parsed.out, Some(PathBuf::from("/out.bin")));
        assert_eq!(parsed.virtual_path, r"\settings\test.txt");
    }

    #[test]
    fn resolve_root_whitespace_env_ignored() {
        assert!(resolve_root(None, Some("   ".to_string())).is_err());
    }

    #[test]
    fn resolve_root_cli_wins_over_env() {
        let root = resolve_root(
            Some(PathBuf::from("/cli")),
            Some("/env".to_string()),
        )
        .unwrap();
        assert_eq!(root, PathBuf::from("/cli"));
    }

    #[test]
    fn resolve_root_env_fallback_is_trimmed() {
        let root = resolve_root(None, Some("  /env  ".to_string())).unwrap();
        assert_eq!(root, PathBuf::from("/env"));
    }

    #[test]
    fn separated_value_starting_with_dash_errors() {
        assert!(parse_args(&args(&["--root", "--out", "x"])).is_err());
        assert!(parse_args(&args(&["--out", "--root", "/x"])).is_err());
    }

    #[test]
    fn separated_empty_root_resolve_errors() {
        let parsed = parse_args(&args(&["--root", "", r"\settings\x.txt"])).unwrap();
        assert!(resolve_root(parsed.root, None).is_err());
        let parsed = parse_args(&args(&["--root", "   ", r"\settings\x.txt"])).unwrap();
        assert!(resolve_root(parsed.root, None).is_err());
    }

    #[test]
    fn empty_equals_root_errors() {
        assert!(parse_args(&args(&["--root="])).is_err());
    }

    #[test]
    fn help_in_middle_sets_help() {
        let parsed = parse_args(&args(&["--root", "/x", "--help", r"\settings\a.txt"])).unwrap();
        assert!(parsed.help);
        assert_eq!(parsed.root, Some(PathBuf::from("/x")));
    }

    #[test]
    fn separated_empty_list_and_out_error() {
        assert!(parse_args(&args(&["--list", ""])).is_err());
        assert!(parse_args(&args(&["--out", "   "])).is_err());
    }
}
