use serde::{Deserialize, Serialize};

// chatモデル
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Chat {
    pub input_text: String,
}

impl Chat {
    // 新規作成
    #[allow(dead_code)]
    pub fn new(input_text: String) -> Self {
        Self { input_text }
    }

    // 大文字変換
    #[allow(dead_code)]
    pub fn text_to_upper(&self) -> String {
        self.input_text.to_uppercase()
    }
}
