use anyhow::{Context, bail};
use sha2::{Digest, Sha256};
use tokio::fs;
use tokio::io::AsyncReadExt;

pub async fn verify_sha256(file_path: &std::path::Path, expected_hash: &str) -> anyhow::Result<()> {
    let mut file = fs::File::open(file_path)
        .await
        .with_context(|| format!("Failed to open file for hashing: {}", file_path.display()))?;

    let mut hasher = Sha256::new();

    // 8KB buffer (to prevent OOM)
    let mut buffer = vec![0_u8; 8 * 1024];

    loop {
        let n = file.read(&mut buffer).await?;

        if n == 0 {
            break; // end of file
        }

        hasher.update(&buffer[..n]);
    }
    // get the 32 bytes result
    let result_bytes = hasher.finalize();
    let computed_hash = hex::encode(result_bytes);

    if computed_hash.eq_ignore_ascii_case(expected_hash) {
        Ok(())
    } else {
        bail!(
            "Checksum mismatch! Expected: {}, Got: {}",
            expected_hash,
            computed_hash,
        )
    }
}
