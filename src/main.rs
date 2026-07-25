use std::path::PathBuf;

use crate::cli::build_cli;
use crate::download::single::download_pro;
use clap::ArgMatches;
use tokio::task::JoinSet;

mod cli;
mod client;
mod download;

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

        tasks.spawn(async move {
            if let Err(e) = download_pro(
                &client_clone,
                &url,
                &output_path,
                silent_clone,
                user_clone,
                token_clone,
            )
            .await
            {
                eprintln!("Error downloading {}: {}", url, e);
            }
        });
    }

    while let Some(_res) = tasks.join_next().await {}

    println!("All downloads completed");
    Ok(())
}
