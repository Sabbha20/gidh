use std::{fmt::Result, path::Path};

const MARKERS: [&str; 5] = [
    ".git",
    "Cargo.toml",
    "package.json",
    "pyproject.toml",
    "requirements.txt",
];

const SKIP: [&str; 4] = ["node_modules", "target", ".venv", ".git"];

fn is_project(path: &Path) -> bool {
    MARKERS.iter().any(|marker| path.join(marker).exists())
}

fn skip(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| SKIP.contains(&n))
}

fn walk(path: &Path, depth: usize) -> std::io::Result<()> {
    let rdir = std::fs::read_dir(path)?;
    for f in rdir {
        let df = f?;
        let file_name = df.file_name();
        let name = file_name.to_string_lossy();
        let print_depth = " ".repeat(4 * depth);
        let df_path = df.path();

        let connectors = if df.file_type()?.is_dir() { "└──" } else { "├──" };

        if skip(&df_path) {
            continue;
        }
        let label = if is_project(&df_path) { "project" } else { "dir" };
        if df.file_type()?.is_dir() {
            println!("{print_depth}{connectors}[{label}] {name}");
            walk(&df_path, depth + 1)?;
        } else {
            println!("{print_depth}{connectors}[file] {name}");
        }
    }
    Ok(())
}

fn r_print(path: &Path) -> std::io::Result<()> {
    let entries = std::fs::read_dir(path)?;
    println!("\n=========================Output===============================\n");
    for entry in entries {
        let d_entry = entry?;
        let is_dir = d_entry.file_type()?.is_dir();
        let name = d_entry.file_name();
        let label = if is_dir && is_project(&d_entry.path()) {
            "[project] "
        } else if is_dir {
            "[dir] "
        } else {
            "[file] "
        };
        println!("{label}{}", name.to_string_lossy());
    }

    Ok(())
}

fn main() -> std::io::Result<()> {
    let cmd = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());

    match cmd.as_str() {
        "scan" => walk(
            Path::new(&std::env::args().nth(2).unwrap_or_else(|| ".".to_string())),
            0,
        ),
        _ => r_print(Path::new(&cmd)),
    }
}
