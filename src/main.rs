mod install;

use std::io::{self, BufRead, IsTerminal, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use install::{AppState, Frontend};

const USAGE: &str = "Larust Starter Kit: authentication scaffolding for Laravel for Rust

Usage: larust-starter-kit install [APP_DIR] [--frontend <react|vue|svelte>] [--force]

Arguments:
  APP_DIR                  The application to install into [default: current directory]

Options:
      --frontend <NAME>    The pages to install: react, vue, or svelte
                           [default: detected from package.json]
  -f, --force              Install without asking, even into an existing or already
                           installed application (changed files are backed up first)
  -h, --help               Print this help
  -V, --version            Print the version";

struct Args {
    app: PathBuf,
    frontend: Option<Frontend>,
    force: bool,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }

    if args.iter().any(|arg| arg == "-V" || arg == "--version") {
        println!("larust-starter-kit {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    match parse(&args).and_then(|args| run(&args)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn parse(args: &[String]) -> Result<Args, String> {
    let Some((command, rest)) = args.split_first() else {
        return Err(format!("missing command\n\n{USAGE}"));
    };

    if command != "install" {
        return Err(format!("unknown command `{command}`\n\n{USAGE}"));
    }

    let mut force = false;
    let mut frontend = None;
    let mut app = None;
    let mut rest = rest.iter();

    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "-f" | "--force" => force = true,
            "--frontend" => {
                let name = rest
                    .next()
                    .ok_or("--frontend needs a value: react, vue, or svelte")?;
                frontend = Some(Frontend::parse(name).ok_or_else(|| {
                    format!("unknown frontend `{name}`. Choose react, vue, or svelte.")
                })?);
            }
            flag if flag.starts_with('-') => {
                return Err(format!("unknown option `{flag}`\n\n{USAGE}"));
            }
            path if app.is_none() => app = Some(PathBuf::from(path)),
            extra => return Err(format!("unexpected argument `{extra}`\n\n{USAGE}")),
        }
    }

    Ok(Args {
        app: app.unwrap_or_else(|| PathBuf::from(".")),
        frontend,
        force,
    })
}

fn run(args: &Args) -> Result<(), String> {
    let plan = install::plan(&args.app, args.frontend)?;

    for warning in &plan.warnings {
        println!("warning: {warning}");
    }

    match plan.state {
        AppState::Fresh => println!(
            "Fresh Laravel for Rust application detected ({}).",
            plan.frontend.label()
        ),
        AppState::AlreadyInstalled if !args.force => {
            return Err(
                "The starter kit is already installed in this application. Pass --force to reinstall it."
                    .to_owned(),
            );
        }
        AppState::AlreadyInstalled => {
            println!("Reinstalling the starter kit ({}).", plan.frontend.label())
        }
        AppState::Existing => {
            describe_existing(&plan);

            if !args.force && !confirm()? {
                return Err(
                    "Installation cancelled. Nothing was changed. Pass --force to install anyway."
                        .to_owned(),
                );
            }
        }
    }

    let report = install::apply(&args.app, &plan)?;

    if let Some(backup) = &report.backup {
        println!(
            "Backed up {} changed file(s) to {}",
            plan.conflicts.len(),
            backup.display()
        );
    }

    for path in &report.written {
        println!("  wrote   {path}");
    }

    for path in &report.updated {
        println!("  updated {path}");
    }

    println!(
        "\nThe starter kit is installed. Next:\n\n  cargo run -- migrate\n  npm run dev\n\n\
         Keep SESSION_DRIVER=database in .env so the Devices page can list browser sessions."
    );

    Ok(())
}

fn describe_existing(plan: &install::Plan) {
    println!(
        "warning: This doesn't look like a fresh Laravel for Rust application ({} frontend).",
        plan.frontend.label()
    );

    if !plan.conflicts.is_empty() {
        println!("\nThese files have your own changes and will be overwritten:");
        for path in &plan.conflicts {
            println!("  {path}");
        }
        println!(
            "\nThey'll be backed up to .starter-kit-backup/ first, so you can merge your changes back."
        );
    }

    if !plan.extra_migrations.is_empty() {
        println!("\nThe application has migrations of its own:");
        for name in &plan.extra_migrations {
            println!("  {name}");
        }
        println!(
            "\nThe kit replaces the User model, so add any users columns those migrations create back to src/models/user.rs."
        );
    }

    println!();
}

fn confirm() -> Result<bool, String> {
    if !io::stdin().is_terminal() {
        println!("Not running in an interactive terminal, so not continuing without --force.");
        return Ok(false);
    }

    print!("Continue? [y/N] ");
    io::stdout().flush().map_err(|e| e.to_string())?;

    let mut answer = String::new();
    io::stdin()
        .lock()
        .read_line(&mut answer)
        .map_err(|e| e.to_string())?;

    Ok(matches!(answer.trim().to_lowercase().as_str(), "y" | "yes"))
}
