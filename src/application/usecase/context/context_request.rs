use tonic::Request;

// 共通コンテキストの構造体
#[derive(Clone, Debug)]
pub struct ContextRequest {
    pub request_id: String,
    pub uri: String,
}

// リクエスト用コンテキストの作成
pub fn new_context_request<T>(req: &Request<T>) -> ContextRequest {
    let request_id = req
        .metadata()
        .get("x-request-id")
        .map(|value| value.to_str().unwrap_or("-"))
        .unwrap_or("-");

    let uri = req
        .metadata()
        .get("x-uri")
        .map(|value| value.to_str().unwrap_or("-"))
        .unwrap_or("-");

    ContextRequest {
        request_id: request_id.to_string(),
        uri: uri.to_string(),
    }
}
