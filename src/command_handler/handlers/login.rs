use crate::handle_client::parse_login_id;
use crate::operate_redis::write_logined_id_to_redis;
use crate::read_write_client::read_client;
use crate::server::USER_MAP;
use crate::util::line_split;
use tokio::io::{AsyncWriteExt, BufReader};
use tokio::net::tcp::OwnedWriteHalf;

/// 处理客户端的登录请求。
///
/// 该函数从 TCP 连接的读端持续读取数据，直到收到有效的登录指令（格式需符合 `login ID`）。
/// 一旦解析出有效的用户 ID，会：
/// - 向客户端回复“登录成功”
/// - 将该用户的 `OwnedWriteHalf` 写入全局的 `USER_MAP`（用于后续消息推送）
/// - 将登录 ID 异步写入 Redis
/// - 退出客户端时清除redis里的用户数据
///
///
/// # Parameters
/// - buf_reader 读取器
/// - 服务端的writer端
///
/// # Returns
/// - 返回该用户 ID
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
