use de2025t1_a1_thanadet_u::utils;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let connstr = "postgresql://user:password@localhost:5432/a1_db";
    let mut client = utils::connect(connstr)?;

    println!("-----------------------------------------------------still there");
    let still_there_time = std::time::Instant::now();
    utils::call_still_there(&mut client, "CA")?;
    println!("---still there time taken: {:.2?}", still_there_time.elapsed());
    println!("-----------------------------------------------------top reviews");
    let top_reviews_time = std::time::Instant::now();
    utils::call_top_reviews(&mut client, "Pns2l4eNsfO8kk83dixA6A")?;
    println!("---top reviews time taken: {:.2?}", top_reviews_time.elapsed());
    println!("--------------------------------------------------average rating");
    let average_rating_time = std::time::Instant::now();
    utils::call_average_rating(&mut client, "qVc8ODYU5SZjKXVBgXdI7w")?;
    println!("---average rating time taken: {:.2?}", average_rating_time.elapsed());
    println!("--------------------------------------------top business in city");
    let top_business_in_city_time = std::time::Instant::now();
    utils::call_top_business_in_city(&mut client, "Philadelphia", 5, 5)?;
    println!("---top business in city time taken: {:.2?}", top_business_in_city_time.elapsed());
    println!("------------------------------------------------------high fives");
    let high_fives_time = std::time::Instant::now();
    utils::call_high_fives(&mut client, "Philadelphia", 5)?;
    println!("---high fives time taken: {:.2?}", high_fives_time.elapsed());
    println!("----------------------------------------------------------------");

    Ok(())
}
