use std::path::Path;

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

fn walk(path: &Path, prefix: &str) -> std::io::Result<()> {
    let mut entries: Vec<_> = std::fs::read_dir(path)?.collect::<Result<_, _>>()?;
    entries.sort_by_key(|e| e.file_name());
    entries.retain(|e| !skip(&e.path()));
    for (i, df) in entries.iter().enumerate() {
        let file_name = df.file_name();
        let name = file_name.to_string_lossy();
        let is_last = i == entries.len() - 1;
        let is_dir = df.file_type()?.is_dir();

        let df_path = df.path();
        let connectors = if is_last { "└──" } else { "├──" };

        if is_dir {
            let label = if is_project(&df_path) {
                "project"
            } else {
                "dir"
            };
            println!("{prefix}{connectors}[{label}] {name}");
            walk(
                &df_path,
                &format!("{prefix}{}", if is_last { "    " } else { "│   " }),
            )?;
        } else {
            println!("{prefix}{connectors}[file] {name}");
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
            "",
        ),
        _ => r_print(Path::new(&cmd)),
    }
}
