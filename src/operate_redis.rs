use crate::models::user_db::Model;
use crate::operate_db::{read_userlist, select_friends};
use redis::{self, Commands};

static LOGINED_LIST: &str = "logined_list";

pub async fn friend_list_key(id: &str) -> String {
    format!("{}:{}", "friend_list", id.to_string())
}

pub async fn connect_redis() -> redis::Connection {
    let client = redis::Client::open("redis://127.0.0.1/").unwrap();
    let con: redis::Connection = client.get_connection().unwrap();
    con
}

pub async fn write_userlist_to_redis() {
    let mut con = connect_redis().await;
    let vec: Vec<Model> = read_userlist().await;
    let userlist: Vec<i64> = vec.iter().map(|m| m.user_id).collect();

    let _count_write_to_redis: i64 = con.sadd("user_list", &userlist).unwrap();
}

pub async fn judge_userlist_from_redis(line_vec: Vec<String>) -> bool {
    let mut con = connect_redis().await;
    let judge_user: bool = con.sismember("user_list", line_vec[1].clone()).unwrap();
    judge_user
}

pub async fn write_friendship_to_redis() {
    let mut con = connect_redis().await;
    let friend_hashmap = select_friends().await;
    for (user_id, friend_id) in friend_hashmap {
        let _count_write_to_redis: i64 = con
            .sadd(friend_list_key(&user_id.to_string()).await, &friend_id)
            .unwrap();
    }
}

pub async fn read_friendship_from_redis(current_id: &str) -> Vec<i64> {
    let mut con = connect_redis().await;
    let friend_vec: Vec<i64> = con.smembers(friend_list_key(current_id).await).unwrap();
    friend_vec
}

pub async fn insert_friendship_to_redis(user_id: u64, friend_id: u64) {
    let mut con = connect_redis().await;
    let _count_write_to_redis: i64 = con
        .sadd(friend_list_key(&user_id.to_string()).await, &friend_id)
        .unwrap();
}

pub async fn delete_friendship_to_redis(user_id: u64, friend_id: u64) {
    let mut con = connect_redis().await;
    let _removed_count: u64 = con
        .srem(friend_list_key(&user_id.to_string()).await, friend_id)
        .unwrap();
}

pub async fn is_friend(current_id: &str, line_vec: Vec<String>) -> bool {
    let mut con = connect_redis().await;
    let exist_friend: bool = con
        .sismember(friend_list_key(current_id).await, line_vec[1].clone())
        .unwrap();
    exist_friend
}

pub async fn write_logined_id_to_redis(logined_id: &str) {
    let mut con = connect_redis().await;
    let _insert_count: u64 = con.sadd(LOGINED_LIST.to_string(), logined_id).unwrap();
}

pub async fn judge_logined_id_from_redis(line_vec: Vec<String>) -> bool {
    let mut con = connect_redis().await;
    let judege_logined_user: bool = con.sismember(LOGINED_LIST, line_vec[1].clone()).unwrap();
    judege_logined_user
}

pub async fn check_online_friends(current_id: &str) -> String {
    let mut con = connect_redis().await;
    let online_friends: Vec<String> = con
        .sinter(&[&friend_list_key(current_id).await, LOGINED_LIST])
        .unwrap();
    println!("{}", online_friends.join(","));
    online_friends.join(",")
}

pub async fn logout_user(current_id: &str) {
    let mut con = connect_redis().await;
    let _remove_count: u64 = con.srem(LOGINED_LIST, current_id).unwrap();
}

pub async fn get_friends(current_id: &str) -> Vec<i64> {
    let mut con = connect_redis().await;
    let friends: Vec<i64> = con.smembers(friend_list_key(current_id).await).unwrap();
    friends
}

//删除已登录的用户
pub async fn flush_redis() {
    let mut con = connect_redis().await;
    let _delete_count: u64 = con.del(LOGINED_LIST).unwrap();
}
