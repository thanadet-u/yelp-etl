use de2025t1_a1_thanadet_u::utils;
use serde::Deserialize;
use std::collections::HashSet;
use std::env;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader};

#[derive(Debug, Deserialize)]
struct UserJson {
    user_id: String,
    name: Option<String>,
    review_count: Option<i32>,
    yelping_since: Option<String>,
    friends: Option<String>,
    useful: Option<i32>,
    funny: Option<i32>,
    cool: Option<i32>,
    fans: Option<i32>,
    elite: Option<String>,
    average_stars: Option<f32>,
    compliment_hot: Option<i32>,
    compliment_more: Option<i32>,
    compliment_profile: Option<i32>,
    compliment_cute: Option<i32>,
    compliment_list: Option<i32>,
    compliment_note: Option<i32>,
    compliment_plain: Option<i32>,
    compliment_cool: Option<i32>,
    compliment_funny: Option<i32>,
    compliment_writer: Option<i32>,
    compliment_photos: Option<i32>,
}

fn normalize_elite_as_years(raw: Option<String>) -> Vec<String> {
    match raw {
        Some(s) => s
            .split(|c: char| c == ',' || c == ';' || c.is_whitespace())
            .filter_map(|t| {
                let t = t.trim_matches(|c| c == '{' || c == '}' || c == '"' || c == '\'');
                if t.chars().all(|ch| ch.is_ascii_digit()) {
                    Some(match t.len() {
                        2 => format!("20{}", t),
                        4 => t.to_string(),
                        _ => return None,
                    })
                } else {
                    None
                }
            })
            .collect(),
        None => Vec::new(),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let total_start = std::time::Instant::now();
    let mut args = env::args().skip(1);
    let input = args
        .next()
        .unwrap_or_else(|| "./Yelp-JSON/yelp_dataset/yelp_academic_dataset_user.json".into());
    let output_prefix = args.next().unwrap_or_else(|| "./csv/user_chunk".into());
    let elite_output = args
        .next()
        .unwrap_or_else(|| "./csv/user_elite_years.csv".into());
    let chunk_size: usize = args.next().unwrap_or_else(|| "500000".into()).parse()?; // default 500k per chunk

    let infile = File::open(&input)?;
    let reader = BufReader::new(infile);

    let elite_outfile = File::create(&elite_output)?;
    let mut elite_wtr = csv::WriterBuilder::new()
        .has_headers(false)
        .from_writer(elite_outfile);

    let mut chunk_idx = 0usize;
    let mut user_file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(format!("{}_{:03}.csv", output_prefix, chunk_idx))?;
    let mut user_wtr = csv::WriterBuilder::new()
        .has_headers(false)
        .from_writer(&user_file);

    let mut count = 0usize;
    let mut seen_elite_pairs = HashSet::new();

    for line in reader.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }

        let u: UserJson = serde_json::from_str(&line)?;

        // ---- write user record ----
        user_wtr.write_record([
            &u.user_id,
            &u.name.unwrap_or_default(),
            &utils::opt_to_string(u.review_count),
            &utils::format_date(u.yelping_since),
            &u.friends.unwrap_or_default(),
            &utils::opt_to_string(u.useful),
            &utils::opt_to_string(u.funny),
            &utils::opt_to_string(u.cool),
            &utils::opt_to_string(u.fans),
            &utils::opt_to_string(u.average_stars),
            &utils::opt_to_string(u.compliment_hot),
            &utils::opt_to_string(u.compliment_more),
            &utils::opt_to_string(u.compliment_profile),
            &utils::opt_to_string(u.compliment_cute),
            &utils::opt_to_string(u.compliment_list),
            &utils::opt_to_string(u.compliment_note),
            &utils::opt_to_string(u.compliment_plain),
            &utils::opt_to_string(u.compliment_cool),
            &utils::opt_to_string(u.compliment_funny),
            &utils::opt_to_string(u.compliment_writer),
            &utils::opt_to_string(u.compliment_photos),
        ])?;

        // ---- dedupe and write elite years ----
        for year in normalize_elite_as_years(u.elite) {
            let key = (u.user_id.clone(), year.clone());
            if seen_elite_pairs.insert(key.clone()) {
                elite_wtr.write_record([&key.0, &key.1])?;
            }
        }

        count += 1;
        if count % 200_000 == 0 {
            user_wtr.flush()?;
            elite_wtr.flush()?;
        }

        if count % chunk_size == 0 {
            user_wtr.flush()?;
            drop(user_wtr);
            println!("----Finished user chunk {chunk_idx} ({} rows)", count);

            chunk_idx += 1;
            user_file = OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(format!("{}_{:03}.csv", output_prefix, chunk_idx))?;
            user_wtr = csv::WriterBuilder::new()
                .has_headers(false)
                .from_writer(&user_file);
        }
    }

    user_wtr.flush()?;
    elite_wtr.flush()?;
    println!(
        "-conv_csv_user (chunked users, deduped elite) time: {:.2?}",
        total_start.elapsed()
    );
    Ok(())
}

