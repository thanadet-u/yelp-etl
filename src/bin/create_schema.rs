// use std::env;
use std::fs;
use de2025t1_a1_thanadet_u::connect_db;

fn main() -> Result<(), Box<dyn std::error::Error>> {

    // use script to run it later
    // let args: Vec<String> = env::args().collect();
    // if args.len() != 3 {
    //     eprintln!("Usage: create_scheme <CONN_STR> <schema.sql>");
    //     std::process::exit(1)
    // }

    // let connstr = &args[1];
    // let schema_file = &args[2];

    let connstr = "postgresql://user:password@localhost:5432/a1_db";
    let schema_file = "./sql/create_schema.sql";

    let ddl = fs::read_to_string(schema_file)?;
    println!("{}", ddl);
    let mut client = connect_db::connect(connstr)?;

    client.batch_execute(&ddl)?;
    println!("schema {}", schema_file);
    Ok(())
}
// use std::env;
// use std::fs;
// use de2025t1_a1_thanadet_u::connect_db;
//
// fn main() -> Result<(), Box<dyn std::error::Error>> {
//     let connstr = "postgresql://user:password@localhost:5432/a1_db";
//     let schema_file = "./sql/create_schema.sql";
//
//     let ddl = fs::read_to_string(schema_file)?;
//     println!("DDL to execute: {}", ddl);
//
//     let mut client = connect_db::connect(connstr)?;
//     println!("Connected to the database successfully.");
//
//     match client.batch_execute(&ddl) {
//         Ok(_) => println!("Schema executed successfully."),
//         Err(e) => eprintln!("Failed to execute schema: {}", e),
//     }
//
//     println!("Schema file: {}", schema_file);
//     Ok(())
// }
