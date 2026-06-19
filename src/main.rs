// Baris 1: Import library
use config::{Config, Environment}; // Config untuk builder
use std::env; // Untuk env::set_var

// Baris 2-4: Main function
fn main() {
    // Set environment variable
    unsafe {
        env::set_var("DB_HOST", "localhost");
        env::set_var("DB_PORT", "5432");
        env::set_var("DB_USER", "eko");
        env::set_var("DB_PASSWORD", "rahasia");
    }

    // Build config (tanpa deserialize ke struct)
    let config = Config::builder()
        .add_source(Environment::default()) // ← Ambil semua env
        .build()
        .unwrap();

    // Ambil nilai dengan get_string() dan get_int()
    println!(
        "DB_HOST: {}, DB_PORT: {}, DB_USER: {}, DB_PASSWORD: {}",
        config.get_string("db_host").unwrap(), // ← get_string
        config.get_int("db_port").unwrap(),    // ← get_int
        config.get_string("db_user").unwrap(), // ← get_string
        config.get_string("db_password").unwrap()  // ← get_string
    );
}
