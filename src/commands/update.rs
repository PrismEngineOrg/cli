use std::fs;
use std::path::Path;
use std::process::exit;

use crate::exec::{confirm_prompt, run_cmd, run_cmd_output, run_cmd_status};

pub fn cmd_update(args: &[String]) {
    let mut target_version: Option<String> = None;
    let mut list_tags = false;
    let mut auto_yes = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--version" | "-v" | "--tag" if i + 1 < args.len() => {
                target_version = Some(args[i + 1].clone());
                i += 2;
            }
            "--list" | "--tags" => {
                list_tags = true;
                i += 1;
            }
            "-y" | "--yes" => {
                auto_yes = true;
                i += 1;
            }
            other => {
                eprintln!("Unknown option: {}", other);
                eprintln!("Usage: prism update [--version <tag>] [--list] [-y|--yes]");
                exit(1);
            }
        }
    }

    if Path::new(".git").exists() {
        if list_tags {
            println!("Fetching available engine tags...");
            run_cmd("git", &["fetch", "--tags", "--quiet"], None);
            let tags = run_cmd_output("git", &["tag", "--sort=-v:refname"], None)
                .unwrap_or_default();
            if tags.trim().is_empty() {
                println!("No tags found.");
            } else {
                println!("Available engine versions:");
                for tag in tags.lines() {
                    println!("  {}", tag);
                }
            }
            return;
        }

        let status = run_cmd_output("git", &["status", "--porcelain"], None).unwrap_or_default();
        let has_changes = !status.trim().is_empty();
        let mut stashed = false;

        if has_changes {
            println!("Local changes detected in the engine repository:");
            for line in status.lines() {
                println!("  {}", line);
            }
            let proceed = if auto_yes {
                println!("Auto-confirming (-y): preserving local changes and updating...");
                true
            } else {
                confirm_prompt("Preserve local changes, update engine, and re-apply them?")
            };

            if !proceed {
                println!("Update cancelled.");
                return;
            }

            run_cmd(
                "git",
                &["stash", "push", "-u", "-m", "prism-update-preserve"],
                None,
            );
            stashed = true;
        }

        if let Some(ref tag) = target_version {
            println!("Updating engine to version '{}'...", tag);
            run_cmd("git", &["fetch", "--tags"], None);
            run_cmd("git", &["checkout", tag], None);
        } else {
            println!("Updating project repository...");
            run_cmd("git", &["fetch", "--tags"], None);
            run_cmd("git", &["pull", "--ff-only"], None);
        }

        if stashed {
            println!("Re-applying preserved local changes...");
            if !run_cmd_status("git", &["stash", "pop"], None) {
                eprintln!(
                    "Warning: conflicts occurred while re-applying your changes. Your changes are still saved in 'git stash'."
                );
                exit(1);
            }
        }
    } else {
        eprintln!("Warning: not a git repository, skipping engine update.");
    }

    if let Ok(entries) = fs::read_dir("Platforms") {
        for entry in entries.filter_map(|e| e.ok()) {
            let p = entry.path();
            if p.is_dir() && p.join(".git").exists() {
                println!(
                    "Updating platform {}...",
                    entry.file_name().to_string_lossy()
                );
                run_cmd("git", &["pull", "--ff-only"], Some(&p));
            }
        }
    }
}
