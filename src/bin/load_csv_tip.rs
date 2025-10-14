use std::fs::File;
use std::io::{BufReader, copy};
use std::env;
use de2025t1_a1_thanadet_u::connect_db;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let start_time = std::time::Instant::now();
    // println!("load_csv_tip");
    let mut args = env::args().skip(1);
    let csv_path = args.next().unwrap_or_else(|| "./csv/tip.csv".into());
    let connstr = args.next().unwrap_or_else(|| "postgresql://user:password@localhost:5432/a1_db".into());

    // println!("CSV file: {}", csv_path);
    // println!("DB conn:  {}", connstr);


    let mut client = connect_db::connect(&connstr)?;
    // println!("Connected to DB");

    let copy_sql = "\
        COPY yelp.tip \
        (text, date, compliment_count, business_id, user_id) \
        FROM STDIN WITH (FORMAT csv, NULL '')";

    let mut sink = client.copy_in(copy_sql)?;
    // println!("COPY started");

    let mut csv_file = BufReader::with_capacity(1 * 1024 * 1024, File::open(&csv_path)?);

    copy(&mut csv_file, &mut sink)?;

    sink.finish()?;
    println!("--load_csv_tip time taken: {:.2?}", start_time.elapsed());

    // println!("COPY finished");
    Ok(())
}
