use config::{Config, Environment, File, FileFormat};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct AppConfig {
    name: String,
    version: String,
    debug: bool,
    database: DatabaseConfig,
    logging: LoggingConfig,
}
#[derive(Debug, Deserialize)]
struct DatabaseConfig {
    host: String,
    port: u16,
    name: String,
    username: String,
    password: String,
    pool_size: u32,
}
#[derive(Debug, Deserialize)]
struct LoggingConfig {
    level: String,
    file: String,
}

fn main() {
    let config: AppConfig = Config::builder()
        .add_source(
            File::with_name("config")
                .format(FileFormat::Toml)
                .required(false),
        )
        .add_source(Environment::with_prefix("APP"))
        .build()
        .unwrap()
        .try_deserialize()
        .unwrap();

    // Akses semua field langsung → hilang warning
    println!("Name: {}", config.name);
    println!("Version: {}", config.version);
    println!("Debug: {}", config.debug);
    println!("DB Host: {}", config.database.host);
    println!("DB Port: {}", config.database.port);
    println!("DB Name: {}", config.database.name);
    println!("DB Username: {}", config.database.username);
    println!("DB Password: {}", config.database.password);
    println!("DB Pool Size: {}", config.database.pool_size);
    println!("Log Level: {}", config.logging.level);
    println!("Log File: {}", config.logging.file);
}
