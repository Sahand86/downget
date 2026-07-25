use std::time::Duration;
use tokio::time::Instant;

pub struct RateLimiter {
    max_bytes_per_sec: u64,
    bytes_received: u64,
    last_check: Instant,
}

impl RateLimiter {
    pub fn new(max_bytes_per_sec: u64) -> Self {
        Self {
            max_bytes_per_sec,
            bytes_received: 0,
            last_check: Instant::now(),
        }
    }
    // this function will be called after every chunk received
    pub async fn throttle(&mut self, bytes_read: u64) {
        if self.max_bytes_per_sec == 0 {
            return; // no limit
        }

        self.bytes_received += bytes_read;
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_check);
        // if 1 sec has passed we will check:
        if elapsed >= Duration::from_secs(1) {
            if self.bytes_received < self.max_bytes_per_sec {
                self.last_check = now;
                self.bytes_received = 0;
                return;
            }
            let excess_bytes = self.bytes_received - self.max_bytes_per_sec;
            let sleep_time =
                Duration::from_micros((excess_bytes * 1_000_000) / self.max_bytes_per_sec);
            tokio::time::sleep(sleep_time).await;

            // reset
            self.last_check = Instant::now();
            self.bytes_received = 0;
        }
    }
}
pub fn parse_speed(s: &str) -> Option<u64> {
    let s = s.trim().to_uppercase();
    let multiplier = if s.ends_with('K') {
        1024
    } else if s.ends_with('M') {
        1024 * 1024
    } else {
        1
    };

    let num_str = s.trim_end_matches('K').trim_end_matches('M');
    num_str.parse::<u64>().ok().map(|n| n * multiplier)
}
