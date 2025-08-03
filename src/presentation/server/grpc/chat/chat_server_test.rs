#[cfg(test)]
mod tests {
    use tokio_stream::{StreamExt, iter};
    use tonic::Request;

    // コンフィグ設定
    use crate::config::config_settings::get_config;

    use crate::application::usecase::chat::chat_bidirectional::chat_proto::{
        TextInput, TextOutput, chat_service_client::ChatServiceClient,
    };

    #[tokio::test]
    async fn bidirectional_should_return_succeed() {
        let config = get_config();

        // サーバーのインスタンス作成
        let mut client =
            ChatServiceClient::connect(format!("http://localhost:{}", config.grpc_port))
                .await
                .unwrap();

        // 送信するメッセージリスト作成
        let message_lists = vec![TextInput {
            text: "hello".to_string(),
        }];

        // ストリームの作成
        let mut request = Request::new(iter(message_lists.clone()));

        // メタデータにBearerトークンを追加
        request
            .metadata_mut()
            .insert("authorization", "Bearer token".parse().unwrap());

        // テストの実行
        let res = client.bidirectional(request).await;

        // 検証
        assert!(res.is_ok());

        // ストリームの検証
        let mut stream = res.unwrap().into_inner();
        let mut i = 0;
        let outputs = vec![TextOutput {
            text: "HELLO".to_string(),
        }];
        while let Some(result) = stream.next().await {
            match result {
                Ok(res) => {
                    let msg = outputs[i].text.clone();
                    assert_eq!(res.text, msg);
                }
                Err(_) => {}
            }
            i += 1;
        }
    }

    #[tokio::test]
    async fn bidirectional_should_return_auth_error() {
        let config = get_config();

        // サーバーのインスタンス作成
        let mut client =
            ChatServiceClient::connect(format!("http://localhost:{}", config.grpc_port))
                .await
                .unwrap();

        // 送信するメッセージリスト作成
        let message_lists = vec![TextInput {
            text: "hello".to_string(),
        }];

        // ストリームの作成
        let request = Request::new(iter(message_lists.clone()));

        // テストの実行
        let res = client.bidirectional(request).await;

        // 検証
        assert!(res.is_err());
        let err = res.unwrap_err();
        assert_eq!(err.code(), tonic::Code::InvalidArgument);
        assert!(
            err.message()
                .contains("認証用トークンが設定されていません。")
        );
    }
}
