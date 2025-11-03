use crate::handle_client::handle_change_command;
use crate::operate_map::{check_logined_friend, cleanup_user};
use crate::operate_redis::logout_user;
use crate::read_write_client::read_client;
use tokio::io::BufReader;

/// 处理客户端的选人请求。
///
/// 该函数从 TCP 连接的读端持续读取数据，直到收到有效的登录指令（格式需符合 `change ID`）。
/// 一旦解析出有效的用户 ID，会：
/// - 向客户端回复“选择ID成功”
/// - 退出客户端时清除redis里的用户数据

///
///
/// # Parameters
/// - buf_reader 读取器
/// - 用户ID
///
/// # Returns
/// - 返回好友ID
pub async fn change_handle(
    buf_reader: &mut BufReader<tokio::net::tcp::OwnedReadHalf>,
    current_id: &str,
) -> String {
    loop {
        let (line, read_length) = read_client(buf_reader).await;

        match read_length {
            Ok(0) => {
                cleanup_user(&current_id).await;
                logout_user(current_id).await;
                return "".to_string();
            }

            Ok(_) => {
                let line_trim = line.trim();
                if line_trim.len() == 5 && line_trim.to_uppercase() == "CHECK" {
                    check_logined_friend(current_id).await;
                    continue;
                } else {
                    if let Some(friend_id) = handle_change_command(&line, current_id).await {
                        return friend_id;
                    }
                }
            }
            Err(_e) => {
                cleanup_user(&current_id).await;
                logout_user(current_id).await;
                return "".to_string();
            }
        };
    }
}
