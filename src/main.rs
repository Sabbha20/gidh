fn main() -> std::io::Result<()> {
    let cmd = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());

    let entries = std::fs::read_dir(cmd)?;
    println!("\n=========================Output===============================\n");
    for entry in entries {
        let d_entry = entry?;
        let is_dir = d_entry.file_type()?.is_dir();
        let name = d_entry.file_name();
        let label = if is_dir { "[dir] " } else { "[file] " };
        println!("{label}{}", name.to_string_lossy());
    }

    Ok(())
}
