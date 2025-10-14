use serde::Deserialize;
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::time::Instant;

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

fn opt_to_string<T: ToString>(opt: Option<T>) -> String {
    opt.map(|v| v.to_string()).unwrap_or_default()
}

fn format_date(date: Option<String>) -> String {
    date.as_ref()
        .and_then(|s| s.split_whitespace().next())
        .map(str::to_string)
        .unwrap_or_default()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let total_start = Instant::now();
    // println!("conv_csv_review");
    let mut args = env::args().skip(1);
    let input = args
        .next()
        .unwrap_or_else(|| "./Yelp-JSON/yelp_dataset/yelp_academic_dataset_review.json".into());
    let output = args.next().unwrap_or_else(|| "./csv/review.csv".into());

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

        let r: ReviewJson = serde_json::from_str(&line)?;

        wtr.write_record(&[
            &r.review_id,
            &r.user_id,
            &r.business_id,
            &opt_to_string(r.stars),
            &format_date(r.date),
            &opt_to_string(r.text),
            &opt_to_string(r.useful),
            &opt_to_string(r.funny),
            &opt_to_string(r.cool),
        ])?;

        count += 1;

        if count % 200_000 == 0 {
            wtr.flush()?;
            // println!("Converted {} rows...", count);
        }
    }

    wtr.flush()?;
    // println!("Conversion done: {} rows -> {}", count, output);

    println!("-conv_csv_review Total time: {:.2?}", total_start.elapsed());
    Ok(())
}
