use crate::global::FRIEND_MAP;
use config::Config;

pub async fn line_split(line: &str) -> Vec<String> {
    line.trim()
        .to_uppercase()
        .split_whitespace()
        .map(|s| s.to_string())
        .collect()
}

pub async fn read_setting(cli_path: &str) -> Config {
    Config::builder()
        .add_source(config::File::with_name(cli_path))
        .build()
        .unwrap()
}

pub async fn check_whether_friend(current_id: &str, line_vec: Vec<String>) -> bool {
    FRIEND_MAP
        .lock()
        .await
        .get(&current_id.parse::<u64>().unwrap())
        .unwrap()
        .contains(&line_vec[1].parse::<u64>().unwrap())
}
