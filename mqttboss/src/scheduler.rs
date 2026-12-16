use croner::parser::{CronParser, Seconds};
use jiff::Timestamp;
use std::time::Duration;
use time::OffsetDateTime;

/// Sleep until the next occurrence of `pattern` (UTC), then run `job`, forever.
fn run_cron(pattern: &str, job: impl Fn() + Send + 'static) -> std::thread::JoinHandle<()> {
    let cron = CronParser::builder()
        .seconds(Seconds::Optional)
        .build()
        .parse(pattern)
        .expect("Failed to parse cron pattern");
    std::thread::spawn(move || loop {
        let now = Timestamp::now().in_tz("UTC").expect("UTC zone");
        let next = cron
            .find_next_occurrence(&now, false)
            .expect("Failed to find next occurrence");
        let wait = next.timestamp().as_millisecond() - now.timestamp().as_millisecond();
        std::thread::sleep(Duration::from_millis(wait.max(0) as u64));
        job();
    })
}

#[allow(dead_code)]
fn scheduler() {
    // Runs every 10 seconds
    run_cron("*/10 * * * * *", || {
        println!("Job executed at: {}", OffsetDateTime::now_utc());
    });

    // Runs every minute
    run_cron("0 * * * * *", || {
        println!("Every minute job executed!");
    });

    std::thread::sleep(Duration::from_secs(1));
}
