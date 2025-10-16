use std::fs::File;
use std::io::{BufReader, copy};
use std::thread;
use std::env;
use std::sync::Arc;
use de2025t1_a1_thanadet_u::utils; // assumes utils::connect(&str) -> postgres::Client

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let start_time = std::time::Instant::now();

    let mut args = env::args().skip(1);
    let base_path = args.next().unwrap_or_else(|| "./csv/user_chunk".into());
    let connstr = args.next().unwrap_or_else(|| "postgresql://user:password@localhost:5432/a1_db".into());

    let copy_sql = "\
        COPY yelp.user \
        (user_id, name, review_count, yelping_since, friends, useful, funny, cool, fans, average_stars, \
         compliment_hot, compliment_more, compliment_profile, compliment_cute, compliment_list, compliment_note, \
         compliment_plain, compliment_cool, compliment_funny, compliment_writer, compliment_photos) \
        FROM STDIN WITH (FORMAT csv, NULL '')";

    // ---- gather chunk files ----
    let mut chunk_files = Vec::new();
    for idx in 0.. {
        let path = format!("{}_{}.csv", base_path, format!("{:03}", idx));
        if std::path::Path::new(&path).exists() {
            chunk_files.push(path);
        } else {
            break;
        }
    }

    if chunk_files.is_empty() {
        eprintln!("No chunk files found for prefix '{}'", base_path);
        return Ok(());
    }

    println!("Found {} user chunks", chunk_files.len());

    // ---- parallel configuration ----
    let n_threads = 8; // adjust to match your CPU and DB connections
    let connstr = Arc::new(connstr);
    let copy_sql = Arc::new(copy_sql.to_string());

    let mut handles: Vec<std::thread::JoinHandle<()>> = Vec::new();

    for (i, chunk_path) in chunk_files.into_iter().enumerate() {
        while handles.len() >= n_threads {
            if let Some(h) = handles.pop() {
                h.join().unwrap();
            }
        }

        let connstr = connstr.clone();
        let copy_sql = copy_sql.clone();

        let handle = thread::spawn(move || {
            println!("----Loading chunk {i}: {chunk_path}");
            let mut client = utils::connect(&connstr).expect("connect failed");

            let mut sink = client.copy_in(copy_sql.as_str()).expect("copy_in failed");
            let mut csv_file = BufReader::with_capacity(1 * 1024 * 1024, File::open(&chunk_path).expect("open failed"));
            copy(&mut csv_file, &mut sink).expect("copy failed");
            sink.finish().expect("finish failed");

            println!("----Finished {chunk_path}");
        });

        handles.push(handle);
    }

    for h in handles {
        h.join().unwrap();
    }
    println!("--parallel user load complete in {:.2?}", start_time.elapsed());
    Ok(())
}
// use std::fs::File;
// use std::io::{BufReader, copy};
// use std::env;
// use de2025t1_a1_thanadet_u::utils;
//
// fn main() -> Result<(), Box<dyn std::error::Error>> {
//     let start_time = std::time::Instant::now();
//     // println!("load_csv_user");
//     let mut args = env::args().skip(1);
//     let csv_path = args.next().unwrap_or_else(|| "./csv/users.csv".into());
//     let connstr = args.next().unwrap_or_else(|| "postgresql://user:password@localhost:5432/a1_db".into());
//
//     // println!("CSV file: {}", csv_path);
//     // println!("DB conn:  {}", connstr);
//
//
//     let mut client = utils::connect(&connstr)?;
//     // println!("Connected to DB");
//
//     let copy_sql = "\
//         COPY yelp.user \
//         (user_id, name, review_count, yelping_since, friends, useful, funny, cool, fans, average_stars, compliment_hot, compliment_more, compliment_profile, compliment_cute, compliment_list, compliment_note, compliment_plain, compliment_cool, compliment_funny, compliment_writer, compliment_photos) \
//         FROM STDIN WITH (FORMAT csv, NULL '')";
//
//     let mut sink = client.copy_in(copy_sql)?;
//     // println!("COPY started");
//
//     let mut csv_file = BufReader::with_capacity(4 *1024 * 1024, File::open(&csv_path)?);
//
//     copy(&mut csv_file, &mut sink)?;
//
//     sink.finish()?;
//     println!("--load_csv_user time taken: {:.2?}", start_time.elapsed());
//     // println!("COPY finished");
//     Ok(())
// }
