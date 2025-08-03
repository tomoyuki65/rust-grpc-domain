#[cfg(test)]
mod tests {
    use crate::domain::chat::chat_model::Chat;

    #[test]
    fn test_new_chat() {
        // textパラメータ
        let text = "hello".to_string();

        // テスト実行
        let chat = Chat::new(text.clone());

        // 検証
        assert_eq!(chat.input_text, text);
    }

    #[test]
    fn test_text_to_upper() {
        // textパラメータ
        let text = "hello".to_string();

        // テスト実行
        let chat = Chat::new(text.clone());

        // 検証
        assert_eq!(chat.text_to_upper(), "HELLO");
    }
}
