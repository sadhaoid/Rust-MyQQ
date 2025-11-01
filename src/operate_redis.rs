use crate::models::user_db::Model;
use crate::operate_db::{read_friend_db, read_userlist};
use redis::{self, Commands};

static COLUMN_NAME: &str = "logined_list";

pub async fn format_string(id: &str) -> String {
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
    let friend_hashmap = read_friend_db().await;
    for (user_id, friend_id) in friend_hashmap {
        let _count_write_to_redis: i64 = con
            .sadd(format_string(&user_id.to_string()).await, &friend_id)
            .unwrap();
    }
}

pub async fn read_friendship_from_redis(current_id: &str) -> Vec<i64> {
    let mut con = connect_redis().await;
    let friend_vec: Vec<i64> = con.smembers(format_string(current_id).await).unwrap();
    friend_vec
}

pub async fn insert_friendship_to_redis(user_id: u64, friend_id: u64) {
    let mut con = connect_redis().await;
    let _count_write_to_redis: i64 = con
        .sadd(format_string(&user_id.to_string()).await, &friend_id)
        .unwrap();
}

pub async fn delete_friendship_to_redis(user_id: u64, friend_id: u64) {
    let mut con = connect_redis().await;
    let _removed_count: u64 = con
        .srem(format_string(&user_id.to_string()).await, friend_id)
        .unwrap();
}

pub async fn is_friend(current_id: &str, line_vec: Vec<String>) -> bool {
    let mut con = connect_redis().await;
    let exist_friend: bool = con
        .sismember(format_string(current_id).await, line_vec[1].clone())
        .unwrap();
    exist_friend
}

pub async fn write_logined_id_to_redis(logined_id: &str) {
    let mut con = connect_redis().await;
    let _insert_count: u64 = con.sadd(COLUMN_NAME.to_string(), logined_id).unwrap();
}

pub async fn judge_logined_id_from_redis(line_vec: Vec<String>) -> bool {
    let mut con = connect_redis().await;
    let judege_logined_user: bool = con.sismember(COLUMN_NAME, line_vec[1].clone()).unwrap();
    judege_logined_user
}

pub async fn check_online_friends(current_id: &str) -> String {
    let mut con = connect_redis().await;
    let online_friends: Vec<String> = con
        .sinter(&[&format_string(current_id).await, COLUMN_NAME])
        .unwrap();
    println!("{}", online_friends.join(","));
    online_friends.join(",")
}

pub async fn logout_user(current_id: &str) {
    let mut con = connect_redis().await;
    let _remove_count: u64 = con.srem(COLUMN_NAME, current_id).unwrap();
}

pub async fn get_friends(current_id: &str) -> Vec<i64> {
    let mut con = connect_redis().await;
    let friends: Vec<i64> = con.smembers(format_string(current_id).await).unwrap();
    friends
}

pub async fn flush_redis() {
    let mut con = connect_redis().await;
    let _delete_count: u64 = con.del(COLUMN_NAME).unwrap();
}
