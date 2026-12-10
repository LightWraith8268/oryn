//! `oryn-rebrand <command>` — import-time rebranding for the Oryn suite.

use oryn_rebrand::{apply, licenses, plan, rules, scan};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "\
usage: oryn-rebrand <command> [options]

commands:
  plan      --manifest <m> --root <dir>   list what would change, change nothing
  apply     --manifest <m> --root <dir>   execute the plan
  scan      --manifest <m> --root <dir>   fail if any forbidden mark survives
  licenses  --root <dir>                  fail if the outbound license layer is incomplete
";

fn arg(args: &[String], flag: &str, default: &str) -> String {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .cloned()
        .unwrap_or_else(|| default.to_string())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first().cloned() else {
        eprint!("{USAGE}");
        return ExitCode::FAILURE;
    };
    let root = PathBuf::from(arg(&args, "--root", "."));
    let manifest = PathBuf::from(arg(&args, "--manifest", "manifests/oryn-deck.toml"));

    match cmd.as_str() {
        "licenses" => match licenses::check_licenses(&root) {
            Ok(()) => {
                println!("licenses: ok");
                ExitCode::SUCCESS
            }
            Err(errors) => {
                for e in &errors {
                    eprintln!("licenses: {e}");
                }
                ExitCode::FAILURE
            }
        },
        "plan" | "apply" | "scan" => run(&cmd, &root, &manifest),
        other => {
            eprintln!("unknown command: {other}\n");
            eprint!("{USAGE}");
            ExitCode::FAILURE
        }
    }
}

fn run(cmd: &str, root: &Path, manifest: &Path) -> ExitCode {
    let (rules_set, globs) = match rules::load_manifest(manifest) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let entries = match apply::read_tree(root) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("cannot read {}: {e}", root.display());
            return ExitCode::FAILURE;
        }
    };

    match cmd {
        "scan" => {
            let findings = {
                // Provenance we must keep, plus formats we are allowed to read.
                let mut allowed = rules_set.protected.clone();
                allowed.extend(rules_set.scan_allow.iter().cloned());
                scan::scan_residual(&entries, &rules_set.forbidden, &allowed, &rules_set.ours)
            };
            if findings.is_empty() {
                println!("scan: clean, {} files checked", entries.len());
                return ExitCode::SUCCESS;
            }
            for f in &findings {
                println!("{f}");
            }
            eprintln!("scan: {} residual marks", findings.len());
            ExitCode::FAILURE
        }
        _ => {
            let p = plan::build_plan(&entries, &rules_set, &globs);
            println!(
                "{} files: {} renames, {} edits, {} deletions",
                entries.len(),
                p.renames.len(),
                p.edits.len(),
                p.deletions.len()
            );
            if cmd == "plan" {
                for (from, to) in &p.renames {
                    println!("rename {} -> {}", plan::norm(from), plan::norm(to));
                }
                for d in &p.deletions {
                    println!("delete {}", plan::norm(d));
                }
                return ExitCode::SUCCESS;
            }
            // One run per import. A second run has nothing left to rename but
            // still honours `delete_globs`, and by then those paths hold our
            // files rather than upstream's, so it deletes the agent rules and
            // the CI workflow. Refuse instead.
            let mut allowed = rules_set.protected.clone();
            allowed.extend(rules_set.scan_allow.iter().cloned());
            if !plan::looks_unrebranded(&entries, &rules_set.forbidden, &allowed, &rules_set.ours) {
                eprintln!(
                    "apply: this tree has already been rebranded (no forbidden mark outside the manifest's `ours` globs).\n\
                     Running apply again would delete the files `delete_globs` names, which are now ours.\n\
                     Use `scan` to check the tree, or apply to a fresh import."
                );
                return ExitCode::FAILURE;
            }
            match apply::apply_plan(root, &p, &rules_set) {
                Ok(()) => {
                    println!("apply: done");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("apply failed: {e}");
                    ExitCode::FAILURE
                }
            }
        }
    }
}
