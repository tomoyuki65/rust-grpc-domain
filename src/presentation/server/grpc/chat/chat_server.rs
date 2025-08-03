// tonic
use tonic::{Request, Response, Status, Streaming};

// tokio
use tokio_stream::wrappers::ReceiverStream;

// Arc（ヒープ上に確保されたある値の所有権を、複数のスレッド間で安全に共有するためのスマートポインタ）
use std::sync::Arc;

// レジストリ
use crate::registry::registry_settings::AppState;

// Chatユースケース
use crate::application::usecase::chat::chat_bidirectional::{
    ChatBidirectionalUsecaseTrait, chat_proto,
};

// 構造体定義
pub struct ChatServer {
    state: Arc<AppState>,
}

// protoファイルの関数の実装をメソッド定義
#[tonic::async_trait]
impl chat_proto::chat_service_server::ChatService for ChatServer {
    // 双方向ストリーミングの追加（typeの定義必須）
    // ※protoファイルで定義した名称+Streamという型の定義が必要になる
    type BidirectionalStream = ReceiverStream<Result<chat_proto::TextOutput, Status>>;

    async fn bidirectional(
        &self,
        request: Request<Streaming<chat_proto::TextInput>>,
    ) -> Result<Response<Self::BidirectionalStream>, Status> {
        // ユースケースの実行
        self.state
            .chat_usecase
            .chat_bidirectional
            .exec(request)
            .await
    }
}

// ルーターに設定するサーバー定義を返す関数
pub fn get_chat_server(
    state: Arc<AppState>,
) -> chat_proto::chat_service_server::ChatServiceServer<ChatServer> {
    let chat_server = ChatServer { state };
    chat_proto::chat_service_server::ChatServiceServer::new(chat_server)
}
