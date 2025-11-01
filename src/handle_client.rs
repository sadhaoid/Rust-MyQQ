use crate::operate_redis::{is_friend, judge_logined_id_from_redis, judge_userlist_from_redis};
use crate::read_write_client::write_client;
use crate::util::line_split;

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
            ChangeResult::UseCorrectCommand => "使用change 好友ID即可",
            ChangeResult::UserNotRegistered => "该用户还没有注册",
            ChangeResult::UserNotFriend => "该用户还不是你的好友",
            ChangeResult::UserNotOnline => "该用户还没有登录",
            ChangeResult::UnknownError => "这都有我没有想到的漏洞",
            ChangeResult::Successful(_) => "",
        }
    }
}

pub async fn parse_login_id(line_vec: Vec<String>) -> String {
    //redis todo
    if line_vec.len() == 2
        && line_vec.contains(&"LOGIN".to_string())
        && judge_userlist_from_redis(line_vec.clone()).await
    {
        line_vec[1].to_string()
    } else {
        // "请使用login ID登录即可".to_string()
        "".to_string()
    }
}

// change 的对象有没有上线
// 做一个好友列表
pub async fn validate_chat_target(line_vec: Vec<String>, current_id: &str) -> ChangeResult {
    //长度符合
    if line_vec.len() != 2 {
        return ChangeResult::UseCorrectCommand;
    }
    if line_vec[0] != "CHANGE" {
        return ChangeResult::UseCorrectCommand;
    }
    if !judge_userlist_from_redis(line_vec.clone()).await {
        return ChangeResult::UserNotRegistered;
    }
    if !is_friend(current_id, line_vec.clone()).await {
        return ChangeResult::UserNotFriend;
    }
    if !judge_logined_id_from_redis(line_vec.clone()).await {
        return ChangeResult::UserNotOnline;
    }
    ChangeResult::Successful(line_vec[1].to_string())
}

pub async fn send_msg_to_friend(line: &str, current_friend_id: &str, current_id: &str) {
    let message = format!("From {} MSG:{}", current_id, line);
    write_client(current_friend_id, &message).await;
}

pub async fn handle_change_command(line: &str, current_id: &str) -> Option<String> {
    let line_vec: Vec<String> = line_split(&line).await;
    let change_result = validate_chat_target(line_vec.clone(), current_id).await;

    match change_result {
        ChangeResult::Successful(friend_id) => {
            let message = format!("{}{},{}", "已选择", friend_id, "请开始聊天");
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
