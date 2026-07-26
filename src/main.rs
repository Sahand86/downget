use crate::cli::build_cli;
use crate::download::chunked::download_chunked;
use crate::download::single::download_pro;
use chrono::{Local, NaiveDateTime};
use clap::ArgMatches;
use std::path::PathBuf;
use std::time::Duration;
use tokio::task::JoinSet;
use tokio::time::Instant;
use tokio::time::sleep_until;

mod checksum;
mod cli;
mod client;
mod download;
mod limiter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let matches = build_cli().get_matches();

    match matches.subcommand() {
        Some(("start", sub_matches)) => {
            handle_start(sub_matches).await?;
        }
        _ => {
            println!("Usage: downget <start|stop> [options]");
            eprintln!("{}", cli::build_cli().render_usage());
        }
    }

    Ok(())
}

async fn handle_start(sub_matches: &ArgMatches) -> anyhow::Result<()> {
    let proxy = sub_matches.get_one::<String>("proxy");
    let user = sub_matches.get_one::<String>("user").cloned();
    let token = sub_matches.get_one::<String>("token").cloned();
    let silent = sub_matches.get_flag("silent");
    let max_speed_str = sub_matches.get_one::<String>("max_speed").cloned();
    let max_speed = max_speed_str
        .as_deref()
        .map(|m| crate::limiter::parse_speed(m))
        .unwrap_or(Some(0)); // did not parse -> no limit
    let sha256_hash = sub_matches.get_one::<String>("sha256").cloned();
    let delete = sub_matches.get_flag("delete_on_fail");
    let schedule_str = sub_matches.get_one::<String>("schedule").cloned();
    let urls: Vec<String> = sub_matches
        .get_many::<String>("urls")
        .expect("urls required")
        .cloned()
        .collect();
    let outputs: Vec<String> = sub_matches
        .get_many::<String>("output_files")
        .map(|v| v.cloned().collect())
        .unwrap_or_default();

    let client = client::build_client(proxy)?;

    let mut tasks = JoinSet::new();

    for (i, url) in urls.into_iter().enumerate() {
        let output_path = if let Some(out) = outputs.get(i) {
            PathBuf::from(out)
        } else {
            let file_name = url.rsplit('/').next().unwrap_or("downloaded_file.bin");
            PathBuf::from(file_name)
        };

        let client_clone = client.clone();
        let silent_clone = silent;
        let user_clone = user.clone();
        let token_clone = token.clone();
        let max_speed_clone = max_speed.unwrap_or(0);
        let sha256_clone = sha256_hash.clone();
        let delete_clone = delete;
        let schedule_clone = schedule_str.clone();

        tasks.spawn(async move {
            if let Some(time_str) = &schedule_clone {
                match NaiveDateTime::parse_from_str(time_str, "%Y-%m-%d %H:%M:%S") {
                    Ok(target_time) => {
                        let now = Local::now().naive_local();

                        if target_time > now {
                            let duration = (target_time - now).to_std().unwrap();

                            if !silent_clone {
                                println!("⏳ Scheduled download for {} (waiting {:?})", url, duration);
                            }

                            sleep_until(Instant::now() + duration).await;
                        } else {
                            eprintln!("⚠️ Scheduled time for {} is in past. Starting immediately.", url);
                        }
                    }
                    Err(_) => {
                        eprintln!("❌ Invalid datetime format for {}. Use YYYY-MM-DD HH:MM:SS. Starting immediately.", url);
                    }
                }
            }
            // retry
            let max_retries = 4;
            let mut attempt = 0;

            loop {
                attempt += 1;

                let should_chunk = check_server_supports_range(&client_clone, &url).await;

                let result = if let Some(total_size) = should_chunk {
                    if total_size > 1_000_000 {
                        println!(
                            "Starting chunked download for {} (Size: {} bytes)",
                            url, total_size
                        );
                        download_chunked(&client_clone, &url, &output_path, total_size, 4).await
                    } else {
                        // file is small for chunked download
                        download_pro(
                            &client_clone,
                            &url,
                            &output_path,
                            silent_clone,
                            user_clone.clone(),
                            token_clone.clone(),
                            max_speed_clone,
                        )
                        .await
                    }
                } else {
                    download_pro(
                        &client_clone,
                        &url,
                        &output_path,
                        silent_clone,
                        user_clone.clone(),
                        token_clone.clone(),
                        max_speed_clone,
                    )
                    .await
                };

                match result {
                    Ok(_) => {
                        break;
                    }
                    Err(e) => {
                        if attempt > max_retries {
                            eprintln!(
                                "Error downloading {} after {} retries: {}",
                                url, max_retries, e
                            );
                            break;
                        }
                        // Exponential Backoff
                        let delay = 2_u64.pow(attempt);
                        if !silent_clone {
                            eprintln!(
                                "Attempt {}/{} failed: {}. Retrying in {}s...",
                                attempt, max_retries, e, delay
                            );
                        }
                        tokio::time::sleep(Duration::from_secs(delay)).await;
                    }
                }
            }

            if let Some(expected_hash) = sha256_clone {
                if !silent {
                    println!("Verifying SHA-256 checksum for {}...", url);
                }
                match checksum::verify_sha256(&output_path, &expected_hash).await {
                    Ok(_) => {
                        if !silent_clone {
                            println!("✅ Checksum verified successfully for {}", url);
                        }
                    }
                    Err(e) => {
                        eprintln!("❌ Checksum failed for {}: {}", url, e);
                        if delete_clone {
                            let _ = tokio::fs::remove_file(&output_path).await;
                        }
                    }
                }
            }
        });
    }

    while let Some(_res) = tasks.join_next().await {}

    println!("All downloads completed");
    Ok(())
}

async fn check_server_supports_range(client: &reqwest::Client, url: &str) -> Option<u64> {
    let resp = client.head(url).send().await.ok()?;

    if !resp.status().is_success() {
        return None;
    }

    let support_range = resp
        .headers()
        .get("accept-ranges")
        .map(|val| val.to_str().unwrap_or("").eq_ignore_ascii_case("bytes"))
        .unwrap_or(false);

    if support_range {
        resp.content_length()
    } else {
        None
    }
}
