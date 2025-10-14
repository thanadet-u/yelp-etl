use std::env;
use std::fs;
use de2025t1_a1_thanadet_u::connect_db;

fn main() -> Result<(), Box<dyn std::error::Error>> {

    let time_start = std::time::Instant::now();

    let mut args = env::args().skip(1);
    let connstr = "postgresql://user:password@localhost:5432/a1_db";
    let ccv = args.next().unwrap();

    // println!("CCV file: {}", ccv);
    let sql_file = ccv.clone();

    let clean_constraint_validate = fs::read_to_string(ccv)?;
    let mut client = connect_db::connect(&*connstr)?;
    // println!("Connected to database");

    client.batch_execute(&clean_constraint_validate)?;
    println!("{} {}", sql_file, time_start.elapsed().as_secs_f32());
    Ok(())
}
