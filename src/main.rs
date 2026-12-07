use std::path::Path;

const MARKERS: [&str; 5] = [
    ".git",
    "Cargo.toml",
    "package.json",
    "pyproject.toml",
    "requirements.txt",
];

fn is_project(path: &Path) -> bool {
    MARKERS.iter().any(|marker| path.join(marker).exists())
}

fn main() -> std::io::Result<()> {
    let cmd = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());

    let entries = std::fs::read_dir(cmd)?;
    println!("\n=========================Output===============================\n");
    for entry in entries {
        let d_entry = entry?;
        let is_dir = d_entry.file_type()?.is_dir();
        let name = d_entry.file_name();
        let label = if is_dir { "[dir] " } else { "[file] " };
        let project = if is_project(&d_entry.path()) {
            "[project] "
        } else {
            " "
        };
        println!("{label}--{project}--{}", name.to_string_lossy());
    }

    Ok(())
}
