use std::env;
use std::process::{Command, ExitCode};

const FINDER_DOMAIN: &str = "com.apple.finder";
const CREATE_DESKTOP_KEY: &str = "CreateDesktop";

#[derive(Clone, Copy)]
enum Action {
    Show,
    Hide,
    Toggle,
    Status,
    Help,
    Version,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("macicons: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let action = parse_action(env::args().skip(1).collect())?;

    match action {
        Action::Help => {
            print_help();
            Ok(())
        }
        Action::Version => {
            println!("{}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Action::Show => {
            ensure_macos()?;
            set_icons_visible(true)
        }
        Action::Hide => {
            ensure_macos()?;
            set_icons_visible(false)
        }
        Action::Toggle => {
            ensure_macos()?;
            let visible = read_icons_visible()?;
            set_icons_visible(!visible)
        }
        Action::Status => {
            ensure_macos()?;
            let visible = read_icons_visible()?;
            println!("{}", if visible { "shown" } else { "hidden" });
            Ok(())
        }
    }
}

fn parse_action(args: Vec<String>) -> Result<Action, String> {
    if args.is_empty() {
        return Ok(Action::Help);
    }

    if args.len() > 1 {
        return Err(format!(
            "expected 1 argument, got {}. Use `macicons --help`.",
            args.len()
        ));
    }

    match args[0].as_str() {
        "show" | "on" => Ok(Action::Show),
        "hide" | "off" => Ok(Action::Hide),
        "toggle" => Ok(Action::Toggle),
        "status" => Ok(Action::Status),
        "help" | "-h" | "--help" => Ok(Action::Help),
        "version" | "-V" | "--version" => Ok(Action::Version),
        unknown => Err(format!(
            "unknown command `{unknown}`. Use `macicons --help`."
        )),
    }
}

fn ensure_macos() -> Result<(), String> {
    if cfg!(target_os = "macos") {
        Ok(())
    } else {
        Err("this command only supports macOS".to_string())
    }
}

fn set_icons_visible(visible: bool) -> Result<(), String> {
    let bool_arg = if visible { "true" } else { "false" };

    run_command(
        "defaults",
        &[
            "write",
            FINDER_DOMAIN,
            CREATE_DESKTOP_KEY,
            "-bool",
            bool_arg,
        ],
    )?;
    restart_finder()?;

    println!(
        "Desktop icons are now {}.",
        if visible { "shown" } else { "hidden" }
    );
    Ok(())
}

fn read_icons_visible() -> Result<bool, String> {
    let output = Command::new("defaults")
        .args(["read", FINDER_DOMAIN, CREATE_DESKTOP_KEY])
        .output()
        .map_err(|error| format!("failed to run `defaults read`: {error}"))?;

    if output.status.success() {
        let value = String::from_utf8(output.stdout)
            .map_err(|error| format!("`defaults read` output was not UTF-8: {error}"))?;
        return parse_bool(value.trim()).ok_or_else(|| {
            format!(
                "unexpected `CreateDesktop` value `{}` from Finder defaults",
                value.trim()
            )
        });
    }

    let stderr = String::from_utf8_lossy(&output.stderr);
    if stderr.contains("does not exist") {
        // Finder treats an absent CreateDesktop key as "show desktop icons".
        return Ok(true);
    }

    let message = stderr.trim();
    if message.is_empty() {
        Err(format!(
            "`defaults read` failed with status {}",
            output.status
        ))
    } else {
        Err(format!("`defaults read` failed: {message}"))
    }
}

fn parse_bool(raw: &str) -> Option<bool> {
    match raw.to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" => Some(true),
        "0" | "false" | "no" => Some(false),
        _ => None,
    }
}

fn run_command(program: &str, args: &[&str]) -> Result<(), String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|error| format!("failed to run `{program}`: {error}"))?;

    if output.status.success() {
        return Ok(());
    }

    let stderr = String::from_utf8_lossy(&output.stderr);
    let details = stderr.trim();
    if details.is_empty() {
        Err(format!("`{program}` failed with status {}", output.status))
    } else {
        Err(format!("`{program}` failed: {details}"))
    }
}

fn restart_finder() -> Result<(), String> {
    let output = Command::new("killall")
        .arg("Finder")
        .output()
        .map_err(|error| format!("failed to run `killall Finder`: {error}"))?;

    if output.status.success() {
        return Ok(());
    }

    let stderr = String::from_utf8_lossy(&output.stderr);
    if stderr.contains("No matching processes belonging to you were found") {
        eprintln!(
            "macicons: Finder is not running in this session; changes apply when Finder starts."
        );
        return Ok(());
    }

    let details = stderr.trim();
    if details.is_empty() {
        Err(format!(
            "`killall Finder` failed with status {}",
            output.status
        ))
    } else {
        Err(format!("`killall Finder` failed: {details}"))
    }
}

fn print_help() {
    println!(
        "macicons

Manage Finder desktop icon visibility on macOS.

USAGE:
  macicons <COMMAND>

COMMANDS:
  show      Show desktop icons
  hide      Hide desktop icons
  toggle    Toggle desktop icon visibility
  status    Print current icon status (shown|hidden)
  help      Show this help message
  version   Show version
"
    );
}
