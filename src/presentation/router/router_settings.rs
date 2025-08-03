// tonic
use tonic::{service::InterceptorLayer, transport::Server};
use tonic_reflection::server::Builder as ReflectionBuilder;

// tower
use tower::ServiceBuilder;

// Arc（ヒープ上に確保されたある値の所有権を、複数のスレッド間で安全に共有するためのスマートポインタ）
use std::sync::Arc;

// レジストリ
use crate::registry::registry_settings::AppState;

// コンフィング設定
use crate::config::config_settings::get_config;

// ミドルウェア
use crate::presentation::middleware::request_middleware::RequestMiddlewareLayer;

// インターセプター
use crate::presentation::interceptor::auth_interceptor::auth_interceptor;

// gRPCサーバーのサービス
use crate::presentation::server::grpc::chat::chat_server::get_chat_server;

// protoファイル
pub mod proto {
    pub const CHAT_DESCRIPTOR: &[u8] = tonic::include_file_descriptor_set!("chat_descriptor");
}

pub async fn router(state: Arc<AppState>) -> Result<(), Box<dyn std::error::Error>> {
    // 環境変数取得
    let config = get_config();

    // アドレス設定
    let grpc_port = config.grpc_port;
    let addr = format!("[::]:{}", grpc_port).parse()?;

    // サーバー設定
    let chat_server = get_chat_server(state.clone());

    // サーバーリフレクション設定（旧ツールではv1alphaを使う）
    let reflection_service_v1 = ReflectionBuilder::configure()
        .register_encoded_file_descriptor_set(proto::CHAT_DESCRIPTOR)
        .build_v1()?;

    let reflection_service_v1alpha = ReflectionBuilder::configure()
        .register_encoded_file_descriptor_set(proto::CHAT_DESCRIPTOR)
        .build_v1alpha()?;

    // サービス設定
    let service = ServiceBuilder::new()
        .layer(RequestMiddlewareLayer)
        .layer(InterceptorLayer::new(auth_interceptor))
        .service(chat_server);

    // サーバー起動
    Server::builder()
        .add_service(reflection_service_v1)
        .add_service(reflection_service_v1alpha)
        .add_service(service)
        .serve(addr)
        .await?;

    Ok(())
}
