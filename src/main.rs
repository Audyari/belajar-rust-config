use config::Config;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct AppConfig {
    name: String,
    port: u16,
    debug: bool,
    log_level: String,
}

fn main() {
    // Baca dari FILE, bukan hardcode!
    let settings = Config::builder()
        .add_source(config::File::with_name("config/default"))
        .add_source(config::File::with_name("config/development").required(false))
        .add_source(config::Environment::with_prefix("APP"))
        .build()
        .unwrap();

    let config: AppConfig = settings.try_deserialize().unwrap();

    // Sekarang config bisa diubah tanpa compile ulang!
    println!("Running {} on port {}", config.name, config.port);
    println!("Debug: {}", config.debug);
    println!("log_level: {}", config.log_level);
}
