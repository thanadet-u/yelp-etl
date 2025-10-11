use serde::Deserialize;
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(Debug, Deserialize)]
struct CheckinJson {
    business_id: String,
    date: String,
}

fn format_date_array(date: String) -> String {
    let dates: Vec<&str> = date.split(", ").collect();
    let date_parts: Vec<&str> = dates.iter()
        .map(|&date_time| &date_time[..10])
        .collect();
    date_parts.join(",")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let input = args
        .next()
        .unwrap_or_else(|| "./Yelp-JSON/yelp_dataset/yelp_academic_dataset_checkin.json".into());
    let output = args.next().unwrap_or_else(|| "./checkin.csv".into());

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
        if line.trim().is_empty() {
            continue;
        }

        let c: CheckinJson = serde_json::from_str(&line)?;

        wtr.write_record(&[
            &c.business_id,
            &format_date_array(c.date),
        ])?;

        count += 1;

        if count % 100_000 == 0 {
            wtr.flush()?;
            // println!("Converted {} rows...", count);
        }
    }

    wtr.flush()?;
    println!("Conversion done: {} rows -> {} ", count, output);
    Ok(())
}
