use crate::read_write_client::write_client;
use crate::server::USER_MAP;
//use crate::users::USERSLIST;
use crate::operate_db::read_userlist;
use crate::util::{check_whether_friend, line_split};
use tokio::io::AsyncWriteExt;

#[derive(Debug)]
pub enum ChangeResult {
    Successful(String),
    UseCorrectCommand,
    UserNotRegistered,
    UserNotFriend,
    UserNotOnline,
    UnknownError,
}
impl ChangeResult {
    pub fn to_user_message(&self) -> &str {
        match self {
            ChangeResult::UseCorrectCommand => "使用change 好友ID即可\n",
            ChangeResult::UserNotRegistered => "该用户还没有注册\n",
            ChangeResult::UserNotFriend => "该用户还不是你的好友\n",
            ChangeResult::UserNotOnline => "该用户还没有登录\n",
            ChangeResult::UnknownError => "这都有我没有想到的漏洞\n",
            ChangeResult::Successful(_) => "\n",
        }
    }
}

pub async fn parse_login_id(line_vec: Vec<String>) -> String {
    //redis todo
    let userlist = read_userlist().await;
    if line_vec.len() == 2
        && line_vec.contains(&"LOGIN".to_string())
        && userlist.contains(&crate::models::user_db::Model {
            user_id: line_vec[1].parse::<i64>().unwrap(),
        })
    {
        line_vec[1].to_string()
    } else {
        // "请使用login ID登录即可\n".to_string()
        "".to_string()
    }
}

// change 的对象有没有上线
// 做一个好友列表
pub async fn validate_chat_target(line_vec: Vec<String>, current_id: &str) -> ChangeResult {
    let logined_users: Vec<String> = USER_MAP.lock().await.keys().cloned().collect();
    let userlist = read_userlist().await;
    //长度符合
    if line_vec.len() != 2 {
        return ChangeResult::UseCorrectCommand;
    }
    if line_vec[0] != "CHANGE" {
        return ChangeResult::UseCorrectCommand;
    }
    if !userlist.contains(&crate::models::user_db::Model {
        user_id: line_vec[1].parse::<i64>().unwrap(),
    }) {
        return ChangeResult::UserNotRegistered;
    }
    let friend_list = check_whether_friend(current_id, line_vec.clone()).await;
    if !friend_list {
        return ChangeResult::UserNotFriend;
    }
    if !logined_users.contains(&line_vec[1].to_string()) {
        return ChangeResult::UserNotOnline;
    }
    ChangeResult::Successful(line_vec[1].to_string())
}

pub async fn send_msg_to_friend(line: &str, current_friend_id: &str, current_id: &str) {
    let mut map = USER_MAP.lock().await;
    let writer = map.get_mut(current_friend_id).unwrap();

    writer
        .write_all(format!("From {} MSG:{}\n", current_id, line).as_bytes())
        .await
        .unwrap();
    writer.flush().await.unwrap();
}

pub async fn handle_change_command(line: &str, current_id: &str) -> Option<String> {
    let line_vec: Vec<String> = line_split(&line).await;
    let change_result = validate_chat_target(line_vec.clone(), current_id).await;

    match change_result {
        ChangeResult::Successful(friend_id) => {
            let message = format!("{}{},{}", "已选择", friend_id, "请开始聊天\n");
            write_client(current_id, &message).await;
            Some(friend_id)
        }
        _ => {
            let message = change_result.to_user_message();
            write_client(current_id, message).await;
            None
        }
    }
}
