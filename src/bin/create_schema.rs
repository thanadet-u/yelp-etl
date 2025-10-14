use std::env;
use std::fs;
use de2025t1_a1_thanadet_u::connect_db;

fn main() -> Result<(), Box<dyn std::error::Error>> {

    let mut args = env::args().skip(1);
    let connstr = args.next().unwrap_or_else(|| "postgresql://user:password@localhost:5432/a1_db".into());
    let schema_file = args.next().unwrap_or_else(||"./sql/create_schema.sql".into());

    let ddl = fs::read_to_string(schema_file)?;
    let mut client = connect_db::connect(&*connstr)?;
    println!("Connected to database");

    client.batch_execute(&ddl)?;
    println!("Created schema");
    Ok(())
}
