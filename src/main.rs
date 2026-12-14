use std::path::Path;

// Marker files used to identify directories that contain a project.
const MARKERS: [&str; 5] = [
    ".git",
    "Cargo.toml",
    "package.json",
    "pyproject.toml",
    "requirements.txt",
];

// Directory names that should be omitted from the directory tree.
const SKIP: [&str; 4] = ["node_modules", "target", ".venv", ".git"];

fn is_project(path: &Path) -> bool {
    // A directory is considered a project when at least one marker exists inside it.
    MARKERS.iter().any(|marker| path.join(marker).exists())
}

fn skip(path: &Path) -> bool {
    // Match only the directory/file name, then check it against the SKIP list.
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| SKIP.contains(&n))
}

fn format_bytes(size: u64) -> String {

    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;
    const TB: u64 = GB * 1024;

    match size {
        0..KB => format!("{} B", size),
        KB..MB => format!("{:.2} KB", size as f64 / KB as f64),
        MB..GB => format!("{:.2} MB", size as f64 / MB as f64),
        GB..TB => format!("{:.2} GB", size as f64 / GB as f64),
        _ => format!("{:.2} TB", size as f64 / TB as f64),
    }
}

fn walk(path: &Path, prefix: &str) -> std::io::Result<()> {
    // Read entries as a vector so they can be sorted and filtered consistently.
    let mut entries: Vec<_> = std::fs::read_dir(path)?.collect::<Result<_, _>>()?;
    entries.sort_by_key(|e| e.file_name());
    entries.retain(|e| !skip(&e.path()));
    for (i, df) in entries.iter().enumerate() {
        let file_name = df.file_name();
        let size = df.metadata()?.len();
        let f_size = format_bytes(size);
        let name = file_name.to_string_lossy();
        // Use a different connector for the final entry to complete the tree branch.
        let is_last = i == entries.len() - 1;
        let is_dir = df.file_type()?.is_dir();

        let df_path = df.path();
        let connectors = if is_last { "└──" } else { "├──" };

        if is_dir {
            // Label known project directories separately from ordinary directories.
            let label = if is_project(&df_path) {
                "project"
            } else {
                "dir"
            };
            println!("{prefix}{connectors}[{label}] {name} ({f_size})");
            // Recurse deeper, adding indentation and branch lines for the next level.
            walk(
                &df_path,
                &format!("{prefix}{}", if is_last { "    " } else { "│   " }),
            )?;
        } else {
            println!("{prefix}{connectors}[file] {name} ({f_size})");
        }
    }

    Ok(())
}

fn r_print(path: &Path) -> std::io::Result<()> {
    // List the immediate contents of a directory without descending into subdirectories.
    let entries = std::fs::read_dir(path)?;
    println!("\n=========================Output===============================\n");
    for entry in entries {
        let d_entry = entry?;
        let is_dir = d_entry.file_type()?.is_dir();
        let name = d_entry.file_name();
        // Classify each entry so the output clearly distinguishes files, directories, and projects.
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
    // The first argument selects the mode or, otherwise, is treated as a path to list.
    let cmd = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());

    match cmd.as_str() {
        // "scan" prints a recursive, indented project tree.
        "scan" => walk(
            Path::new(&std::env::args().nth(2).unwrap_or_else(|| ".".to_string())),
            "",
        ),
        // Any other argument is a directory path for the simple listing mode.
        _ => r_print(Path::new(&cmd)),
    }
}
