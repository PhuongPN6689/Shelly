use tokio::sync::mpsc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

pub struct SftpTransferManager {
    buffer_size: usize,
}

impl SftpTransferManager {
    pub fn new(buffer_size: usize) -> Self {
        Self { buffer_size }
    }

    /// Pipes data from a reader (Source SFTP) to a writer (Destination SFTP)
    /// without writing to local disk.
    pub async fn pipe_transfer<R, W>(
        &self,
        mut reader: R,
        mut writer: W,
        total_size: u64,
        progress_tx: mpsc::Sender<u64>,
    ) -> Result<(), String> 
    where 
        R: AsyncReadExt + Unpin,
        W: AsyncWriteExt + Unpin,
    {
        let mut buffer = vec![0u8; self.buffer_size];
        let mut bytes_transferred = 0u64;

        loop {
            let n = reader.read(&mut buffer).await.map_err(|e| e.to_string())?;
            if n == 0 { break; }

            writer.write_all(&buffer[..n]).await.map_err(|e| e.to_string())?;
            
            bytes_transferred += n as u64;
            let _ = progress_tx.send(bytes_transferred).await;
        }

        writer.flush().await.map_err(|e| e.to_string())?;
        Ok(())
    }
}
