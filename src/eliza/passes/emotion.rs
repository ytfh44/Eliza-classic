use super::DialoguePass;
use crate::eliza::context::DialogueContext;
use crate::eliza::types::Emotion;
use regex::Regex;
use std::collections::{HashMap, HashSet};

pub struct EmotionPass {
    positive_patterns: Vec<Regex>,
    negative_patterns: Vec<Regex>,
    positive_words: HashSet<String>,
    negative_words: HashSet<String>,
}

impl EmotionPass {
    pub fn new() -> Self {
        let mut positive_words = HashSet::new();
        positive_words.extend(
            vec![
                "开心",
                "快乐",
                "高兴",
                "幸福",
                "满意",
                "喜欢",
                "爱",
                "感激",
                "兴奋",
                "期待",
                "希望",
                "憧憬",
                "温暖",
                "舒服",
                "放松",
                "轻松",
                "欣慰",
                "欣喜",
                "欢喜",
                "愉快",
                "欢乐",
                "欢欣",
                "欢畅",
                "欢欣鼓舞",
                "满足",
                "知足",
                "惬意",
                "安心",
                "安宁",
                "平和",
                "平静",
                "祥和",
                "自信",
                "勇敢",
                "坚强",
                "乐观",
                "积极",
                "向上",
                "进取",
                "奋进",
            ]
            .into_iter()
            .map(String::from),
        );

        let mut negative_words = HashSet::new();
        negative_words.extend(
            vec![
                "难过", "伤心", "痛苦", "悲伤", "忧愁", "烦恼", "苦闷", "郁闷", "焦虑", "担心",
                "害怕", "恐惧", "紧张", "不安", "慌张", "惊慌", "生气", "愤怒", "恼火", "气愤",
                "烦躁", "暴躁", "恼怒", "愤懑", "失望", "绝望", "沮丧", "消沉", "低落", "颓废",
                "萎靡", "疲惫", "孤独", "寂寞", "空虚", "无助", "无奈", "无望", "无力", "无助",
                "自卑", "自责", "内疚", "羞愧", "惭愧", "惶恐", "惊恐", "惊惧",
            ]
            .into_iter()
            .map(String::from),
        );

        let positive_patterns = vec![
            r"(?i)我.*?(?:很|非常|特别|真的|确实)?(?:开心|快乐|高兴|幸福|满意|喜欢|爱|感激)",
            r"(?i)(?:让|使).*?(?:很|非常|特别|真的|确实)?(?:开心|快乐|高兴|幸福|满意|喜欢|爱|感激)",
            r"(?i)感觉.*?(?:很|非常|特别|真的|确实)?(?:好|棒|妙|美|温暖|舒服|放松|轻松)",
            r"(?i)充满.*?(?:希望|期待|憧憬|动力|信心|勇气|力量|热情)",
            r"(?i)我.*?(?:希望|期待|憧憬|向往|渴望|追求|梦想|理想)",
        ]
        .into_iter()
        .map(|p| Regex::new(p).unwrap())
        .collect();

        let negative_patterns = vec![
            // 明确的负面情绪表达
            r"(?i)我.*?(?:很|非常|特别|真的|确实)?(?:难过|伤心|痛苦|悲伤|忧愁|烦恼|苦闷|郁闷)",
            r"(?i)(?:让|使).*?(?:很|非常|特别|真的|确实)?(?:难过|伤心|痛苦|悲伤|忧愁|烦恼|苦闷|郁闷)",
            r"(?i)感觉.*?(?:很|非常|特别|真的|确实)?(?:糟|差|坏|难|累|烦|乱|闷)",
            r"(?i)充满.*?(?:恐惧|焦虑|担忧|不安|压力|困扰|烦恼|痛苦)",
            r"(?i)我.*?(?:害怕|担心|焦虑|恐惧|紧张|不安|慌张|惊慌)",
            
            // 自杀倾向相关 - 需要更明确的上下文
            r"(?i)我.*?(?:想要|要|准备|打算|决定).*?(?:自杀|结束生命)",
            r"(?i)我.*?(?:活着|生存).*?没有.*?意义",
            r"(?i)我.*?(?:不想|不愿|不要).*?活着",
            
            // 极度疲惫或绝望
            r"(?i)我.*?(?:真的|确实|已经).*?(?:撑不住|坚持不下去)了",
            r"(?i)我.*?(?:身心|精神|心理).*?(?:崩溃|极限)",
        ].into_iter().map(|p| Regex::new(p).unwrap()).collect();

        Self {
            positive_patterns,
            negative_patterns,
            positive_words,
            negative_words,
        }
    }

    fn analyze_emotion(&self, input: &str, tokens: &[String]) -> Option<Emotion> {
        // 检查危机模式的正则表达式
        for pattern in &self.negative_patterns {
            if pattern.is_match(input) {
                // 对于自杀相关的模式，需要更严格的判断
                if input.contains("自杀") || input.contains("结束生命") {
                    if pattern.to_string().contains("想要|要|准备|打算|决定") 
                        && (input.contains("我") || input.contains("想")) {
                        return Some(Emotion::Negative("绝望".to_string()));
                    }
                } else {
                    return Some(Emotion::Negative("痛苦".to_string()));
                }
            }
        }

        // 检查积极模式的正则表达式
        for pattern in &self.positive_patterns {
            if pattern.is_match(input) {
                return Some(Emotion::Positive("开心".to_string()));
            }
        }

        // 统计情感词出现次数
        let mut positive_count = 0;
        let mut negative_count = 0;

        for token in tokens {
            if self.positive_words.contains(token) {
                positive_count += 1;
            }
            if self.negative_words.contains(token) {
                negative_count += 1;
            }
        }

        // 根据情感词出现次数判断整体情感
        match (positive_count, negative_count) {
            (p, n) if p > n => Some(Emotion::Positive("开心".to_string())),
            (p, n) if p < n => Some(Emotion::Negative("难过".to_string())),
            (p, n) if p == n && p > 0 => Some(Emotion::Neutral),
            _ => None,
        }
    }
}

impl DialoguePass for EmotionPass {
    fn process(&self, mut context: DialogueContext) -> DialogueContext {
        // 如果已经有情感分析结果，直接返回
        if context.emotion.is_some() {
            return context;
        }

        // 分析情感
        if let Some(emotion) = self.analyze_emotion(&context.input, &context.tokens) {
            context.emotion = Some(emotion);
        }

        context
    }
}
