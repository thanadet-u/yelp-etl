use std::env;
use std::fs;
use de2025t1_a1_thanadet_u::utils;

fn main() -> Result<(), Box<dyn std::error::Error>> {

    let mut args = env::args().skip(1);
    let connstr = args.next().unwrap_or_else(|| "postgresql://user:password@localhost:5432/a1_db".into());
    let ccv = args.next().unwrap_or_else(||"./sql/constraint_validate.sql".into());
    // let idx = args.next().unwrap_or_else(||"./sql/indexes.sql".into());


    let clean_constraint_validate = fs::read_to_string(ccv)?;
    // let index = fs::read_to_string(idx)?;
    let mut client = utils::connect(&connstr)?;
    // println!("Connected to database");

    client.batch_execute(&clean_constraint_validate)?;
    println!("Cleaned and Validated Data");
    // client.batch_execute(&index)?;
    // println!("Created Index");
    Ok(())
}
