use std::env;
use std::fs;
use de2025t1_a1_thanadet_u::utils;

fn main() -> Result<(), Box<dyn std::error::Error>> {

    let mut args = env::args().skip(1);
    let connstr = args.next().unwrap_or_else(|| "postgresql://user:password@localhost:5432/a1_db".into());
    let schema_file = args.next().unwrap_or_else(||"./sql/clean_up.sql".into());

    let ddl = fs::read_to_string(schema_file)?;
    let mut client = utils::connect(&connstr)?;
    // println!("Connected to database");
    let start_time = std::time::Instant::now();
    client.batch_execute(&ddl)?;
    println!("---clean_up time taken: {:.2?}", start_time.elapsed());
    Ok(())
}
