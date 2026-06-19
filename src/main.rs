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
                .format(FileFormat::Yaml)
                .required(false),
        )
        .add_source(Environment::with_prefix("APP"))
        .build()
        .unwrap()
        .try_deserialize()
        .unwrap();

    println!("Name: {}", config.name);
    println!("Version: {}", config.version);
    println!("Debug: {}", config.debug);
    println!("Database:");
    println!("  Host: {}", config.database.host);
    println!("  Port: {}", config.database.port);
    println!("  Name: {}", config.database.name);
    println!("  Username: {}", config.database.username);
    println!("  Password: {}", config.database.password);
    println!("  Pool Size: {}", config.database.pool_size);
    println!("Logging:");
    println!("  Level: {}", config.logging.level);
    println!("  File: {}", config.logging.file);
}
