use my_qq2::*;

// use api::use_api;
use api_db::use_api;
use clap::Parser;
use client::start_client;
use global::read_friends;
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
        read_friends().await;
        tokio::spawn(async move {
            use_api().await.unwrap();
        });

        start_server().await?;
    } else {
        let settings = read_setting(&cli.path).await;

        start_client(&settings.get_string("path")?).await.unwrap();
    }

    Ok(())
}
