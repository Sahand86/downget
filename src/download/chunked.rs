use futures_util::StreamExt;
use indicatif::{ProgressBar, ProgressStyle};
use std::io::SeekFrom;
use std::sync::Arc;
use tokio::fs;
use tokio::io::{AsyncSeekExt, AsyncWriteExt, BufWriter};
use tokio::sync::Mutex;

const DISK_BUFFER_SIZE: usize = 1024 * 1024; // 1MG

pub async fn download_chunked(
    client: &reqwest::Client,
    url: &str,
    output: &std::path::Path,
    total_size: u64,
    num_connections: u32,
) -> anyhow::Result<()> {
    let file = tokio::fs::File::create(output).await?;
    file.set_len(total_size).await?;

    let bar = ProgressBar::new(total_size);
    bar.set_style(
        ProgressStyle::with_template(
            "{bar:40.cyan/blue} {bytes}/{total_bytes} ({bytes_per_sec}, ETA: {eta})",
        )
        .unwrap(),
    );
    let shared_bar = Arc::new(Mutex::new(bar));

    let chunk_size = total_size / num_connections as u64;
    let remainder = total_size % num_connections as u64;

    let mut tasks = tokio::task::JoinSet::new();

    for i in 0..num_connections {
        let start = i as u64 * chunk_size;
        let end = if i == num_connections - 1 {
            // last one
            start + chunk_size + remainder - 1
        } else {
            start + chunk_size - 1
        };

        // copy data for tasks
        let client_clone = client.clone();
        let url_clone = url.to_string();
        let output_clone = output.to_path_buf();
        let bar_clone = Arc::clone(&shared_bar);

        tasks.spawn(async move {
            // download logic for every task
            // send range header
            // write on disk
            // update bar
            // this part will be updated
            let resp = client_clone
                .get(&url_clone)
                .header("Range", format!("bytes={}-{}", start, end))
                .send()
                .await?
                .error_for_status()?;

            let mut file = fs::OpenOptions::new()
                .write(true)
                .open(&output_clone)
                .await?;
            file.seek(SeekFrom::Start(start)).await?;

            let mut writer = BufWriter::with_capacity(DISK_BUFFER_SIZE, file);

            let mut stream = resp.bytes_stream();
            while let Some(chunk) = stream.next().await {
                let chunk = chunk?;
                writer.write_all(&chunk).await?;

                let bar_guard = bar_clone.lock().await;
                bar_guard.inc(chunk.len() as u64);
            }

            writer.flush().await?;
            Ok::<(), anyhow::Error>(())
        });
    }

    while let Some(res) = tasks.join_next().await {
        res??;
    }

    shared_bar.lock().await.finish_and_clear();
    println!("Chunked download completed!");

    Ok(())
}
