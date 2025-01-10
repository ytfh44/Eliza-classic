use super::DialoguePass;
use crate::eliza::context::DialogueContext;
use jieba_rs::Jieba;

pub struct TokenizationPass {
    jieba: Jieba,
}

impl TokenizationPass {
    pub fn new() -> Self {
        Self {
            jieba: Jieba::new(),
        }
    }
}

impl DialoguePass for TokenizationPass {
    fn process(&self, mut context: DialogueContext) -> DialogueContext {
        // 如果已经有分词结果，直接返回
        if !context.tokens.is_empty() {
            return context;
        }

        // 对输入进行分词
        let tokens: Vec<String> = self
            .jieba
            .cut(&context.input, false)
            .into_iter()
            .map(String::from)
            .collect();

        // 存储分词结果
        context.tokens = tokens;
        context
    }
}
