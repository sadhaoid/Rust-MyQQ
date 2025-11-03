use my_qq2::{operate_redis::flush_redis, *};

use crate::operate_redis::{write_friendship_to_redis, write_userlist_to_redis};
use api_db::use_api;
use clap::Parser;
use client::start_client;
use server::start_server;
use util::read_setting;

#[derive(Parser, Debug)]
struct Cli {
    #[arg(short, long, default_value_t = false)]
    server: bool,

    #[arg(short, long, default_value = "config.toml")]
    path: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    if cli.server {
        //初始化redis数据
        flush_redis().await;
        write_userlist_to_redis().await;
        write_friendship_to_redis().await;

        // 异步启动api服务
        tokio::spawn(async move {
            use_api().await.unwrap();
        });

        /// 启动服务端
        start_server().await?;
    } else {
        let settings = read_setting(&cli.path).await;

        /// 启动客户端
        start_client(&settings.get_string("path")?).await.unwrap();
    }

    Ok(())
}
