use std::sync::Arc;

// ロガー
use crate::infrastructure::logger::logger_log::Logger;

// ユースケース
use crate::application::usecase::chat::chat_bidirectional::ChatBidirectionalUsecase;

// Chatユースケース
#[derive(Clone)]
pub struct ChatUsecase {
    pub chat_bidirectional: ChatBidirectionalUsecase,
}

// アプリケーション全体で共有する状態（DIコンテナ）
#[derive(Clone)]
pub struct AppState {
    pub chat_usecase: ChatUsecase,
}

impl AppState {
    pub async fn new() -> Self {
        // ロガー設定
        let logger = Arc::new(Logger::new());

        // Chatユースケースのインスタンス化とまとめ
        let chat_bidirectional_usecase = ChatBidirectionalUsecase::new(logger.clone());
        let chat_usecase = ChatUsecase {
            chat_bidirectional: chat_bidirectional_usecase,
        };

        // 戻り値の設定
        Self { chat_usecase }
    }
}
