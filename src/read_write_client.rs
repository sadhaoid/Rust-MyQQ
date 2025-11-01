use crate::server::USER_MAP;
use std::io::Error;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

pub async fn read_client(
    buf_reader: &mut BufReader<tokio::net::tcp::OwnedReadHalf>,
) -> (String, Result<usize, Error>) {
    let mut line = String::new();
    let read_length = buf_reader.read_line(&mut line).await;
    (line, read_length)
}

pub async fn write_client(current_id: &str, message: &str) {
    let mut user_map = USER_MAP.lock().await;
    let writer = user_map.get_mut(current_id).unwrap();
    writer
        .write_all((message.to_string() + "\n").as_bytes())
        .await
        .unwrap();
    writer.flush().await.unwrap();
}
