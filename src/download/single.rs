use anyhow::{Context, Result};
use futures_util::StreamExt;
use indicatif::{ProgressBar, ProgressStyle};
use std::path::Path;
use std::time::Duration;
use tokio::fs;
use tokio::io::{AsyncWriteExt, BufWriter};

const DISK_BUFFER_SIZE: usize = 1024 * 1024; // 1MG

pub async fn download_pro(
    client: &reqwest::Client,
    url: &str,
    output: &Path,
    silent: bool,
    user: Option<String>,
    token: Option<String>,
    max_speed: u64,
) -> Result<()> {
    // check if it already exists (resume)
    let mut existing_size: u64 = 0;
    if output.exists() {
        existing_size = fs::metadata(output)
            .await
            .with_context(|| format!("failed to read metadata for {}", output.display()))?
            .len();
    }

    // request with Range
    let mut request = client.get(url);

    // auth
    if let Some(u) = user {
        let parts: Vec<&str> = u.splitn(2, ':').collect();
        if parts.len() == 2 {
            request = request.basic_auth(parts[0], Some(parts[1]));
        } else {
            anyhow::bail!(
                "The \"basic authentication\" format is not correct. e.g, user:password, user:"
            );
        }
    }
    if let Some(t) = token {
        request = request.bearer_auth(t);
    }

    if existing_size > 0 {
        request = request.header("Range", format!("bytes={}-", existing_size));
    }

    let resp = request
        .send()
        .await
        .with_context(|| format!("failed to request {url}"))?;

    // Check to see if it supports partial content
    let is_resuming = resp.status() == reqwest::StatusCode::PARTIAL_CONTENT; // 206

    if let Some(total_len) = resp.content_length() {
        if is_resuming && total_len == existing_size {
            // no new data to download
            return Ok(());
        }
    }

    let resp = resp.error_for_status()?;

    // build directory if needed
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent).await?;
    }

    // creating progress bar
    let total_size = if is_resuming {
        // if resume -> 'content_length()' is the remaning data
        // total = data we already have + remaining
        existing_size + resp.content_length().unwrap_or(0)
    } else {
        resp.content_length().unwrap_or(0)
    };

    let bar = make_progress_bar(Some(total_size), silent);
    if is_resuming {
        bar.inc(existing_size); // update the progress bar with existing data
    }

    // ۶) open (or create) file + BufWriter
    let file = if is_resuming {
        // open the file and add new data (append)
        fs::OpenOptions::new()
            .append(true)
            .open(output)
            .await
            .with_context(|| format!("failed to open existing file {}", output.display()))?
    } else {
        // create new file
        fs::File::create(output)
            .await
            .with_context(|| format!("failed to create {}", output.display()))?
    };

    // file -> BufWriter (1MG)
    let mut writer = BufWriter::with_capacity(DISK_BUFFER_SIZE, file);

    let mut limiter = crate::limiter::RateLimiter::new(max_speed);

    // reading the data
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        writer.write_all(&chunk).await?; // write on buffer
        bar.inc(chunk.len() as u64);

        limiter.throttle(chunk.len() as u64).await;
    }

    // write the whole buffer on disk
    writer.flush().await?;

    bar.finish_and_clear();

    if !silent {
        println!("saved: {}", output.display());
    }

    Ok(())
}

fn make_progress_bar(total: Option<u64>, silent: bool) -> ProgressBar {
    if silent {
        return ProgressBar::hidden();
    }
    match total {
        Some(len) => {
            let bar = ProgressBar::new(len);
            bar.set_style(
                ProgressStyle::with_template(
                    "{bar:40.cyan/blue} {bytes}/{total_bytes} ({bytes_per_sec}, ETA: {eta})",
                )
                .unwrap(),
            );
            // for the time when we reach sleep
            bar.enable_steady_tick(Duration::from_millis(100));
            bar
        }
        None => {
            let bar = ProgressBar::new_spinner();
            bar.set_style(ProgressStyle::with_template("{spinner} {bytes} downloaded").unwrap());
            bar.enable_steady_tick(Duration::from_millis(100));
            bar
        }
    }
}
