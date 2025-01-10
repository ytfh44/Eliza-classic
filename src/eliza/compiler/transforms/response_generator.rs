use super::{Transform, TransformConfig};
use crate::eliza::compiler::lang_node::LangNode;
use crate::eliza::types::{Emotion, EmotionIntensity, ResponseType, Topic};
use std::collections::HashMap;

pub struct ResponseGenerator {
    templates: HashMap<ResponseType, Vec<String>>,
    emotion_templates: HashMap<Emotion, Vec<String>>,
    topic_templates: HashMap<Topic, Vec<String>>,
    fallback_templates: Vec<String>,
}

impl ResponseGenerator {
    pub fn new() -> Self {
        let mut templates = HashMap::new();
        let mut emotion_templates = HashMap::new();
        let mut topic_templates = HashMap::new();

        // 初始化基础模板
        templates.insert(
            ResponseType::Explore,
            vec![
                "你提到{key_phrase}，能详细说说这方面的想法吗？".to_string(),
                "关于{key_phrase}，你最关心的是什么？".to_string(),
                "在{key_phrase}这件事上，你期待达到什么样的结果？".to_string(),
                "你对{key_phrase}有什么特别的看法吗？".to_string(),
                "能跟我分享更多关于{key_phrase}的经历吗？".to_string(),
            ],
        );

        templates.insert(
            ResponseType::Guide,
            vec![
                "关于{key_phrase}，你有没有考虑过其他的可能性？".to_string(),
                "在{key_phrase}这方面，也许可以尝试一些新的方法。".to_string(),
                "面对{key_phrase}的困扰，你觉得最重要的是什么？".to_string(),
                "如果从另一个角度看{key_phrase}，你觉得会有什么不同吗？".to_string(),
                "让我们一起探讨如何更好地处理{key_phrase}。".to_string(),
            ],
        );

        templates.insert(
            ResponseType::Empathize,
            vec![
                "我能感受到{key_phrase}让你感到{emotion}。".to_string(),
                "面对{key_phrase}时感到{emotion}是很自然的。".to_string(),
                "这种{emotion}的感受我能理解，要不要说说具体的情况？".to_string(),
                "{key_phrase}确实容易让人感到{emotion}，你想聊聊吗？".to_string(),
                "我理解{key_phrase}让你感到{emotion}，需要我听你说说吗？".to_string(),
            ],
        );

        templates.insert(
            ResponseType::Clarify,
            vec![
                "你说的{key_phrase}具体是指什么情况？".to_string(),
                "能具体说说你对{key_phrase}的想法吗？".to_string(),
                "关于{key_phrase}，你最想弄清楚什么？".to_string(),
                "让我确认一下，你是说{key_phrase}让你感到困扰？".to_string(),
                "你能举个例子说明这个{key_phrase}吗？".to_string(),
            ],
        );

        templates.insert(ResponseType::EmergencyHelp, vec![
            "我能感受到你现在非常痛苦，但请记住生命是宝贵的。让我们一起寻求专业帮助，你可以拨打免费心理咨询热线：400-161-9995。".to_string(),
            "我很关心你的安全。不管现在的处境有多困难，一定还有其他的解决方法。建议你立即联系心理咨询热线：400-161-9995。".to_string(),
            "你的生命对这个世界来说是独特而重要的。让我们先冷静下来，一起寻求专业的帮助。全国心理援助热线：400-161-9995。".to_string(),
        ]);

        // 初始化情感模板
        emotion_templates.insert(
            Emotion::Negative("难过".to_string()),
            vec![
                "我理解这种难过的感觉，要不要说说具体发生了什么？".to_string(),
                "感到难过是很自然的，愿意和我分享更多吗？".to_string(),
            ],
        );

        emotion_templates.insert(
            Emotion::Negative("焦虑".to_string()),
            vec![
                "焦虑确实会让人很不舒服，我们可以一起探讨如何缓解。".to_string(),
                "面对焦虑的时候，深呼吸可能会有帮助。你想聊聊是什么让你感到焦虑吗？".to_string(),
            ],
        );

        // 初始化话题模板
        topic_templates.insert(
            Topic::Study,
            vec![
                "关于学习这件事，你最关心的是什么？".to_string(),
                "在学习过程中，你遇到了什么具体的困难吗？".to_string(),
                "对于未来的学习规划，你有什么想法？".to_string(),
            ],
        );

        topic_templates.insert(
            Topic::Work,
            vec![
                "工作中遇到了什么具体的问题吗？".to_string(),
                "对于目前的工作状况，你最希望改善的是什么？".to_string(),
                "关于职业发展，你有什么规划？".to_string(),
            ],
        );

        topic_templates.insert(
            Topic::Relationship,
            vec![
                "在人际关系中，你最在意的是什么？".to_string(),
                "这种情况对你的影响有多大？".to_string(),
                "你期待的理想关系状态是怎样的？".to_string(),
            ],
        );

        let fallback_templates = vec![
            "能告诉我更多细节吗？".to_string(),
            "这件事对你来说意味着什么？".to_string(),
            "你对这个情况有什么想法？".to_string(),
            "我在听，请继续说下去。".to_string(),
        ];

        Self {
            templates,
            emotion_templates,
            topic_templates,
            fallback_templates,
        }
    }

    /// 选择合适的模板
    fn select_template(&self, config: &TransformConfig) -> String {
        use rand::seq::SliceRandom;
        let mut rng = rand::thread_rng();

        // 优先使用 ResponseType 对应的模板
        if let Some(response_type) = &config.response_type {
            if let Some(templates) = self.templates.get(response_type) {
                if let Some(template) = templates.choose(&mut rng) {
                    return template.clone();
                }
            }
        }

        // 其次使用情感模板
        if let Some(emotion) = &config.emotion {
            if let Some(templates) = self.emotion_templates.get(emotion) {
                if let Some(template) = templates.choose(&mut rng) {
                    return template.clone();
                }
            }
        }

        // 再次使用话题模板
        if let Some(topic) = &config.topic {
            if let Some(templates) = self.topic_templates.get(topic) {
                if let Some(template) = templates.choose(&mut rng) {
                    return template.clone();
                }
            }
        }

        // 最后使用后备模板
        self.fallback_templates
            .choose(&mut rng)
            .map(|s| s.clone())
            .unwrap_or_else(|| "我明白了，请继续说下去。".to_string())
    }
}

impl Transform for ResponseGenerator {
    fn name(&self) -> &'static str {
        "ResponseGenerator"
    }

    fn transform(&self, node: &LangNode, config: &TransformConfig) -> LangNode {
        let mut transformed = node.clone();

        // 选择合适的模板
        let template = self.select_template(config);

        // 替换模板中的占位符
        let mut response = template;

        // 替换关键短语
        response = response.replace("{key_phrase}", &node.text);

        // 替换情感
        if let Some(emotion) = &config.emotion {
            match emotion {
                Emotion::Positive(e) | Emotion::Negative(e) => {
                    response = response.replace("{emotion}", e);
                }
                Emotion::Neutral => {
                    response = response.replace("{emotion}", "平静");
                }
            }
        }

        transformed.text = response;
        transformed
    }
}
