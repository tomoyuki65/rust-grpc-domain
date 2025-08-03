// tonic
use tonic::{
    Request, Response, Status, Streaming,
    metadata::{Ascii, MetadataValue},
};

// tokio
use tokio::{
    spawn,
    sync::mpsc,
    time::{Duration, sleep},
};
use tokio_stream::{StreamExt, wrappers::ReceiverStream};

// 変換用
use std::str::FromStr;

// バリデーション用のトレイト
use prost_validate::Validator;

// Arc（ヒープ上に確保されたある値の所有権を、複数のスレッド間で安全に共有するためのスマートポインタ）
use std::sync::Arc;

// 共通コンテキスト
use crate::application::usecase::context::context_request::new_context_request;

// ロガー
use crate::application::usecase::logger::logger_trait::LoggerTrait;

// Chatドメイン
use crate::domain::chat::chat_model::Chat;

// ビルドしたprotoファイルのインポート
pub mod chat_proto {
    // protoファイルに定義したpakage名を指定
    tonic::include_proto!("chat");
}

// ストリーミング用の型定義
type BidirectionalStream = ReceiverStream<Result<chat_proto::TextOutput, Status>>;

// ユースケース用のトレイト（モック化もできるように定義）
#[mockall::automock]
#[async_trait::async_trait]
pub trait ChatBidirectionalUsecaseTrait {
    async fn exec(
        &self,
        request: Request<Streaming<chat_proto::TextInput>>,
    ) -> Result<Response<BidirectionalStream>, Status>;
}

// 実行するユースケースの構造体
#[derive(Clone)]
pub struct ChatBidirectionalUsecase {
    pub logger: Arc<dyn LoggerTrait + 'static>,
}

impl ChatBidirectionalUsecase {
    pub fn new(logger: Arc<dyn LoggerTrait + 'static>) -> Self {
        ChatBidirectionalUsecase { logger }
    }
}

#[async_trait::async_trait]
impl ChatBidirectionalUsecaseTrait for ChatBidirectionalUsecase {
    async fn exec(
        &self,
        request: Request<Streaming<chat_proto::TextInput>>,
    ) -> Result<Response<BidirectionalStream>, Status> {
        // コンテキスト設定
        let ctx = new_context_request(&request);

        // トレーラー用
        let x_request_id = MetadataValue::<Ascii>::from_str(ctx.request_id.as_str()).expect("-");

        // リクエストからストリームを取り出す
        let mut stream = request.into_inner();

        // mpsc (multi-producer, single-consumer) チャンネルの作成
        // サーバーはこのチャンネルにデータ送信し、その後クライアントにストリーミングする
        // バッファサイズは適宜調整が必要
        let (tx, rx) = mpsc::channel(1);

        // ロガー
        let logger = self.logger.clone();

        spawn(async move {
            logger.info(&ctx, "Start Bidirectional Stream !!");
            while let Some(result) = stream.next().await {
                match result {
                    Ok(req) => {
                        // バリデーションチェック
                        match req.validate() {
                            Ok(_) => {}
                            Err(e) => {
                                let msg = format!("バリデーションエラー: {}", e);
                                logger.error(&ctx, &msg);
                                let mut status = Status::invalid_argument(msg);
                                status
                                    .metadata_mut()
                                    .insert("x-request-id", x_request_id.clone());
                                let _ = tx.send(Err(status)).await;
                                break;
                            }
                        }

                        // Chatモデルの設定
                        let chat = Chat::new(req.text);

                        // レスポンスの設定
                        let res = chat_proto::TextOutput {
                            text: chat.text_to_upper(),
                        };

                        // Okでラップしたレスポンスをtxで送信
                        if let Err(e) = tx.send(Ok(res)).await {
                            // クライアントの接続切れなどでエラーの場合
                            let msg = format!("Failed to send data: {:?}", e);
                            logger.error(&ctx, &msg);
                            let mut status = Status::invalid_argument(msg);
                            status
                                .metadata_mut()
                                .insert("x-request-id", x_request_id.clone());
                            let _ = tx.send(Err(status)).await;
                            break;
                        }

                        // 1秒間待機処理
                        sleep(Duration::from_secs(1)).await;
                    }
                    Err(e) => {
                        // クライアントの接続切れなどでエラーの場合
                        let msg = format!("Failed to send data: {:?}", e);
                        logger.error(&ctx, &msg);
                        let mut status = Status::invalid_argument(msg);
                        status
                            .metadata_mut()
                            .insert("x-request-id", x_request_id.clone());
                        let _ = tx.send(Err(status)).await;
                        break;
                    }
                }
            }

            // トレーラーの設定
            let mut status = Status::ok("Stream finished successfully");
            status
                .metadata_mut()
                .insert("x-request-id", x_request_id.clone());

            // Errでラップしたステータスを送信
            if let Err(e) = tx.send(Err(status)).await {
                // クライアントの接続切れなどでエラーの場合
                let msg = format!("Failed to send data: {:?}", e);
                logger.error(&ctx, &msg);
                let mut status = Status::invalid_argument(msg);
                status.metadata_mut().insert("x-request-id", x_request_id);
                let _ = tx.send(Err(status)).await;
            }

            logger.info(&ctx, "Finish Bidirectional Stream !!");
        });

        Ok(Response::new(ReceiverStream::new(rx)))
    }
}
