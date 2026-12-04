fn main() -> std::io::Result<()> {
    println!("\nEnter dir path:");
    let mut user_input = String::new();
    std::io::stdin().read_line(&mut user_input).expect("Failed to read line");
    let cmd = user_input.trim();

    let target_path = std::fs::read_dir(cmd)?;
    println!("\n=========================Output===============================\n");
    for entry in target_path {

        let d_entry = entry?;
        let p1 = d_entry.file_type()?.is_dir();
        let p2 = d_entry.file_name();
        if p1 {
            println!("DIR:  /[{:?}]", p2);
        } else {
            println!("FILE:  /[{:?}]", p2);
        }
    };

    Ok(())

}
