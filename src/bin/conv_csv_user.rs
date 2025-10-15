use serde::Deserialize;
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};
use de2025t1_a1_thanadet_u::utils;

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
        Some(s) => {
            let mut years: Vec<String> = Vec::new();
            let mut prev_year: Option<String> = None;

            let parts: Vec<&str> = s
                .split(|c: char| c == ',' || c == ';' || c.is_whitespace())
                .map(|t| t.trim().trim_matches(|c: char| c == '"' || c == '\''))
                .filter(|t| !t.is_empty())
                .collect();

            for t in parts.iter() {
                let t = t.trim_matches(|c| c == '{' || c == '}' || c == '"');

                if t.chars().all(|ch| ch.is_ascii_digit()) {
                    let cleaned_year = match t.len() {
                        2 => format!("20{}", t),     // "20" -> "2020"
                        4 => t.to_string(),         // "2007" -> "2007"
                        _ => continue,              // ignore other lengths
                    };

                    // Check if this is part of a duplicate pattern like "20,20"
                    if let Some(ref prev) = prev_year
                        && prev == &cleaned_year {
                            // Skip this duplicate - it's likely part of "20,20" pattern
                            continue;
                        }

                    years.push(cleaned_year.clone());
                    prev_year = Some(cleaned_year);
                } else {
                    prev_year = None;
                }
            }
            years
        }
        None => Vec::new(),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let total_start = std::time::Instant::now();
    let mut args = env::args().skip(1);
    let input = args
        .next()
        .unwrap_or_else(|| "./Yelp-JSON/yelp_dataset/yelp_academic_dataset_user.json".into());
    let user_output = args.next().unwrap_or_else(|| "./csv/users.csv".into());
    let elite_output = args.next().unwrap_or_else(|| "./csv/user_elite_years.csv".into());

    let infile = File::open(&input)?;
    let reader = BufReader::new(infile);

    // Create both CSV writers
    let user_outfile = File::create(&user_output)?;
    let mut user_wtr = csv::WriterBuilder::new()
        .has_headers(false)
        .from_writer(user_outfile);

    let elite_outfile = File::create(&elite_output)?;
    let mut elite_wtr = csv::WriterBuilder::new()
        .has_headers(false)
        .from_writer(elite_outfile);

    let mut count = 0usize;
    for line in reader.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }

        let u: UserJson = serde_json::from_str(&line)?;

        // Write user data (without elite field)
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

        // Write elite years to separate CSV (one row per year)
        let elite_years = normalize_elite_as_years(u.elite);
        for year in elite_years {
            elite_wtr.write_record([&u.user_id, &year])?;
        }

        count += 1;

        if count % 100_000 == 0 {
            user_wtr.flush()?;
            elite_wtr.flush()?;
        }
    }

    user_wtr.flush()?;
    elite_wtr.flush()?;

    println!("-conv_csv_user & elite_year time taken: {:.2?}", total_start.elapsed());

    Ok(())
}