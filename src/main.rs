use chrono::Local;
use std::time::Instant;

fn main() {
    let start_wall = Local::now();
    let start_instant = Instant::now();
    println!("Start time: {}", start_wall.format("%Y-%m-%d %H:%M:%S"));

    println!("Hello, worl222d!");

    let duration = start_instant.elapsed();
    let end_wall = Local::now();
    println!("End time: {}", end_wall.format("%Y-%m-%d %H:%M:%S"));
    println!("Elapsed: {:.7} seconds", duration.as_secs_f64());
}
