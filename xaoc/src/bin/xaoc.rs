use anyhow::{bail, Context, Result};
use clap::{Args, Parser, Subcommand};
use std::os::unix::process::CommandExt;
use std::process::Command;
use xaoc::{auth, puzzle, runner, Day, Part};

#[derive(Parser, Debug)]
struct Cli {
    #[arg(long)]
    path: Option<String>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Fetch puzzle and input, create the solution file. Day defaults to the one after the
    /// latest solution; waits for unlock.
    Prepare {
        day: Option<u16>,
    },
    /// `cargo run` a solution; day defaults to the latest.
    Run {
        day: Option<u16>,
        #[arg(short, long)]
        release: bool,
        /// Passed to the solution, e.g. `-- --p2`.
        #[arg(last = true)]
        args: Vec<String>,
    },
    /// `cargo watch` a solution; day defaults to the latest.
    Watch {
        day: Option<u16>,
        #[arg(short, long)]
        release: bool,
        #[arg(last = true)]
        args: Vec<String>,
    },
    /// Puzzle text, input path and solved status; day defaults to the latest.
    Show {
        day: Option<u16>,
    },
    /// Run all solutions for the year.
    All {
        #[arg(long)]
        debug: bool,
    },
    Auth(Auth),
    /// Without arguments, submit the latest run's result for the first unsolved part.
    Submit {
        #[arg(requires_all = ["part", "answer"])]
        day: Option<u16>,
        part: Option<u16>,
        answer: Option<String>,
    },
    Map {
        answer: String,
    },
    Unmap,
    FixDeps,
    SyncAnswers {
        #[arg(long)]
        force: bool,
    },
}

#[derive(Args, Debug)]
struct Auth {
    #[command(subcommand)]
    command: AuthCommands,
}

#[derive(Subcommand, Debug)]
enum AuthCommands {
    #[clap(aliases = &["list", "ls"])]
    Show,
    #[clap(aliases = &["a"])]
    Add { token: String },
    #[clap(aliases = &["rm", "r", "delete", "del"])]
    Remove { idx: usize },
    #[clap(aliases = &["sw"])]
    Switch { idx: usize },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    if let Some(path) = cli.path {
        std::env::set_current_dir(path)?;
    }

    match cli.command {
        Commands::Prepare { day } => {
            let (year, dir, day) = runner::prepare_day(day)?;
            runner::wait_for_unlock(year, day)?;
            let _g = xaoc::lock()?;
            runner::prepare(year, &dir, day)?;
        }
        Commands::Run { day, release, args } => cargo_bin(day, release, false, args)?,
        Commands::Watch { day, release, args } => cargo_bin(day, release, true, args)?,
        Commands::All { debug } => runner::run_all(debug)?,
        command => {
            let _g = xaoc::lock()?;
            locked(command)?;
        }
    }
    Ok(())
}

fn locked(command: Commands) -> Result<()> {
    match command {
        Commands::Auth(auth) => match auth.command {
            AuthCommands::Show => auth::show()?,
            AuthCommands::Add { token } => {
                auth::add(token)?;
                auth::show()?;
            }
            AuthCommands::Remove { idx } => {
                auth::remove(idx)?;
                auth::show()?;
            }
            AuthCommands::Switch { idx } => {
                auth::switch(idx)?;
                auth::show()?;
            }
        },
        Commands::Submit {
            day: Some(day),
            part: Some(part),
            answer: Some(answer),
        } => {
            let (year, _) = runner::crate_dir()?;
            puzzle::submit(year, Day(day), Part::new(part)?, &answer)?;
        }
        Commands::Submit { .. } => puzzle::submit_last()?,
        Commands::Show { day } => {
            let (year, dir) = runner::crate_dir()?;
            let day = match day {
                Some(day) => Day(day),
                None => runner::latest_day(&dir, year)?.context("no solutions yet")?,
            };
            puzzle::show(year, day)?;
        }
        Commands::Map { answer } => puzzle::map(&answer)?,
        Commands::Unmap => puzzle::unmap()?,
        Commands::FixDeps => fix_deps()?,
        Commands::SyncAnswers { force } => runner::sync_answers(force)?,
        Commands::Prepare { .. }
        | Commands::Run { .. }
        | Commands::Watch { .. }
        | Commands::All { .. } => {
            unreachable!()
        }
    }
    Ok(())
}

/// Replaces this process with `cargo run`/`cargo watch` for a solution binary.
fn cargo_bin(day: Option<u16>, release: bool, watch: bool, args: Vec<String>) -> Result<()> {
    let (year, dir) = runner::crate_dir()?;
    let day = match day {
        Some(day) => Day(day),
        None => runner::latest_day(&dir, year)?.context("no solutions yet")?,
    };
    let mut run = vec!["run".to_string(), "--bin".into(), format!("{year}_{day}")];
    if release {
        run.push("--release".into());
    }
    if !args.is_empty() {
        run.push("--".into());
        run.extend(args);
    }
    let mut cmd = Command::new("cargo");
    cmd.current_dir(&dir);
    if watch {
        // `cargo watch -x` splits on whitespace; go through the shell to keep args intact.
        let quoted = run.iter().map(|a| {
            let plain = a
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_./=".contains(c));
            if plain {
                a.clone()
            } else {
                format!("'{}'", a.replace('\'', r"'\''"))
            }
        });
        let shell = format!("cargo {}", quoted.collect::<Vec<_>>().join(" "));
        cmd.args(["watch", "-s", &shell]);
    } else {
        cmd.args(run);
    }
    Err(cmd.exec()).context("exec cargo")
}

fn check_dir() -> Result<()> {
    let base = std::env::current_dir()?;
    if !base.ends_with("projects/aoc") {
        bail!("run me in ~/projects/aoc");
    }
    Ok(())
}

fn fix_deps() -> Result<()> {
    check_dir()?;
    let paths = glob::glob("aoc20??/Cargo.toml")?.collect::<Result<Vec<_>, _>>()?;
    let mut deps = toml::value::Table::new();
    for path in &paths {
        let cargo = std::fs::read_to_string(path)?;
        let cargo: toml::Value = toml::from_str(&cargo)?;
        deps.extend(
            cargo
                .get("dependencies")
                .unwrap()
                .as_table()
                .unwrap()
                .clone(),
        );
    }
    for path in paths {
        let cargo = std::fs::read_to_string(&path)?;
        let mut cargo: toml::Value = toml::from_str(&cargo)?;
        cargo
            .as_table_mut()
            .unwrap()
            .insert("dependencies".to_owned(), toml::Value::Table(deps.clone()));
        std::fs::write(path, toml::to_string(&cargo)?)?;
    }
    Ok(())
}
