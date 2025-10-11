use serde::Deserialize;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::env;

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

fn opt_to_string<T: ToString>(opt: Option<T>) -> String {
    opt.map(|v| v.to_string()).unwrap_or_default()
}

fn format_date(date: Option<String>) -> String {
    date.as_ref() // Option<String> to Option<&String>
        .and_then(|s| s.split_whitespace().next())
        .map(str::to_string)
        .unwrap_or_default()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let input = args.next().unwrap_or_else(|| "./Yelp-JSON/yelp_dataset/yelp_academic_dataset_user.json".into());
    let output = args.next().unwrap_or_else(|| "./users.csv".into());

    println!("Input JSONL: {}", input);
    println!("Output CSV:   {}", output);

    let infile = File::open(&input)?;
    let reader = BufReader::new(infile);

    let outfile = File::create(&output)?;
    let mut wtr = csv::WriterBuilder::new()
        .has_headers(false)
        .from_writer(outfile);

    let mut count = 0usize;
    for line in reader.lines() {
        let line = line?;
        if line.trim().is_empty() { continue; }

        let u: UserJson = serde_json::from_str(&line)?;

        // let yelping_since = u.yelping_since
        //     .as_ref()
        //     .and_then(|s| s.split_whitespace().next().map(|date| date.to_string()))
        //     .unwrap_or_default();

        wtr.write_record(&[
            &u.user_id,
            &u.name.unwrap_or_default(),
            &opt_to_string(u.review_count),
            &format_date(u.yelping_since),
            &u.friends.unwrap_or_default(),
            &opt_to_string(u.useful),
            &opt_to_string(u.funny),
            &opt_to_string(u.cool),
            &opt_to_string(u.fans),
            &u.elite.unwrap_or_default(),
            &opt_to_string(u.average_stars),
            &opt_to_string(u.compliment_hot),
            &opt_to_string(u.compliment_more),
            &opt_to_string(u.compliment_profile),
            &opt_to_string(u.compliment_cute),
            &opt_to_string(u.compliment_list),
            &opt_to_string(u.compliment_note),
            &opt_to_string(u.compliment_plain),
            &opt_to_string(u.compliment_cool),
            &opt_to_string(u.compliment_funny),
            &opt_to_string(u.compliment_writer),
            &opt_to_string(u.compliment_photos),
        ])?;

        count += 1;

        if count % 100_000 == 0 {
            wtr.flush()?;
            // println!("Converted {} rows...", count);
        }
    }

    wtr.flush()?;
    println!("Conversion done: {} rows -> {}", count, output);
    Ok(())
}