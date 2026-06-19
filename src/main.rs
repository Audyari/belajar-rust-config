use config::{Config, Environment, File};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct AppConfig {
    name: String,
    database: DatabaseConfig, // ← Struct di dalam struct
}

#[derive(Debug, Deserialize)]
struct DatabaseConfig {
    host: String,
    port: u16,
    name: String,
    username: String,
    password: String,
}

fn main() {
    let config: AppConfig = Config::builder()
        .add_source(File::with_name("config").required(false)) // ← Load config.json
        .add_source(Environment::with_prefix("APP")) // ← Override dengan ENV
        .build()
        .unwrap()
        .try_deserialize()
        .unwrap();

    // Akses semua field
    println!("Name: {}", config.name);
    println!("DB Host: {}", config.database.host);
    println!("DB Port: {}", config.database.port);
    println!("DB Name: {}", config.database.name);
    println!("DB Username: {}", config.database.username);
    println!("DB Password: {}", config.database.password);
}
