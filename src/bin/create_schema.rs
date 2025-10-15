use std::env;
use std::fs;
use de2025t1_a1_thanadet_u::utils;

fn main() -> Result<(), Box<dyn std::error::Error>> {

    let mut args = env::args().skip(1);
    let connstr = args.next().unwrap_or_else(|| "postgresql://user:password@localhost:5432/a1_db".into());
    let schema_file = args.next().unwrap_or_else(||"./sql/create_schema.sql".into());

    let reset = "DROP SCHEMA IF EXISTS yelp CASCADE; CREATE SCHEMA yelp;";

    let ddl = fs::read_to_string(schema_file)?;
    let mut client = utils::connect(&connstr)?;
    println!("Connected to database");
    client.batch_execute(reset).expect("Cannot reset the database");
    println!("Reset database");
    client.batch_execute(&ddl)?;
    println!("Created schema");
    Ok(())
}
