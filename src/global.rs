use crate::operate_db::read_friend_db;
use std::collections::*;
use std::sync::LazyLock;
use tokio::sync::Mutex;

pub type Hash = HashMap<u64, HashSet<u64>>;

pub static FRIEND_MAP: LazyLock<Mutex<Hash>> = LazyLock::new(|| Mutex::new(Hash::new()));

pub async fn read_friends() {
    let mut map = FRIEND_MAP.lock().await;
    *map = read_friend_db().await;
}
