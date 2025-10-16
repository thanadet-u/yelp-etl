// use serde::Deserialize;
// use std::env;
// use std::fs::File;
// use std::io::{BufRead, BufReader};
// use std::time::Instant;
// use de2025t1_a1_thanadet_u::utils;
//
// #[derive(Debug, Deserialize)]
// struct ReviewJson {
//     review_id: String,
//     user_id: String,
//     business_id: String,
//     stars: Option<f32>,
//     date: Option<String>,
//     text: Option<String>,
//     useful: Option<i32>,
//     funny: Option<i32>,
//     cool: Option<i32>,
// }
//
//
//
// fn main() -> Result<(), Box<dyn std::error::Error>> {
//     let total_start = Instant::now();
//     // println!("conv_csv_review");
//     let mut args = env::args().skip(1);
//     let input = args
//         .next()
//         .unwrap_or_else(|| "./Yelp-JSON/yelp_dataset/yelp_academic_dataset_review.json".into());
//     let output = args.next().unwrap_or_else(|| "./csv/review.csv".into());
//
//     // println!("Input JSONL: {}", input);
//     // println!("Output CSV:   {}", output);
//
//     let infile = File::open(&input)?;
//     let reader = BufReader::new(infile);
//
//     let outfile = File::create(&output)?;
//     let mut wtr = csv::WriterBuilder::new()
//         .has_headers(false)
//         .from_writer(outfile);
//
//     let mut count = 0usize;
//     for line in reader.lines() {
//         let line = line?;
//         if line.trim().is_empty() {
//             continue;
//         }
//
//         let r: ReviewJson = serde_json::from_str(&line)?;
//
//         wtr.write_record([
//             &r.review_id,
//             &r.user_id,
//             &r.business_id,
//             &utils::opt_to_string(r.stars),
//             &utils::format_date(r.date),
//             &utils::opt_to_string(r.text),
//             &utils::opt_to_string(r.useful),
//             &utils::opt_to_string(r.funny),
//             &utils::opt_to_string(r.cool),
//         ])?;
//
//         count += 1;
//
//         if count % 200_000 == 0 {
//             wtr.flush()?;
//             // println!("Converted {} rows...", count);
//         }
//     }
//
//     wtr.flush()?;
//     // println!("Conversion done: {} rows -> {}", count, output);
//
//     println!("-conv_csv_review Total time: {:.2?}", total_start.elapsed());
//     Ok(())
// }
use serde::Deserialize;
use std::env;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader};
use std::time::Instant;
use de2025t1_a1_thanadet_u::utils;

#[derive(Debug, Deserialize)]
struct ReviewJson {
    review_id: String,
    user_id: String,
    business_id: String,
    stars: Option<f32>,
    date: Option<String>,
    text: Option<String>,
    useful: Option<i32>,
    funny: Option<i32>,
    cool: Option<i32>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let total_start = Instant::now();
    let mut args = env::args().skip(1);
    let input = args
        .next()
        .unwrap_or_else(|| "./Yelp-JSON/yelp_dataset/yelp_academic_dataset_review.json".into());
    let output_prefix = args.next().unwrap_or_else(|| "./csv/review_chunk".into());
    let chunk_size: usize = args.next().unwrap_or_else(|| "500000".into()).parse()?; // e.g., 500k rows per chunk

    let infile = File::open(&input)?;
    let reader = BufReader::new(infile);

    let mut count = 0usize;
    let mut chunk_idx = 0usize;

    let mut outfile = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(format!("{}_{:03}.csv", output_prefix, chunk_idx))?;
    let mut wtr = csv::WriterBuilder::new().has_headers(false).from_writer(&outfile);

    for line in reader.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }

        let r: ReviewJson = serde_json::from_str(&line)?;
        wtr.write_record([
            &r.review_id,
            &r.user_id,
            &r.business_id,
            &utils::opt_to_string(r.stars),
            &utils::format_date(r.date),
            &utils::opt_to_string(r.text),
            &utils::opt_to_string(r.useful),
            &utils::opt_to_string(r.funny),
            &utils::opt_to_string(r.cool),
        ])?;

        count += 1;

        if count % 200_000 == 0 {
            wtr.flush()?;
        }

        // --- create new chunk file ---
        if count % chunk_size == 0 {
            wtr.flush()?;
            drop(wtr);
            println!("Finished chunk {} ({} rows)", chunk_idx, count);
            chunk_idx += 1;
            outfile = OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(format!("{}_{:03}.csv", output_prefix, chunk_idx))?;
            wtr = csv::WriterBuilder::new().has_headers(false).from_writer(&outfile);
        }
    }

    wtr.flush()?;
    println!("Converted total {} rows in {:.2?}", count, total_start.elapsed());
    Ok(())
}
