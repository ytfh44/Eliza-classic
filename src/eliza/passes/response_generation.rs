use super::DialoguePass;
use crate::eliza::context::DialogueContext;
use crate::eliza::types::{
    Emotion, EmotionIntensity, RelationType, ResponseType, StructureType, TimeFrame, Topic,
};
use rand::seq::SliceRandom;
use std::collections::HashMap;

pub struct ResponseGenerationPass {
    response_templates: HashMap<ResponseType, Vec<String>>,
}

impl ResponseGenerationPass {
    fn format_emotion(&self, emotion: &Emotion) -> String {
        match emotion {
            Emotion::Positive(word) => word.clone(),
            Emotion::Negative(word) => word.clone(),
            Emotion::Neutral => "平静".to_string(),
        }
    }

    fn format_topic(&self, topic: &Topic) -> String {
        match topic {
            Topic::Greeting => "打招呼",
            Topic::Study => "学习",
            Topic::Work => "工作",
            Topic::Relationship => "人际关系",
            Topic::Family => "家庭",
            Topic::Health => "健康",
            Topic::Hobby => "兴趣爱好",
            Topic::SelfIdentity => "自我认知",
            Topic::Aspiration => "理想",
            Topic::TimeRelated => "时间",
            Topic::Comparison => "比较",
            Topic::LifeStyle => "生活方式",
            Topic::MentalHealth => "心理健康",
            Topic::EmotionalCrisis => "情感危机",
            Topic::SuicidalThought => "自杀倾向",
            Topic::PhysicalSymptom => "身体症状",
            Topic::Finance => "财务",
            Topic::Career => "职业",
            Topic::Future => "未来",
            Topic::Question => "问题",
            Topic::General => "这件事",
        }
        .to_string()
    }

    fn format_emotion_intensity(&self, intensity: &EmotionIntensity) -> String {
        match intensity {
            EmotionIntensity::Mild => "有点",
            EmotionIntensity::Moderate => "比较",
            EmotionIntensity::Strong => "非常",
            EmotionIntensity::Extreme => "极度",
        }
        .to_string()
    }

    fn format_structure_type(&self, structure: &StructureType) -> String {
        match structure {
            StructureType::Statement => "陈述",
            StructureType::Question => "疑问",
            StructureType::Condition => "条件",
            StructureType::Comparison => "比较",
            StructureType::Causation => "因果",
            StructureType::Sequence => "时序",
            StructureType::Contrast => "对比",
            StructureType::Hypothesis => "假设",
        }
        .to_string()
    }

    fn format_time_frame(&self, time_frame: &TimeFrame) -> String {
        match time_frame {
            TimeFrame::Past => "过去",
            TimeFrame::Present => "现在",
            TimeFrame::Future => "将来",
            TimeFrame::Habitual => "平常",
            TimeFrame::Hypothetical => "假设",
        }
        .to_string()
    }

    fn format_relation_type(&self, relation: &RelationType) -> String {
        match relation {
            RelationType::Family => "家人",
            RelationType::Friend => "朋友",
            RelationType::Colleague => "同事",
            RelationType::Romantic => "恋人",
            RelationType::Professional => "专业关系",
            RelationType::Social => "社交关系",
            RelationType::SelfRelation => "自己",
        }
        .to_string()
    }

