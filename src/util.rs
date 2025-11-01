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
