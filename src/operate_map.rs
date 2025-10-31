use crate::global::FRIEND_MAP;
use crate::read_write_client::write_client;
use crate::server::USER_MAP;
use std::collections::*;

pub async fn insert_friendship(
    friends_map: &mut HashMap<u64, HashSet<u64>>,
    user_id: u64,
    friend_id: u64,
) {
    friends_map
        .entry(user_id)
        .or_insert_with(HashSet::new)
        .insert(friend_id);
}

pub async fn delete_friendship(
    friends_map: &mut HashMap<u64, HashSet<u64>>,
    user_id: u64,
    friend_id: u64,
) {
    friends_map
        .get_mut(&user_id)
        .map(|set| set.remove(&friend_id));
}

pub async fn check_friend(current_id: &str) {
    let list = check_friend_list(current_id).await;
    if list.is_empty() {
        let message = "无好友登录\n";
        write_client(current_id, message).await;
    } else {
        let mut output = String::new();
        let line_vec = check_friend_list(current_id).await;
        for (_i, n) in line_vec.iter().enumerate() {
            output = output + &n.to_string() + "\n";
        }
        write_client(current_id, &output).await;
    }
}

pub async fn check_friend_list(current_id: &str) -> Vec<u64> {
    let transfer_unpacked_friend_map = FRIEND_MAP.lock().await;

    let unpacked_friend_map = transfer_unpacked_friend_map
        .get(&current_id.parse::<u64>().unwrap())
        .unwrap();
    let user_map: Vec<String> = USER_MAP.lock().await.keys().cloned().collect();
    let mut logined_friend: Vec<u64> = Vec::new();

    for logined_id in user_map {
        let transferd_logined_id = logined_id.parse::<u64>().unwrap();
        if unpacked_friend_map.contains(&transferd_logined_id) {
            logined_friend.push(transferd_logined_id);
        }
    }
    logined_friend
}

pub async fn cleanup_user(user_id: &str) {
    USER_MAP.lock().await.remove(user_id);
    println!("User {} disconnected", user_id);
}
