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

fn normalize_elite_as_years(raw: Option<String>) -> Option<String> {
    raw.map(|s| {
        s.split(|c: char| c == ',' || c == ';' || c.is_whitespace())
            .map(|t| t.trim().trim_matches(|c: char| c == '"' || c == '\''))
            .filter(|t| !t.is_empty())
            .filter_map(|t| {
                // remove braces if present (e.g., arrays converted to "{2007,2009}")
                let t = t.trim_matches(|c| c == '{' || c == '}' || c == '"');
                if t.chars().all(|ch| ch.is_ascii_digit()) {
                    match t.len() {
                        2 => Some(format!("20{}", t)),     // "20" -> "2020"
                        4 => Some(t.to_string()),         // "2007" -> "2007"
                        _ => None,                        // ignore other lengths
                    }
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
            .join(",")
    }).and_then(|s| if s.is_empty() { None } else { Some(s) })
}

fn normalize_elite_as_date_array(raw: Option<String>) -> String {
    match normalize_elite_as_years(raw) {
        Some(years_csv) => {
            let arr = years_csv
                .split(',')
                .filter(|s| !s.is_empty())
                .map(|y| format!("{}-01-01", y))
                .collect::<Vec<_>>()
                .join(",");
            format!("{{{}}}", arr)
        }
        None => "{}".to_string(), // empty Postgres array
    }
}


fn main() -> Result<(), Box<dyn std::error::Error>> {
    let total_start = std::time::Instant::now();
    // println!("conv_csv_user");
    let mut args = env::args().skip(1);
    let input = args
        .next()
        .unwrap_or_else(|| "./Yelp-JSON/yelp_dataset/yelp_academic_dataset_user.json".into());
    let output = args.next().unwrap_or_else(|| "./csv/users.csv".into());

    // println!("Input JSONL: {}", input);
    // println!("Output CSV:   {}", output);

    let infile = File::open(&input)?;
    let reader = BufReader::new(infile);

    let outfile = File::create(&output)?;
    let mut wtr = csv::WriterBuilder::new()
        .has_headers(false)
        .from_writer(outfile);

    let mut count = 0usize;
    for line in reader.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }

        let u: UserJson = serde_json::from_str(&line)?;

        // let yelping_since = u.yelping_since
        //     .as_ref()
        //     .and_then(|s| s.split_whitespace().next().map(|date| date.to_string()))
        //     .unwrap_or_default();

        wtr.write_record([
            &u.user_id,
            &u.name.unwrap_or_default(),
            &utils::opt_to_string(u.review_count),
            &utils::format_date(u.yelping_since),
            &u.friends.unwrap_or_default(),
            &utils::opt_to_string(u.useful),
            &utils::opt_to_string(u.funny),
            &utils::opt_to_string(u.cool),
            &utils::opt_to_string(u.fans),
            &normalize_elite_as_date_array(u.elite),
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

        count += 1;

        if count % 100_000 == 0 {
            wtr.flush()?;
            // println!("Converted {} rows...", count);
        }
    }

    wtr.flush()?;
    // println!("Conversion done: {} rows -> {}", count, output);
    println!("-conv_csv_user Total time: {:.2?}", total_start.elapsed());
    Ok(())
}
