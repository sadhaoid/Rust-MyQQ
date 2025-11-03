use crate::operate_redis::check_online_friends;
use crate::read_write_client::write_client;
use crate::server::USER_MAP;

// 检查已登录的好友
pub async fn check_logined_friend(current_id: &str) {
    let result_string = check_online_friends(current_id).await;
    if result_string.is_empty() {
        let message = "无好友登录";
        write_client(current_id, message).await;
    } else {
        write_client(current_id, &result_string).await;
    }
}

// 清除已登录的用户信息
pub async fn cleanup_user(user_id: &str) {
    USER_MAP.lock().await.remove(user_id);
    println!("User {} disconnected", user_id);
}
