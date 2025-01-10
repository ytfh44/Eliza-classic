use super::{Transform, TransformConfig};
use crate::eliza::compiler::lang_node::LangNode;
use crate::eliza::types::{Emotion, EmotionIntensity, ResponseType, Topic};
use std::collections::HashMap;

pub struct EmotionAdjuster {
    // 情感词典
    emotion_words: HashMap<Emotion, Vec<String>>,
    // 情感强度修饰词
    intensity_modifiers: HashMap<EmotionIntensity, Vec<String>>,
    // 情感转换规则
    emotion_transitions: HashMap<(Emotion, Emotion), Vec<String>>,
}

impl EmotionAdjuster {
    pub fn new() -> Self {
        let mut emotion_words = HashMap::new();
        let mut intensity_modifiers = HashMap::new();
        let mut emotion_transitions = HashMap::new();

        // 初始化情感词典
        emotion_words.insert(
            Emotion::Negative("痛苦".to_string()),
            vec![
                "痛苦".to_string(),
                "难受".to_string(),
                "不舒服".to_string(),
                "头疼".to_string(),
                "自杀".to_string(),
                "绝望".to_string(),
            ],
        );

        emotion_words.insert(
            Emotion::Negative("焦虑".to_string()),
            vec![
                "焦虑".to_string(),
                "担心".to_string(),
                "害怕".to_string(),
                "紧张".to_string(),
            ],
        );

        // 初始化情感强度修饰词
        intensity_modifiers.insert(
            EmotionIntensity::Strong,
            vec![
                "非常".to_string(),
                "特别".to_string(),
                "极其".to_string(),
                "很".to_string(),
            ],
        );

        intensity_modifiers.insert(
            EmotionIntensity::Moderate,
            vec!["比较".to_string(), "有点".to_string(), "稍微".to_string()],
        );

        // 初始化情感转换规则
        emotion_transitions.insert(
            (
                Emotion::Negative("痛苦".to_string()),
                Emotion::Negative("焦虑".to_string()),
            ),
            vec![
                "这种痛苦确实让人焦虑".to_string(),
                "痛苦和焦虑往往是相互关联的".to_string(),
            ],
        );

        Self {
            emotion_words,
            intensity_modifiers,
            emotion_transitions,
        }
    }

    /// 识别情感类型
    fn identify_emotion(&self, node: &LangNode) -> Option<Emotion> {
        // 优先检查自杀相关词汇
        if node.text.contains("自杀") || node.text.contains("死") {
            return Some(Emotion::Negative("绝望".to_string()));
        }

        // 检查身体症状
        if node.text.contains("头疼") || node.text.contains("痛") {
            return Some(Emotion::Negative("痛苦".to_string()));
        }

        // 检查其他情感词
        for (emotion, words) in &self.emotion_words {
            if words.iter().any(|word| node.text.contains(word)) {
                return Some(emotion.clone());
            }
        }

        None
    }

    /// 识别情感强度
    fn identify_intensity(&self, node: &LangNode) -> EmotionIntensity {
        for (intensity, modifiers) in &self.intensity_modifiers {
            if modifiers
                .iter()
                .any(|modifier| node.text.contains(modifier))
            {
                return intensity.clone();
            }
        }
        EmotionIntensity::Moderate
    }
}

impl Transform for EmotionAdjuster {
    fn name(&self) -> &'static str {
        "EmotionAdjuster"
    }

    fn transform(&self, node: &LangNode, config: &TransformConfig) -> LangNode {
        let mut transformed = node.clone();
        let mut new_config = config.clone();

        // 识别情感
        if let Some(emotion) = self.identify_emotion(node) {
            new_config.emotion = Some(emotion.clone());

            // 对于特定情感设置相应的话题和响应类型
            match &emotion {
                Emotion::Negative(e) if e == "绝望" => {
                    new_config.topic = Some(Topic::SuicidalThought);
                    new_config.response_type = Some(ResponseType::EmergencyHelp);
                }
                Emotion::Negative(e) if e == "痛苦" => {
                    if node.text.contains("头疼") || node.text.contains("痛") {
                        new_config.topic = Some(Topic::PhysicalSymptom);
                        new_config.response_type = Some(ResponseType::MedicalAdvice);
                    } else {
                        new_config.topic = Some(Topic::EmotionalCrisis);
                        new_config.response_type = Some(ResponseType::EmotionalSupport);
                    }
                }
                Emotion::Negative(e) if e == "焦虑" => {
                    new_config.topic = Some(Topic::MentalHealth);
                    new_config.response_type = Some(ResponseType::EmotionalSupport);
                }
                _ => {}
            }
        }

        // 识别情感强度
        new_config.emotion_intensity = Some(self.identify_intensity(node));

        transformed
    }
}
