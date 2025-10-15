use serde::Deserialize;
use serde_json::Value;
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::time::Instant;
use de2025t1_a1_thanadet_u::utils;

#[derive(Debug, Deserialize)]
struct BusinessJson {
    business_id: String,
    name: Option<String>,
    address: Option<String>,
    city: Option<String>,
    state: Option<String>,
    postal_code: Option<String>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    stars: Option<f32>,
    review_count: Option<i32>,
    is_open: Option<i32>,
    attributes: Option<Value>,
    categories: Option<String>,
    hours: Option<Value>,
}

fn normalize_state(state: Option<String>) -> Option<String> {
    state.and_then(|s| {
        let trimmed = s.trim();
        // Only keep states that are exactly 2 characters
        if trimmed.len() == 2 {
            Some(trimmed.to_uppercase()) // Also convert to uppercase for consistency
        } else {
            None // Filter out states that are not 2 characters
        }
    })
}
fn is_empty_field(field: &Option<String>) -> bool {
    match field {
        Some(s) => s.trim().is_empty(),
        None => true,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let total_start = Instant::now();
    // println!("conv_csv_business");
    let mut args = env::args().skip(1);
    let input = args
        .next()
        .unwrap_or_else(|| "./Yelp-JSON/yelp_dataset/yelp_academic_dataset_business.json".into());
    let output = args.next().unwrap_or_else(|| "./csv/businesses.csv".into());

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

        let b: BusinessJson = serde_json::from_str(&line)?;
        if is_empty_field(&b.name) || is_empty_field(&b.address) || is_empty_field(&b.city) {
            continue; // Skip this record
        }

        wtr.write_record([
            &b.business_id,
            &utils::opt_to_string(b.name),
            &utils::opt_to_string(b.address),
            &utils::opt_to_string(b.city),
            &utils::opt_to_string(normalize_state(b.state)),
            &utils::opt_to_string(b.postal_code),
            &utils::opt_to_string(b.latitude),
            &utils::opt_to_string(b.longitude),
            &utils::opt_to_string(b.stars),
            &utils::opt_to_string(b.review_count),
            &utils::opt_to_string(b.is_open),
            &utils::opt_to_string(b.attributes),
            &utils::opt_to_string(b.categories),
            &utils::opt_to_string(b.hours),
        ])?;

        count += 1;

        if count % 100_000 == 0 {
            wtr.flush()?;
            // println!("Converted {} rows...", count);
        }
    }

    wtr.flush()?;
    // println!("Conversion done: {} rows -> {} ", count, output);
    println!("-conv_csv_business Total time: {:.2?}", total_start.elapsed());
    Ok(())
}
