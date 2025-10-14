use serde::Deserialize;
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::time::Instant;

#[derive(Debug, Deserialize)]
struct TipJson {
    text: Option<String>,
    date: Option<String>,
    compliment_count: Option<u32>,
    business_id: String,
    user_id: String,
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
    // println!("conv_csv_tip");
    let mut args = env::args().skip(1);
    let input = args
        .next()
        .unwrap_or_else(|| "./Yelp-JSON/yelp_dataset/yelp_academic_dataset_tip.json".into());
    let output = args.next().unwrap_or_else(|| "./csv/tip.csv".into());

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

        let t: TipJson = serde_json::from_str(&line)?;

        wtr.write_record(&[
            &opt_to_string(t.text),
            &format_date(t.date),
            &opt_to_string(t.compliment_count),
            &t.business_id,
            &t.user_id,
        ])?;

        count += 1;

        if count % 100_000 == 0 {
            wtr.flush()?;
            // println!("Converted {} rows...", count);
        }
    }

    wtr.flush()?;
    // println!("Conversion done: {} rows -> {}", count, output);
    println!("-conv_csv_tip Total time: {:.2?}", total_start.elapsed());
    Ok(())
}
