use crate::models::chat_history_db::ActiveModel as ChatHistoryActiveModel;
use crate::models::chat_history_db::Entity as ChatHistory;
use crate::models::friend_db::Entity as Friend;
use crate::models::friend_db::{ActiveModel as FriendActiveModel, Column as FriendColumn};
use crate::models::user_db::Entity as User;
use sea_orm::ActiveValue::Set;
use sea_orm::*;
use std::collections::{HashMap, HashSet};

const DATABASE_URL: &str = "postgres://postgres:0000@localhost:5432/myqq";

pub async fn link_data_base() -> DatabaseConnection {
    Database::connect(DATABASE_URL).await.unwrap()
}

pub async fn insert_in_friend_db(user_id: i64, friend_id: i64) {
    let db = link_data_base().await;
    Friend::insert_many([
        FriendActiveModel {
            user_id: Set(user_id),
            friend_id: Set(friend_id),
            ..Default::default()
        },
        FriendActiveModel {
            user_id: Set(friend_id),
            friend_id: Set(user_id),
            ..Default::default()
        },
    ])
    .exec(&db)
    .await
    .unwrap();
}

pub async fn delete_in_friend_db(user_id: i64, friend_id: i64) {
    let db = link_data_base().await;
    Friend::delete_many()
        .filter(
            (FriendColumn::UserId
                .eq(user_id)
                .and(FriendColumn::FriendId.eq(friend_id)))
            .or(FriendColumn::UserId
                .eq(friend_id)
                .and(FriendColumn::FriendId.eq(user_id))),
        )
        .exec(&db)
        .await
        .unwrap();
}

pub async fn exists_in_friend_db(user_id: i64, friend_id: i64) -> bool {
    let db = link_data_base().await;
    Friend::find()
        .filter(
            FriendColumn::UserId
                .eq(user_id)
                .and(FriendColumn::FriendId.eq(friend_id)),
        )
        .limit(1)
        .one(&db)
        .await
        .unwrap()
        .is_some()
}

pub async fn read_userlist() -> Vec<crate::models::user_db::Model> {
    let db = link_data_base().await;
    User::find().all(&db).await.unwrap()
}

pub async fn read_friend_db() -> HashMap<u64, HashSet<u64>> {
    let db = link_data_base().await;
    let user_and_friend: Vec<(i64, i64)> = Friend::find()
        .select_only()
        .column(FriendColumn::UserId)
        .column(FriendColumn::FriendId)
        .into_tuple()
        .all(&db)
        .await
        .unwrap();
    let mut friend_map: HashMap<u64, HashSet<u64>> = HashMap::new();
    for (user_id, friend_id) in user_and_friend {
        let user_id = user_id as u64;
        let friend_id = friend_id as u64;
        friend_map.entry(user_id).or_default().insert(friend_id);
    }
    friend_map
}

pub async fn store_message_to_db(line: &str, current_friend_id: &str, current_id: &str) {
    let db = link_data_base().await;
    ChatHistory::insert(ChatHistoryActiveModel {
        from_id: Set(current_id.parse::<i64>().unwrap()),
        to_id: Set(current_friend_id.parse::<i64>().unwrap()),
        message: Set(line.to_string()),
        ..Default::default()
    })
    .exec(&db)
    .await
    .unwrap();
}
