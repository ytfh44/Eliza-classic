use super::DialoguePass;
use crate::eliza::context::DialogueContext;
use regex::Regex;

pub struct ReferencePass {
    reference_patterns: Vec<(Regex, usize)>,
}

impl ReferencePass {
    pub fn new() -> Self {
        let reference_patterns = vec![
            // 感觉类
            (
                Regex::new(r"(?i)我(?:感觉|觉得|感到|认为)(.*?)(?:。|，|！|？|$)").unwrap(),
                1,
            ),
            // 是类
            (Regex::new(r"(?i)我是(.*?)(?:。|，|！|？|$)").unwrap(), 1),
            // 想类
            (
                Regex::new(r"(?i)我(?:想|希望|渴望|期待)(.*?)(?:。|，|！|？|$)").unwrap(),
                1,
            ),
            // 要类
            (Regex::new(r"(?i)我要(.*?)(?:。|，|！|？|$)").unwrap(), 1),
            // 有类
            (Regex::new(r"(?i)我有(.*?)(?:。|，|！|？|$)").unwrap(), 1),
            // 能类
            (Regex::new(r"(?i)我能(.*?)(?:。|，|！|？|$)").unwrap(), 1),
            // 会类
            (Regex::new(r"(?i)我会(.*?)(?:。|，|！|？|$)").unwrap(), 1),
            // 喜欢类
            (
                Regex::new(r"(?i)我(?:喜欢|爱|讨厌|恨)(.*?)(?:。|，|！|？|$)").unwrap(),
                1,
            ),
            // 记得类
            (
                Regex::new(r"(?i)我(?:记得|想起|忘记|忘了)(.*?)(?:。|，|！|？|$)").unwrap(),
                1,
            ),
            // 担心类
            (
                Regex::new(r"(?i)我(?:担心|害怕|焦虑|紧张)(?:的是)?(.*?)(?:。|，|！|？|$)")
                    .unwrap(),
                1,
            ),
            // 生气类
            (
                Regex::new(r"(?i)我(?:生气|愤怒|恼火|不爽)(?:的是)?(.*?)(?:。|，|！|？|$)")
                    .unwrap(),
                1,
            ),
            // 开心类
            (
                Regex::new(r"(?i)我(?:开心|高兴|快乐|兴奋)(?:的是)?(.*?)(?:。|，|！|？|$)")
                    .unwrap(),
                1,
            ),
            // 难过类
            (
                Regex::new(r"(?i)我(?:难过|伤心|痛苦|悲伤)(?:的是)?(.*?)(?:。|，|！|？|$)")
                    .unwrap(),
                1,
            ),
            // 疲惫类
            (
                Regex::new(r"(?i)我(?:累|疲惫|困|乏)(?:的是)?(.*?)(?:。|，|！|？|$)").unwrap(),
                1,
            ),
            // 困惑类
            (
                Regex::new(r"(?i)我(?:困惑|迷茫|不解|不明白)(?:的是)?(.*?)(?:。|，|！|？|$)")
                    .unwrap(),
                1,
            ),
            // 失望类
            (
                Regex::new(r"(?i)我(?:失望|绝望|沮丧|消沉)(?:的是)?(.*?)(?:。|，|！|？|$)")
                    .unwrap(),
                1,
            ),
            // 满意类
            (
                Regex::new(r"(?i)我(?:满意|满足|知足|欣慰)(?:的是)?(.*?)(?:。|，|！|？|$)")
                    .unwrap(),
                1,
            ),
            // 后悔类
            (
                Regex::new(r"(?i)我(?:后悔|遗憾|懊悔|自责)(?:的是)?(.*?)(?:。|，|！|？|$)")
                    .unwrap(),
                1,
            ),
            // 骄傲类
            (
                Regex::new(r"(?i)我(?:骄傲|自豪|得意|自信)(?:的是)?(.*?)(?:。|，|！|？|$)")
                    .unwrap(),
                1,
            ),
            // 羡慕类
            (
                Regex::new(r"(?i)我(?:羡慕|嫉妒|佩服|崇拜)(.*?)(?:。|，|！|？|$)").unwrap(),
                1,
            ),
        ];

        Self { reference_patterns }
    }

    fn extract_references(&self, input: &str) -> Vec<String> {
        let mut references = Vec::new();
        for (pattern, group) in &self.reference_patterns {
            if let Some(captures) = pattern.captures(input) {
                if let Some(matched) = captures.get(*group) {
                    let reference = matched.as_str().trim().to_string();
                    if !reference.is_empty() {
                        references.push(reference);
                    }
                }
            }
        }
        references
    }
}

impl DialoguePass for ReferencePass {
    fn process(&self, mut context: DialogueContext) -> DialogueContext {
        // 如果已经有引用内容，直接返回
        if !context.key_phrases.is_empty() {
            return context;
        }

        // 提取引用内容
        context.key_phrases = self.extract_references(&context.input);

        context
    }
}
