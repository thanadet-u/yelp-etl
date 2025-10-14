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
