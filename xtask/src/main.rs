use std::{env, process::Command};

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        println!("Usage: cargo xtask <task>");
        return Ok(());
    }

    match args[0].as_str() {
        "build" => run("cargo", &["build", "--workspace"]),
        "run" => run("cargo", &["run", "-p", "app"]),
        "test" => run("cargo", &["test", "--workspace"]),
        "fmt" => run("cargo", &["fmt", "--all"]),
        "clippy" => run(
            "cargo",
            &[
                "clippy",
                "--workspace",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ],
        ),
        "clean" => run("cargo", &["clean"]),
        _ => anyhow::bail!("unsupported task"),
    }
}

fn run(command: &str, args: &[&str]) -> anyhow::Result<()> {
    let status = Command::new(command).args(args).status()?;
    if !status.success() {
        anyhow::bail!("command failed: {command} {}", args.join(" "));
    }
    Ok(())
}
