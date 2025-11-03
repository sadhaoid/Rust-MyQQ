use crate::{
    operate_db::delete_in_friend_db,
    operate_redis::{delete_friendship_to_redis, insert_friendship_to_redis},
};
use axum::{
    Router,
    extract::Json,
    http::StatusCode,
    routing::{delete, post},
};
use serde::{Deserialize, Serialize};

use crate::operate_db::{exists_in_friend_db, save_friends};
use tokio::net::TcpListener;

#[derive(Debug, Serialize, Deserialize)]
struct AddDeleteFriendsJson {
    user_id: u64,
    friend_id: u64,
}

/// 通过API添加好友
///
/// # Parameter
/// AddDeleteFriendsJson结构体
///
/// # Returns
/// 是否添加成功信息
async fn add_friends(
    Json(payload): Json<AddDeleteFriendsJson>,
) -> Result<Json<String>, StatusCode> {
    if payload.user_id == payload.friend_id {
        Ok(Json("Cannot add yourself!".to_string()))
    } else {
        insert_friendship_to_redis(payload.user_id, payload.friend_id).await;
        insert_friendship_to_redis(payload.friend_id, payload.user_id).await;

        if exists_in_friend_db(payload.user_id as i64, payload.friend_id as i64).await {
            Ok(Json("Add Successful".to_string()))
        } else {
            save_friends(
                payload.user_id.try_into().unwrap(),
                payload.friend_id.try_into().unwrap(),
            )
            .await;

            Ok(Json("Add Successful".to_string()))
        }
    }
}

/// 通过API添加好友
///
/// # Parameter
/// AddDeleteFriendsJson结构体
///
/// # Returns
/// 删除成功提示
async fn delete_friends(
    Json(payload): Json<AddDeleteFriendsJson>,
) -> Result<Json<String>, StatusCode> {
    delete_friendship_to_redis(payload.user_id, payload.friend_id).await;
    delete_friendship_to_redis(payload.friend_id, payload.user_id).await;

    delete_in_friend_db(
        payload.user_id.try_into().unwrap(),
        payload.friend_id.try_into().unwrap(),
    )
    .await;
    Ok(Json("Delete Successful".to_string()))
}

//启动API
pub async fn use_api() -> Result<(), Box<dyn std::error::Error>> {
    let listener_api_port = TcpListener::bind("0.0.0.0:8041").await?;
    println!("API is running");
    let router = Router::new()
        .route("/friends", post(add_friends))
        .route("/friends", delete(delete_friends));
    axum::serve(listener_api_port, router).await?;
    Ok(())
}
