use crate::handle_client::{handle_change_command, send_msg_to_friend};
use crate::operate_db::store_message;
use crate::operate_map::{check_logined_friend, cleanup_user};
use crate::operate_redis::logout_user;
use crate::read_write_client::read_client;
use crate::util::line_split;
use tokio::io::BufReader;

/// 处理客户端的输入文本并将文本发送给好友客户端。
///
/// 该函数从 TCP 连接的读端持续读取数据
///
///
/// # Parameters
/// - buf_reader 读取器
/// - 用户ID
/// - 当前好友ID
///
pub async fn send_handle(
    buf_reader: &mut BufReader<tokio::net::tcp::OwnedReadHalf>,
    current_id: &str,
    mut current_friend_id: String,
) {
    loop {
        let (line, read_length) = read_client(buf_reader).await;
        match read_length {
            Ok(0) => {
                cleanup_user(current_id).await;
                logout_user(current_id).await;
                return;
            }
            Ok(_) => {
                let line_vec: Vec<String> = line_split(&line).await;
                let line_trim = line.trim();

                if line_trim.len() == 5 && line_trim.to_uppercase() == "CHECK" {
                    check_logined_friend(current_id).await;
                    continue;
                } else if line_vec.len() == 2 && line_vec.contains(&"CHANGE".to_string()) {
                    if let Some(friend_id) = handle_change_command(&line, current_id).await {
                        current_friend_id = friend_id;
                    };
                    continue;
                }

                // 给对方发消息
                send_msg_to_friend(&line, &current_friend_id, current_id).await;
                //储存消息进数据库
                store_message(&line, &current_friend_id, current_id).await;
            }
            Err(_e) => {
                cleanup_user(current_id).await;
                logout_user(current_id).await;
                return;
            }
        };
    }
}
