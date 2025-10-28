use crate::change::change_handle;
use crate::login::login_handle;
use crate::send::send_handle;
use std::collections::HashMap;
use std::io::Result;
use std::sync::LazyLock;
use tokio::io::BufReader;
use tokio::net::TcpListener;
use tokio::net::tcp::OwnedWriteHalf;
use tokio::sync::Mutex;

pub type Hash = HashMap<String, OwnedWriteHalf>;
pub static USER_MAP: LazyLock<Mutex<HashMap<String, OwnedWriteHalf>>> =
    LazyLock::new(|| Mutex::new(Hash::new()));

pub async fn start_server() -> Result<()> {
    let listener = TcpListener::bind("0.0.0.0:8080").await?;
    println!("Server is Listening the Port");

    loop {
        //初始数据的处理
        let (stream, _addr) = listener.accept().await?;
        let (reader, writer) = stream.into_split();

        //读取客户端输入并且写入流的内容
        tokio::spawn(async move {
            let mut buf_reader: BufReader<tokio::net::tcp::OwnedReadHalf> = BufReader::new(reader);

            //login
            let current_id = login_handle(&mut buf_reader, writer).await;

            //change
            let current_friend_id = change_handle(&mut buf_reader, &current_id).await;

            //send
            send_handle(&mut buf_reader, &current_id, current_friend_id).await;
        });
    }
}
