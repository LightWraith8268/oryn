//! `cargo xtask scripts`: every shell, Python and PowerShell script in the tree must parse.
//!
//! Neither language is compiled, so a script that cannot even be read is found by whoever runs
//! it — on macOS, in a release, long after the change that broke it. Two were broken by the
//! import and nothing noticed: the rebrand replaced a product name with one that has a space in
//! it, which turned a Python keyword argument into a syntax error, split a shell `for` list and
//! two `[[ ]]` comparisons apart, and put a space inside a .NET type name in the Windows
//! packaging script. Three release pipelines, none of them compiled. Parsing is cheap and
//! catches the whole class.
//!
//! This checks that a script parses, not that it is correct. `bash -n`, `py_compile` and
//! PowerShell's own parser read the file and build it; they run nothing in it.
//!
//! It also checks where the scripts point. A shell script that reaches into the repository
//! writes `$ROOT/<path>`, and nothing compiles that string either: when the applications moved
//! below `deck/`, `$ROOT/apps/oryn-deck-web` kept parsing perfectly and named a directory that
//! no longer existed. Every such path must exist, except the build outputs under `dist/` and
//! `target/`, which are made by the very scripts that name them.
//!
//! PowerShell is checked only where `pwsh` is installed. It is the one interpreter here that is
//! not already required to build or test, and the Windows packaging scripts it covers are run on
//! Windows, where it is present. A missing `bash` or Python is an error, because both are needed
//! anyway.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Directories with nothing of ours in them.
const SKIP: &[&str] = &["target", ".git", "node_modules", "__pycache__", "dist"];

pub fn run(root: &Path) -> Result<(), String> {
    let mut shell = Vec::new();
    let mut python = Vec::new();
    let mut powershell = Vec::new();
    collect(root, &mut shell, &mut python, &mut powershell)?;
    if shell.is_empty() && python.is_empty() {
        return Err("no scripts found to check; the walk is looking in the wrong place".into());
    }

    let mut broken = Vec::new();
    for path in &shell {
        if let Some(output) = parse_failure("bash", &["-n"], path)? {
            broken.push(output);
        }
    }
    for path in &python {
        if let Some(output) =
            parse_failure("python3", &["-m", "py_compile"], path).or_else(|_| parse_failure("python", &["-m", "py_compile"], path))?
        {
            broken.push(output);
        }
    }
    let mut powershell_checked = 0;
    if powershell_available() {
        for path in &powershell {
            if let Some(output) = powershell_parse_failure(path)? {
                broken.push(output);
            }
        }
        powershell_checked = powershell.len();
    } else {
        println!("scripts: pwsh is not installed; {} PowerShell file(s) went unchecked", powershell.len());
    }

    // py_compile leaves its build beside the source.
    let _ = remove_pycache(root);

    if !broken.is_empty() {
        return Err(format!("{} script(s) do not parse:\n{}", broken.len(), broken.join("\n")));
    }

    let dangling = dangling_root_paths(root, &shell)?;
    if !dangling.is_empty() {
        return Err(format!("{} path(s) named by a script do not exist:\n{}", dangling.len(), dangling.join("\n")));
    }

    println!("scripts: {} shell, {} Python and {powershell_checked} PowerShell files parse", shell.len(), python.len());
    Ok(())
}

/// Build outputs: a script names them in order to create them, so their absence is normal.
const BUILD_OUTPUTS: &[&str] = &["dist", "target"];

/// Every `$ROOT/<path>` a shell script names, that does not exist and is not a build output.
fn dangling_root_paths(root: &Path, shell: &[PathBuf]) -> Result<Vec<String>, String> {
    let mut dangling = Vec::new();
    for script in shell {
        let text = std::fs::read_to_string(script).map_err(|e| format!("could not read {}: {e}", script.display()))?;
        for (number, line) in text.lines().enumerate() {
            for named in root_paths_in(line) {
                if BUILD_OUTPUTS.iter().any(|o| named == *o || named.starts_with(&format!("{o}/"))) {
                    continue;
                }
                if !root.join(&named).exists() {
                    dangling.push(format!("  {}:{}: $ROOT/{named}", script.display(), number + 1));
                }
            }
        }
    }
    Ok(dangling)
}

