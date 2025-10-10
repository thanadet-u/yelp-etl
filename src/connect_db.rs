use postgres::{Client, NoTls};

pub fn connect(connstr: &str) -> Result<Client, postgres::Error> {
    Client::connect(connstr, NoTls)
}
