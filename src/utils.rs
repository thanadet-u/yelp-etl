use postgres::{Client, NoTls};
pub fn connect(connstr: &str) -> Result<Client, postgres::Error> {
    Client::connect(connstr, NoTls)

}

pub fn format_date(date: Option<String>) -> String {
    date.as_ref() // Option<String> to Option<&String>
        .and_then(|s| s.split_whitespace().next())
        .map(str::to_string)
        .unwrap_or_default()
}


pub fn opt_to_string<T: ToString>(opt: Option<T>) -> String {
    opt.map(|v| v.to_string()).unwrap_or_default()
}


pub fn call_still_there(client: &mut postgres::Client, state_code: &str) -> Result<(), Box<dyn std::error::Error>> {
    client.execute("SET search_path TO yelp", &[])?;
    let rows = client.query(
        "SELECT business_id, name, full_address, latitude, longitude, stars FROM still_there($1)",
        &[&state_code],
    )?;

    for r in rows {
        let bid: String = r.get(0);
        let name: String = r.get(1);
        let addr: String = r.get(2);
        let lat: f64 = r.get(3);
        let lon: f64 = r.get(4);
        let stars: f32 = r.get(5); // function returns REAL -> f32
        println!("{bid}, {name}, {addr}, ({lat:.5},{lon:.5}), {stars}*");
    }
    Ok(())
}

pub fn call_top_reviews(client: &mut postgres::Client, b_id: &str) -> Result<(), Box<dyn std::error::Error>> {

    client.execute("SET search_path TO yelp", &[])?;
    let rows = client.query(
        "SELECT user_id, name, stars, text FROM top_reviews($1)",
        &[&b_id],
    )?;

    for r in rows {
        let user_id: String = r.get(0);
        let name: String = r.get(1);
        let stars: i32 = r.get(2);
        let text: String = r.get(3);
        println!("{user_id}, {name}, {stars}*, {text}");
    }
    Ok(())
}

pub fn call_average_rating(
    client: &mut postgres::Client,
    u_id: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    // Do this once at startup instead of every call, but fine here.
    client.batch_execute("SET search_path TO yelp")?;

    let rows = client.query(
        "SELECT name, avg_rating FROM average_rating($1)",
        &[&u_id],
    )?;

    if let Some(row) = rows.first() {
        let name: String = row.get("name");
        let avg: f32     = row.get("avg_rating"); // REAL -> f32
        println!("{name}, {avg:.2}");
    } else {
        println!("avg rating for {u_id}: NO DATA");
    }
    Ok(())
}

pub fn call_top_business_in_city(
    client: &mut postgres::Client,
    city: &str,
    elite_cnt: i32,
    top_cnt: i32,
) -> Result<(), Box<dyn std::error::Error>> {

    client.execute("SET search_path TO yelp", &[])?;
    let rows = client.query(
        "SELECT business_id, name, full_address, review_count, stars, elite_review_count
         FROM topBusiness_in_city($1, $2, $3)",
        &[&city, &elite_cnt, &top_cnt],
    )?;

    for r in rows {
        let bid: String = r.get("business_id");
        let name: String = r.get("name");
        let addr: String = r.get("full_address");
        let rc: i32 = r.get("review_count");
        let stars: f32 = r.get("stars");
        let elite: i32 = r.get("elite_review_count");
        println!("{elite} elite | {stars:.1}★ | {name} [{bid}] | reviews={rc} | {addr}");
    }
    Ok(())
}

pub fn call_high_fives(
    client: &mut postgres::Client,
    city: &str,
    top_count: i32,
) -> Result<(), Box<dyn std::error::Error>> {
    client.execute("SET search_path TO yelp", &[])?;
    let rows = client.query(
        // cast NUMERIC -> float8 for easy Rust mapping
        "SELECT business_id, name, full_address, review_count, stars,
                (five_star_percentage)::float8 AS five_pct,
                (two_plus_star_percentage)::float8 AS two_plus_pct
         FROM high_fives($1, $2)",
        &[&city, &top_count],
    )?;

    for r in rows {
        let bid: String = r.get("business_id");
        let name: String = r.get("name");
        let addr: String = r.get("full_address");
        let rc: i32 = r.get("review_count");
        let stars: f32 = r.get("stars");
        let five_pct: f64 = r.get("five_pct");
        let two_plus_pct: f64 = r.get("two_plus_pct");

        println!(
            "{stars:.1}★ | {name} [{bid}] | reviews={rc} | 5★={five_pct:.2}% | ≥2★={two_plus_pct:.2}% | {addr}"
        );
    }
    Ok(())
}
