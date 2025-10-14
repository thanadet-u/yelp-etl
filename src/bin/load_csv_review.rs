use std::fs::File;
use std::io::{BufReader, copy};
use std::env;
use de2025t1_a1_thanadet_u::connect_db;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let start_time = std::time::Instant::now();
    // println!("load_csv_review");
    let mut args = env::args().skip(1);
    let csv_path = args.next().unwrap_or_else(|| "./csv/review.csv".into());
    let connstr = args.next().unwrap_or_else(|| "postgresql://user:password@localhost:5432/a1_db".into());
    let copy_sql = args.next().unwrap_or_else(|| "\
        COPY yelp.review \
        (review_id, user_id, business_id, stars, date, text, useful, funny, cool) \
        FROM STDIN WITH (FORMAT csv, NULL '')".into());

    // println!("CSV file: {}", csv_path);
    // println!("DB conn:  {}", connstr);

    let mut client = connect_db::connect(&connstr)?;
    // println!("Connected to DB.");

    let mut sink = client.copy_in(&copy_sql)?;
    // println!("COPY started.");

    let mut csv_file = BufReader::with_capacity(1 * 1024 * 1024, File::open(&csv_path)?);

    copy(&mut csv_file, &mut sink)?;

    sink.finish()?;

    // println!("COPY finished");
    println!("--load_csv_review time taken: {:.2?}", start_time.elapsed());
    Ok(())
}
