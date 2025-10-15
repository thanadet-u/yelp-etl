use std::{env, fs};
use de2025t1_a1_thanadet_u::utils;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let sql_path = args.next().unwrap_or_else(|| "./sql/part2_queries.sql".into());
    let connstr  = args.next().unwrap_or_else(|| "postgresql://user:password@localhost:5432/a1_db".into());

    let mut client = utils::connect(&connstr)?;

    let ddl = fs::read_to_string(sql_path)?;
    client.batch_execute(&ddl)?;

    Ok(())
}
