use std::process::Command;
use std::thread;
// use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>> {


    let files = vec!["./sql/business_index.sql", "./sql/checkin_index.sql","./sql/review_index.sql", "./sql/tip_index.sql", "./sql/user_index.sql"];

    // let import_start = Instant::now();
    // For each type, spawn a thread to run conv_csv_* then load_csv_*
    let handles: Vec<_> = files.into_iter().map(|f| {
        let f = f.to_string();
        // println!("{}", f);
        thread::spawn(move || {
            let conv_status = Command::new("./target/release/execute_sql")
                .arg(&f)
                .status()
                .expect("failed to run constraint_validate");
            if conv_status.success() {
            } else {
                eprintln!("constraint_validate {} failed", f);
            }
        })
    }).collect();

    for h in handles {
        h.join().unwrap();
    }

    // println!("[INDEX] total time: {:.2?}", import_start.elapsed());
    Ok(())
}

