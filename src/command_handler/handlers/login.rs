use crate::handle_client::parse_login_id;
use crate::operate_redis::write_logined_id_to_redis;
use crate::read_write_client::read_client;
use crate::server::USER_MAP;
use crate::util::line_split;
use tokio::io::{AsyncWriteExt, BufReader};
use tokio::net::tcp::OwnedWriteHalf;

pub async fn login_handle(
    buf_reader: &mut BufReader<tokio::net::tcp::OwnedReadHalf>,
    mut writer: OwnedWriteHalf,
) -> String {
    loop {
        let (line, read_length) = read_client(buf_reader).await;

        match read_length {
            Ok(0) => {
                println!("client is closed!");
                return "".to_string();
            }

            Ok(_) => {
                let line_vec: Vec<String> = line_split(&line).await;

                let login_id = parse_login_id(line_vec.clone()).await;

                if login_id.is_empty() {
                    writer
                        .write_all("请使用login ID登录即可\n".as_bytes())
                        .await
                        .unwrap();
                    continue;
                } else {
                    let mut user_map = USER_MAP.lock().await;
                    writer.write_all("登录成功\n".as_bytes()).await.unwrap();
                    user_map.insert(login_id.clone(), writer);
                    write_logined_id_to_redis(&login_id).await;
                    println!("user_map: {:?}", user_map);
                    return login_id;
                }
            }
            Err(_e) => {
                return "".to_string();
            }
        };
    }
}