/// The paths a line reaches for, written `$ROOT/<path>`. A trailing slash and a shell variable
/// after the path both end the literal part, which is all that can be checked.
fn root_paths_in(line: &str) -> Vec<String> {
    line.match_indices("$ROOT/")
        .map(|(at, marker)| {
            let rest = &line[at + marker.len()..];
            let end = rest.find(|c: char| !(c.is_ascii_alphanumeric() || "._-/".contains(c))).unwrap_or(rest.len());
            rest[..end].trim_end_matches('/').to_owned()
        })
        .filter(|p| !p.is_empty())
        .collect()
}

/// `None` when `path` parses; the interpreter's complaint when it does not. `Err` when the
/// interpreter could not be run at all, so a missing interpreter is never read as a pass.
fn parse_failure(program: &str, args: &[&str], path: &Path) -> Result<Option<String>, String> {
    let output = Command::new(program)
        .args(args)
        .arg(path)
        .output()
        .map_err(|e| format!("could not run {program}: {e}; it is needed to check {}", path.display()))?;
    if output.status.success() {
        return Ok(None);
    }
    let complaint = String::from_utf8_lossy(&output.stderr);
    let complaint = complaint.trim();
    Ok(Some(format!("  {}\n      {}", path.display(), complaint.lines().take(2).collect::<Vec<_>>().join("\n      "))))
}

/// Parses the file named by the last argument and reports its first complaints, if any.
const POWERSHELL_PARSE: &str = "$errors = $null;     $null = [System.Management.Automation.Language.Parser]::ParseFile($env:ORYN_SCRIPT_PATH, [ref]$null, [ref]$errors);     if ($errors.Count) { $errors | ForEach-Object { [Console]::Error.WriteLine(\"$($_.Extent.StartLineNumber): $($_.Message)\") }; exit 1 }";

/// The path travels in the environment, not as an argument: `pwsh -Command` folds trailing
/// arguments into the command text instead of binding them, so a path passed that way is never
/// read and every file comes back broken with nothing to say.
fn powershell_parse_failure(path: &Path) -> Result<Option<String>, String> {
    let output = Command::new("pwsh")
        .args(["-NoProfile", "-NonInteractive", "-Command", POWERSHELL_PARSE])
        .env("ORYN_SCRIPT_PATH", path)
        .output()
        .map_err(|e| format!("could not run pwsh: {e}; it is needed to check {}", path.display()))?;
    if output.status.success() {
        return Ok(None);
    }
    let complaint = String::from_utf8_lossy(&output.stderr);
    let complaint = complaint.trim();
    Ok(Some(format!("  {}\n      {}", path.display(), complaint.lines().take(2).collect::<Vec<_>>().join("\n      "))))
}

fn powershell_available() -> bool {
    Command::new("pwsh").args(["-NoProfile", "-Command", "exit 0"]).output().is_ok_and(|o| o.status.success())
}

fn collect(dir: &Path, shell: &mut Vec<PathBuf>, python: &mut Vec<PathBuf>, powershell: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in entries {
        let path = entry.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
        if path.is_dir() {
            if !SKIP.contains(&name.as_str()) {
                collect(&path, shell, python, powershell)?;
            }
        } else {
            match path.extension().and_then(|e| e.to_str()) {
                Some("sh") => shell.push(path),
                Some("py") => python.push(path),
                Some("ps1") => powershell.push(path),
                _ => {}
            }
        }
    }
    Ok(())
}

fn remove_pycache(dir: &Path) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if !path.is_dir() {
            continue;
        }
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
        if name == "__pycache__" {
            std::fs::remove_dir_all(&path)?;
        } else if !SKIP.contains(&name.as_str()) {
            remove_pycache(&path)?;
        }
    }
    Ok(())
}
