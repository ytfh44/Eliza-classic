use super::DialoguePass;
use crate::eliza::context::DialogueContext;
use crate::eliza::types::{Emotion, ResponseType, Topic};
use regex::Regex;

pub struct ResponseTypePass {
    crisis_patterns: Vec<Regex>,
}

impl ResponseTypePass {
    pub fn new() -> Self {
        let crisis_patterns = vec![
            r"(?i)我.*?(?:想要|要)?(?:自杀|结束生命|死|消失|解脱)",
            r"(?i)活着.*?(?:没有|没).*?意义",
            r"(?i)(?:好|很|非常)想死",
            r"(?i)撑不住了",
            r"(?i)活不下去",
            r"(?i)没有活下去的意义",
            r"(?i)想结束一切",
            r"(?i)不想活了",
            r"(?i)活着好累",
            r"(?i)好想永远睡去",
        ]
        .into_iter()
        .map(|p| Regex::new(p).unwrap())
        .collect();

        Self { crisis_patterns }
    }

    fn is_crisis_situation(&self, input: &str) -> bool {
        self.crisis_patterns
            .iter()
            .any(|pattern| pattern.is_match(input))
    }

    fn select_response_type(&self, context: &DialogueContext) -> ResponseType {
        // 检查是否是危机情况
        if self.is_crisis_situation(&context.input) {
            return ResponseType::Support;
        }

        // 检查是否有身体症状
        let has_physical_symptom = context.topics.contains(&Topic::PhysicalSymptom);
        let has_emotional_topic = context.topics.iter().any(|t| match t {
            Topic::PhysicalSymptom => false,
            _ => true,
        });

        // 如果同时有身体症状和情感话题，使用组合回应
        if has_physical_symptom && has_emotional_topic {
            return ResponseType::Combined;
        }

        // 如果只有身体症状，使用医疗建议回应
        if has_physical_symptom {
            return ResponseType::MedicalAdvice;
        }

        // 根据情感和话题选择回应类型
        match (&context.emotion, context.topics.iter().next()) {
            // 问候模式
            (_, Some(Topic::Greeting)) => ResponseType::Empathize,

            // 强烈负面情感需要支持
            (Some(Emotion::Negative(_)), _) => ResponseType::Support,

            // 自我认知相关话题需要引导
            (_, Some(Topic::SelfIdentity)) => ResponseType::Guide,

            // 理想抱负相关话题需要鼓励
            (_, Some(Topic::Aspiration)) => ResponseType::Encourage,

            // 问题类型需要澄清
            (_, Some(Topic::Question)) => ResponseType::Clarify,

            // 比较类型需要重新框架
            (_, Some(Topic::Comparison)) => ResponseType::Reframe,

            // 时间相关话题需要探索
            (_, Some(Topic::TimeRelated)) => ResponseType::Explore,

            // 其他情况使用探索性回应
            _ => ResponseType::Explore,
        }
    }
}

impl DialoguePass for ResponseTypePass {
    fn process(&self, mut context: DialogueContext) -> DialogueContext {
        // 如果已经有回应类型，直接返回
        if context.response_type.is_some() {
            return context;
        }

        // 选择回应类型
        context.response_type = Some(self.select_response_type(&context));

        context
    }
}