// fn main() -> Result<(), Box<dyn std::error::Error>> {
//     let total_start = std::time::Instant::now();
//     let mut args = env::args().skip(1);
//     let input = args
//         .next()
//         .unwrap_or_else(|| "./Yelp-JSON/yelp_dataset/yelp_academic_dataset_user.json".into());
//     let output_prefix = args.next().unwrap_or_else(|| "./csv/user_chunk".into());
//     let elite_output = args.next().unwrap_or_else(|| "./csv/user_elite_years.csv".into());
//     let chunk_size: usize = args.next().unwrap_or_else(|| "500000".into()).parse()?; // default 500k per chunk
//
//     // --- setup reader ---
//     let infile = File::open(&input)?;
//     let reader = BufReader::new(infile);
//
//     // --- setup elite writer (one unified file) ---
//     let elite_outfile = File::create(&elite_output)?;
//     let mut elite_wtr = csv::WriterBuilder::new().has_headers(false).from_writer(elite_outfile);
//
//     // --- prepare first chunk writers ---
//     let mut chunk_idx = 0usize;
//     let mut user_file = OpenOptions::new()
//         .create(true)
//         .write(true)
//         .truncate(true)
//         .open(format!("{}_{:03}.csv", output_prefix, chunk_idx))?;
//     let mut user_wtr = csv::WriterBuilder::new().has_headers(false).from_writer(&user_file);
//
//     let mut count = 0usize;
//
//     for line in reader.lines() {
//         let line = line?;
//         if line.trim().is_empty() {
//             continue;
//         }
//
//         let u: UserJson = serde_json::from_str(&line)?;
//
//         // --- write user data ---
//         user_wtr.write_record([
//             &u.user_id,
//             &u.name.unwrap_or_default(),
//             &utils::opt_to_string(u.review_count),
//             &utils::format_date(u.yelping_since),
//             &u.friends.unwrap_or_default(),
//             &utils::opt_to_string(u.useful),
//             &utils::opt_to_string(u.funny),
//             &utils::opt_to_string(u.cool),
//             &utils::opt_to_string(u.fans),
//             &utils::opt_to_string(u.average_stars),
//             &utils::opt_to_string(u.compliment_hot),
//             &utils::opt_to_string(u.compliment_more),
//             &utils::opt_to_string(u.compliment_profile),
//             &utils::opt_to_string(u.compliment_cute),
//             &utils::opt_to_string(u.compliment_list),
//             &utils::opt_to_string(u.compliment_note),
//             &utils::opt_to_string(u.compliment_plain),
//             &utils::opt_to_string(u.compliment_cool),
//             &utils::opt_to_string(u.compliment_funny),
//             &utils::opt_to_string(u.compliment_writer),
//             &utils::opt_to_string(u.compliment_photos),
//         ])?;
//
//         // --- write elite years (to single file) ---
//         for year in normalize_elite_as_years(u.elite) {
//             elite_wtr.write_record([&u.user_id, &year])?;
//         }
//
//         count += 1;
//         if count % 200_000 == 0 {
//             user_wtr.flush()?;
//             elite_wtr.flush()?;
//         }
//
//         // --- rotate user chunk ---
//         if count % chunk_size == 0 {
//             user_wtr.flush()?;
//             drop(user_wtr);
//
//             println!("✅ Finished user chunk {chunk_idx} ({} rows)", count);
//             chunk_idx += 1;
//
//             user_file = OpenOptions::new()
//                 .create(true)
//                 .write(true)
//                 .truncate(true)
//                 .open(format!("{}_{:03}.csv", output_prefix, chunk_idx))?;
//             user_wtr = csv::WriterBuilder::new().has_headers(false).from_writer(&user_file);
//         }
//     }
//
//     user_wtr.flush()?;
//     elite_wtr.flush()?;
//     println!(
//         "-conv_csv_user (chunked users, unified elite) time: {:.2?}",
//         total_start.elapsed()
//     );
//     Ok(())
// }
