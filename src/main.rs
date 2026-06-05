use config::{Config, Environment};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct AppConfig {
    port: u16,
    debug: Option<bool>,
}

fn main() {
    // Baca environment variable dengan prefix "APP"
    let settings = Config::builder()
        .set_default("port", 8080) // ← Hapus ?
        .unwrap() // ← Tambah unwrap()
        .add_source(Environment::with_prefix("APP"))
        .build()
        .unwrap();

    let config: AppConfig = settings.try_deserialize().unwrap();

    println!("Port dari environment: {}", config.port);
    println!("Debug: {:?}", config.debug);
}
