#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use tokio_stream::StreamExt;
    use tonic_mock::streaming_request;

    // ロガーのモック
    use crate::application::usecase::logger::logger_trait::MockLoggerTrait;

    // ユースケース
    use crate::application::usecase::chat::chat_bidirectional::{
        ChatBidirectionalUsecase, ChatBidirectionalUsecaseTrait, chat_proto,
    };

    #[tokio::test]
    async fn test_exec_success() {
        // ロガーのモック化
        let mut mock_logger = MockLoggerTrait::new();
        mock_logger.expect_info().returning(|_, _| ());

        // ユースケースのインスタンス化
        let chat_bidirectional_usecase = ChatBidirectionalUsecase {
            logger: Arc::new(mock_logger),
        };

        // 送信するメッセージリスト作成
        let message_lists = vec![chat_proto::TextInput {
            text: "hello".to_string(),
        }];

        // tonic-mockを使ってストリーミングリクエストを作成
        let request = streaming_request(message_lists);

        // テスト実行
        let res = chat_bidirectional_usecase.exec(request).await;

        // 検証
        assert!(res.is_ok());

        // ストリームの検証
        let mut stream = res.unwrap().into_inner();
        let mut i = 0;
        let outputs = vec![chat_proto::TextOutput {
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
    async fn test_exec_validation_error() {
        // ロガーのモック化
        let mut mock_logger = MockLoggerTrait::new();
        mock_logger.expect_info().returning(|_, _| ());
        mock_logger.expect_error().returning(|_, _| ());

        // ユースケースのインスタンス化
        let chat_bidirectional_usecase = ChatBidirectionalUsecase {
            logger: Arc::new(mock_logger),
        };

        // 送信するメッセージリスト作成
        let message_lists = vec![chat_proto::TextInput {
            text: "".to_string(),
        }];

        // tonic-mockを使ってストリーミングリクエストを作成
        let request = streaming_request(message_lists);

        // テスト実行
        let res = chat_bidirectional_usecase.exec(request).await;

        // 検証
        assert!(res.is_ok());

        // ストリームの検証
        let mut stream = res.unwrap().into_inner();
        while let Some(result) = stream.next().await {
            match result {
                Ok(_) => {}
                Err(err) => {
                    assert_eq!(err.code(), tonic::Code::InvalidArgument);
                    assert!(err.message().contains("バリデーションエラー"));
                    break;
                }
            }
        }
    }
}
