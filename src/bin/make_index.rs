use std::fs;
use de2025t1_a1_thanadet_u::utils;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let files = vec![
        "./sql/index/business_index.sql",
        "./sql/index/review_index.sql",
        "./sql/index/elite_year_index.sql",
        "./sql/index/tip_index.sql",
    ];

    let mut client = utils::connect("postgresql://user:password@localhost:5432/a1_db")?;
    client.batch_execute("SET search_path TO yelp")?;

    client.batch_execute("
    SET search_path TO yelp;
    SET maintenance_work_mem = '2GB';
    SET work_mem = '128MB';
")?;

    for f in files {
        println!("Running {}", f);
        let sql = fs::read_to_string(f)?;
        client.batch_execute(&sql)?;
    }

    Ok(())
}
