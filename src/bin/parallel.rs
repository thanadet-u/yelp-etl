use std::process::Command;
use std::thread;
use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Run create_schema
    let status = Command::new("./target/release/create_schema").status()?;
    if !status.success() {
        panic!("create_schema failed");
    }

    let csv_to_load = vec!["business", "checkin", "review", "tip", "user"];

    let import_start = Instant::now();
    // For each type, spawn a thread to run conv_csv_* then load_csv_*
    let handles: Vec<_> = csv_to_load
        .into_iter()
        .map(|csv| {
            let csv = csv.to_string();
            thread::spawn(move || {
                let conv_status = Command::new(format!("./target/release/conv_csv_{}", csv))
                    .status()
                    .expect("failed to run conv_csv_*");

                if conv_status.success() {
                    if csv == "user" {
                        // Spawn a separate thread for elite years loading
                        let elite_handle = thread::spawn(|| {
                            let load_status = Command::new("./target/release/load_csv_elite")
                                .status()
                                .expect("failed to run load_csv_elite");
                            if !load_status.success() {
                                eprintln!("load_csv_elite failed");
                            }
                        });

                        // Load main user data in current thread
                        let load_status =
                            Command::new(format!("./target/release/load_csv_{}", csv))
                                .status()
                                .expect("failed to run load_csv_*");

                        // Wait for elite loading to complete
                        elite_handle.join().unwrap();

                        if !load_status.success() {
                            eprintln!("load_csv_{} failed", csv);
                        }
                    } else {
                        // For non-user CSVs, just load normally
                        let load_status =
                            Command::new(format!("./target/release/load_csv_{}", csv))
                                .status()
                                .expect("failed to run load_csv_*");
                        if !load_status.success() {
                            eprintln!("load_csv_{} failed", csv);
                        }
                    }
                } else {
                    eprintln!("conv_csv_{} failed", csv);
                }
            })
        })
        .collect();

    for h in handles {
        h.join().unwrap();
    }

    let import_end = import_start.elapsed();
    println!("[IMPORT] total time: {:.2?}", import_end);


    // let business_user_cv_status = Command::new("./target/release/business_user_cv").status()?;
    // if !business_user_cv_status.success() {
    //     panic!("business_user_cv failed");
    // }

    let make_index_start = Instant::now();
    let make_index_status = Command::new("./target/release/make_index").status()?;
    if !make_index_status.success() {
        panic!("make_index failed");
    }
    let make_index_end = make_index_start.elapsed();
    println!("[INDEX] Total time: {:.2?}", make_index_end);

    let cvi_start = Instant::now();
    let clean_up_status = Command::new("./target/release/clean_up").status()?;
    if !clean_up_status.success() {
        panic!("clean_up failed");
    }
    let all_constraints_validate_status =
        Command::new("./target/release/all_constraint_validate").status()?;
    if !all_constraints_validate_status.success() {
        panic!("all_constraint_validate failed");
    }

    let cvi_end = cvi_start.elapsed();
    println!("[clean_validate] Total time: {:.2?}", cvi_end);
    println!("Total time: {:.2?}", import_end + cvi_end + make_index_end);
    Ok(())
}
//     let handles: Vec<_> = csv_to_load.into_iter().map(|csv| {
//         let csv = csv.to_string();
//         thread::spawn(move || {
//             let conv_status = Command::new(format!("./target/release/conv_csv_{}", csv))
//                 .status()
//                 .expect("failed to run conv_csv_*");
//             if conv_status.success() {
//                 if csv == "user" {
//                     // Spawn a separate thread for elite years loading
//                     let elite_handle = thread::spawn(|| {
//                         let load_status = Command::new("./target/release/load_csv_elite")
//                             .status()
//                             .expect("failed to run load_csv_elite");
//                         if !load_status.success() {
//                             eprintln!("load_csv_elite failed");
//                         } else {
//                             println!("load_csv_elite completed successfully");
//                         }
//                     });
//                 let load_status = Command::new(format!("./target/release/load_csv_{}", csv))
//                     .status()
//                     .expect("failed to run load_csv_*");
//
//                 elite_handle.join().unwrap();
//
//                 if !load_status.success() {
//                     eprintln!("load_csv_{} failed", csv);
//                 }
//             } else {
//                 eprintln!("conv_csv_{} failed", csv);
//             }
//         })
//     }).collect();
//
//     for h in handles {
//         h.join().unwrap();
//     }
//
//     let import_end = import_start.elapsed();
//     println!("[IMPORT] total time: {:.2?}", import_end);
//
//
//     let cvi_start = Instant::now();
//     let clean_up_status = Command::new("./target/release/clean_up")
//         .status()?;
//     if !clean_up_status.success() {
//         panic!("clean_up failed");
//     }
//
//     let all_constraints_validate_status = Command::new("./target/release/all_constraint_validate")
//         .status()?;
//     if !all_constraints_validate_status.success() {
//         panic!("all_constraint_validate failed");
//     }
//
//     let cvi_end = cvi_start.elapsed();
//     println!("[clean_validate] Total time: {:.2?}", cvi_end);
//
//     let make_index_start = Instant::now();
//     let make_index_status = Command::new("./target/release/make_index")
//         .status()?;
//     if !make_index_status.success() {
//         panic!("make_index failed");
//     }
//     let make_index_end = make_index_start.elapsed();
//     println!("[INDEX] Total time: {:.2?}", make_index_end);
//     println!("Total time: {:.2?}", import_end + cvi_end + make_index_end);
//     Ok(())
// }
//
