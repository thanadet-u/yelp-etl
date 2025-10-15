use std::process::Command;
use std::thread;
// use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>> {


    let files = vec!["./sql/cv/checkin_cv.sql", "./sql/cv/review_cv.sql","./sql/cv/tip_cv.sql"];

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

    // println!("[CONSTRAINT_VALIDATE] total time: {:.2?}", import_start.elapsed());
    Ok(())
}