    pub fn new() -> Self {
        let mut templates = HashMap::new();

        // Support回应 - 危机情况优先
        templates.insert(ResponseType::Support, vec![
            // 自杀倾向回应 - 仅在明确检测到相关倾向时使用
            "我能感受到你现在非常痛苦。生命是宝贵的，让我们一起寻求专业帮助。你可以拨打免费心理咨询热线：400-161-9995。",
            "我很关心你的安全。不管现在的处境有多困难，一定还有其他的解决方法。建议你联系心理咨询热线：400-161-9995。",
            "你的生命对这个世界来说是独特而重要的。让我们冷静下来，一起寻求专业的帮助。全国心理援助热线：400-161-9995。",
            
            // 情绪困扰回应
            "听起来你{emotion_intensity}{emotion}，能和我说说具体发生了什么吗？",
            "我能感受到你现在很{emotion}，愿意和我分享更多吗？",
            "面对这种情况感到{emotion}是很自然的，你想聊聊具体的原因吗？",
            "你提到感到{emotion}，我很理解这种感受。能告诉我是什么让你有这样的感觉吗？",
            "在{time_frame}感到{emotion}是很正常的，你觉得是什么导致了这种感觉？",
            "面对{relation_type}时感到{emotion}，你最需要的是什么？",
            
            // 积极支持回应
            "我很高兴听到你愿意分享这些想法和感受。",
            "谢谢你的信任。让我们一起探讨这个问题。",
            "你愿意说出这些感受是很勇敢的，我在这里倾听。",
            "分享内心的想法需要勇气，我很感谢你的信任。"
        ].into_iter().map(String::from).collect());

        // Explore回应
        templates.insert(
            ResponseType::Explore,
            vec![
                "你提到{key_phrase}，能分享更多相关的经历吗？",
                "关于{topic}这个话题，你有什么特别的想法？",
                "从{time_frame}到现在，这件事有什么变化吗？",
                "在{relation_type}关系中，你觉得最重要的是什么？",
                "这种{structure_type}的思考方式很有趣，能展开说说吗？",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        );

        // Guide回应
        templates.insert(
            ResponseType::Guide,
            vec![
                "面对这种{structure_type}的情况，你有没有考虑过其他可能性？",
                "如果从{relation_type}的角度来看这个问题，会有什么不同？",
                "在{time_frame}的基础上，你觉得未来可能会有什么改变？",
                "当你感到{emotion_intensity}{emotion}时，有什么方法可以帮助你调整吗？",
                "关于{topic}，你最希望达到什么样的状态？",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        );

        // Challenge回应
        templates.insert(
            ResponseType::Challenge,
            vec![
                "你确定这种{structure_type}的想法是完全正确的吗？",
                "如果换个角度看{topic}这件事，会不会有不同的理解？",
                "为什么你认为在{time_frame}一定要这样做？",
                "这种{emotion}的反应可能有些过度，你觉得呢？",
                "你说的{key_phrase}，是基于什么样的经验得出的？",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        );

        // Reframe回应
        templates.insert(
            ResponseType::Reframe,
            vec![
                "如果把这种{emotion}的经历看作一次学习机会，会有什么发现？",
                "也许{relation_type}的这种行为有其他原因，你觉得呢？",
                "从{structure_type}的角度来看，这个问题还有其他解释吗？",
                "与其说是{topic}的问题，会不会是一个成长的机会？",
                "这个{time_frame}的经历，对现在的你有什么启发？",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        );

        // Empathize回应
        templates.insert(
            ResponseType::Empathize,
            vec![
                "我能理解你在{topic}上的感受，这确实不容易。",
                "面对{relation_type}的情况，你的感受是很自然的。",
                "这种{emotion}的体验一定让你很困扰，我在这里听你说。",
                "在{time_frame}经历这些，一定需要很大的勇气。",
                "你的{emotion}是完全可以理解的，要不要多说说？",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        );

        // Encourage回应
        templates.insert(
            ResponseType::Encourage,
            vec![
                "你在{topic}上已经做得很好了，继续保持这种态度。",
                "相信通过你的努力，这个{structure_type}的情况会得到改善。",
                "你的想法很有价值，不妨再多尝试一些可能性。",
                "每个{time_frame}都是新的机会，我相信你有能力面对。",
                "这种积极的态度很棒，让我们一起探索更多可能。",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        );

        // Clarify回应
        templates.insert(
            ResponseType::Clarify,
            vec![
                "关于{topic}，你能具体说说你的想法吗？",
                "这个{structure_type}的问题对你来说意味着什么？",
                "你提到{key_phrase}，能详细解释一下吗？",
                "在{time_frame}发生这些事时，你是怎么想的？",
                "面对{relation_type}的情况，你最关心的是什么？",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        );

        // Summarize回应
        templates.insert(
            ResponseType::Summarize,
            vec![
                "让我们梳理一下，在{topic}这件事上...",
                "总的来说，这个{structure_type}的情况主要是...",
                "从{time_frame}到现在的变化，主要体现在...",
                "关于{relation_type}的问题，核心似乎是...",
                "你的{emotion}感受，主要来源于...",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        );

        // 医疗建议回应
        templates.insert(ResponseType::MedicalAdvice, vec![
            "我注意到你提到了{topic}。作为心理治疗师，我建议你及时就医检查。不过我们可以聊聊这个症状给你带来的困扰。",
            "听到你{topic}，我很理解你的不适。虽然我是心理治疗师，不能给出医疗建议，但建议你去看专科医生。同时，我们可以讨论如何调适因身体不适带来的情绪问题。",
            "身体不适确实会影响心情。作为心理治疗师，我建议你先去医院就医。等你方便时，我们可以继续探讨如何面对这些症状带来的压力。",
            "我理解{topic}让你很困扰。作为心理治疗师，我更专注于心理层面的帮助。建议你先就医检查，之后我们可以聊聊如何调适心态。",
            "你说的{topic}听起来需要医生的专业诊断。虽然我是心理治疗师，但我建议你先去医院检查。同时，我们可以讨论如何保持积极的心态。",
            "面对{topic}这样的症状，及时就医很重要。作为心理治疗师，我可以帮你处理因身体不适产生的焦虑和担忧，但医疗问题还是需要去医院。",
            "我能感受到{topic}给你带来了困扰。建议你先去医院做个检查，作为心理治疗师，我可以继续和你探讨如何调适心理状态。",
            "这种{topic}的症状最好去医院检查。虽然我是心理治疗师，不能给出医疗建议，但我们可以聊聊如何面对这个状况。",
            "听你描述的{topic}，建议及时就医。作为心理治疗师，我更关注这些症状对你心理的影响，我们可以聊聊这方面的困扰。",
            "对于{topic}这样的情况，专业医生的诊断很重要。作为心理治疗师，我可以帮你处理因身体不适带来的情绪问题。"
        ].into_iter().map(String::from).collect());

        // 组合回应
        templates.insert(ResponseType::Combined, vec![
            "我注意到你提到了{physical_topic}，同时也在经历{emotional_topic}。作为心理治疗师，我建议你先去医院检查身体症状，同时我们可以聊聊{emotional_topic}对你的影响。",
            "听起来{emotional_topic}让你很困扰，而且还出现了{physical_topic}。建议你先就医检查身体状况，之后我们可以继续探讨{emotional_topic}带来的情绪问题。",
            "你提到{physical_topic}和{emotional_topic}，这两者可能是相互影响的。建议你先去医院检查身体症状，同时我们可以讨论如何处理{emotional_topic}的问题。",
            "面对{emotional_topic}的同时还要应对{physical_topic}确实不容易。建议你先关注身体健康，去医院检查一下，然后我们可以继续探讨{emotional_topic}的困扰。"
        ].into_iter().map(String::from).collect());

        Self {
            response_templates: templates,
        }
    }
}

impl DialoguePass for ResponseGenerationPass {
    fn process(&self, mut context: DialogueContext) -> DialogueContext {
        if context.selected_response.is_some() {
            return context;
        }

        if let Some(response_type) = &context.response_type {
            if let Some(templates) = self.response_templates.get(response_type) {
                let mut response = templates.choose(&mut rand::thread_rng()).unwrap().clone();

                // 处理组合回应的特殊替换
                if response_type == &ResponseType::Combined {
                    let physical_topic = context
                        .topics
                        .iter()
                        .find(|&t| t == &Topic::PhysicalSymptom)
                        .map(|t| self.format_topic(t))
                        .unwrap_or_else(|| "身体不适".to_string());

                    let emotional_topic = context
                        .topics
                        .iter()
                        .find(|&t| t != &Topic::PhysicalSymptom)
                        .map(|t| self.format_topic(t))
                        .unwrap_or_else(|| "情绪问题".to_string());

                    response = response.replace("{physical_topic}", &physical_topic);
                    response = response.replace("{emotional_topic}", &emotional_topic);
                }

                // 常规替换 - 为所有可能的占位符提供默认值
                let emotion_intensity = context
                    .emotion_intensity
                    .as_ref()
                    .map(|i| self.format_emotion_intensity(i))
                    .unwrap_or_else(|| "".to_string());
                response = response.replace("{emotion_intensity}", &emotion_intensity);

                let emotion = context
                    .emotion
                    .as_ref()
                    .map(|e| self.format_emotion(e))
                    .unwrap_or_else(|| "困扰".to_string());
                response = response.replace("{emotion}", &emotion);

                let topic = context
                    .topics
                    .iter()
                    .next()
                    .map(|t| self.format_topic(t))
                    .unwrap_or_else(|| "这件事".to_string());
                response = response.replace("{topic}", &topic);

                let structure_type = context
                    .structure_type
                    .as_ref()
                    .map(|s| self.format_structure_type(s))
                    .unwrap_or_else(|| "这种".to_string());
                response = response.replace("{structure_type}", &structure_type);

                let time_frame = context
                    .time_frame
                    .as_ref()
                    .map(|t| self.format_time_frame(t))
                    .unwrap_or_else(|| "现在".to_string());
                response = response.replace("{time_frame}", &time_frame);

                let relation_type = context
                    .relation_type
                    .as_ref()
                    .map(|r| self.format_relation_type(r))
                    .unwrap_or_else(|| "这种情况".to_string());
                response = response.replace("{relation_type}", &relation_type);

                let key_phrase = context
                    .key_phrases
                    .last()
                    .cloned()
                    .unwrap_or_else(|| "这个问题".to_string());
                response = response.replace("{key_phrase}", &key_phrase);

                context.selected_response = Some(response);
                return context;
            }
        }

        context.selected_response = Some("我不太明白，能换个方式说明吗？".to_string());
        context
    }
}
