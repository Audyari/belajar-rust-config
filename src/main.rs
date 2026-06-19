use config::{Config, Environment, File, FileFormat};
use serde::Deserialize;

#[allow(dead_code)] // ← Tambahkan ini!
#[derive(Debug, Deserialize)]
struct AppConfig {
    name: String,
    version: String,
    debug: bool,
    database: DatabaseConfig,
    logging: LoggingConfig,
}

#[allow(dead_code)] // ← Tambahkan ini!
#[derive(Debug, Deserialize)]
struct DatabaseConfig {
    host: String,
    port: u16,
    name: String,
    username: String,
    password: String,
    pool_size: u32,
}

#[allow(dead_code)] // ← Tambahkan ini!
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

    println!("{:#?}", config);
}
