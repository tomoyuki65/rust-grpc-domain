// fn main() {
//     println!("Hello, world!");
// }

// モジュールのインポート
// mod configs;
// mod contexts;
// mod errors;
// mod interceptors;
// mod loggers;
// mod middleware;
// mod repositories;
// mod routers;
// mod server;
// mod services;
// mod usecases;
// use configs::config::get_config;
// use loggers::logger::init_logger;
// use routers::router::router;

// Arc（ヒープ上に確保されたある値の所有権を、複数のスレッド間で安全に共有するためのスマートポインタ）
use std::sync::Arc;

// モジュールのインポート
mod application;
mod config;
mod domain;
mod infrastructure;
mod presentation;
mod registry;

// コンフィグ設定
use crate::config::config_settings::get_config;

// ルーター設定
use crate::presentation::router::router_settings::router;

// ロガー設定
use crate::infrastructure::logger::logger_log::Logger;

// レジストリ設定
use crate::registry::registry_settings::AppState;

#[tokio::main]
async fn main() {
    // 環境変数取得
    let config = get_config();

    // ロガーの初期化
    Logger::init();

    // サーバー起動のログ出力
    log::info!("[ENV={}] Start rust_grpc_domain !!", config.env);

    // サーバー起動
    let state = Arc::new(AppState::new().await);
    router(state).await.unwrap();
}
