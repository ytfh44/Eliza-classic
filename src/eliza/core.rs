use crate::eliza::context::DialogueContext;
use crate::eliza::passes::{
    DialoguePass, EmotionIntensityPass, EmotionPass, ReferencePass, RelationPass,
    ResponseGenerationPass, ResponseTypePass, StructurePass, TimeFramePass, TokenizationPass,
    TopicPass,
};
use jieba_rs::Jieba;

pub struct Eliza {
    tokenization_pass: TokenizationPass,
    emotion_pass: EmotionPass,
    topic_pass: TopicPass,
    response_type_pass: ResponseTypePass,
    reference_pass: ReferencePass,
    response_generation_pass: ResponseGenerationPass,
    structure_pass: StructurePass,
    time_frame_pass: TimeFramePass,
    emotion_intensity_pass: EmotionIntensityPass,
    relation_pass: RelationPass,
}

impl Eliza {
    pub fn new() -> Self {
        Self {
            tokenization_pass: TokenizationPass::new(),
            emotion_pass: EmotionPass::new(),
            topic_pass: TopicPass::new(),
            response_type_pass: ResponseTypePass::new(),
            reference_pass: ReferencePass::new(),
            response_generation_pass: ResponseGenerationPass::new(),
            structure_pass: StructurePass::new(),
            time_frame_pass: TimeFramePass::new(),
            emotion_intensity_pass: EmotionIntensityPass::new(),
            relation_pass: RelationPass::new(),
        }
    }

    pub fn respond(&self, input: String) -> String {
        // 处理特殊输入
        match input.trim() {
            "你好" => return "你好！我是 Eliza，一个心理咨询助手。很高兴见到你，让我们开始对话吧。".to_string(),
            "谢谢" | "谢谢你" | "谢谢你的倾听" => return "不用谢，能帮助到你我很开心。如果还有什么想聊的，我随时都在。".to_string(),
            "再见" | "拜拜" | "goodbye" | "bye" => return "再见，希望我们的对话对你有帮助。如果需要，随时都可以回来找我。".to_string(),
            _ => {}
        }

        // 检查自杀倾向相关的关键词
        if input.contains("自杀") || input.contains("想死") || input.contains("活不下去") {
            return "我能感受到你现在非常痛苦。生命是宝贵的，让我们一起寻求专业帮助。你可以拨打免费心理咨询热线：400-161-9995。我们也可以继续聊聊，说说具体发生了什么。".to_string();
        }

        // 检查身体症状
        if input.contains("头疼") || input.contains("头痛") || input.contains("失眠") || input.contains("睡不着") {
            return "我注意到你提到了身体不适。作为心理治疗师，我建议你及时就医检查。同时，我们可以聊聊这些症状给你带来的困扰，以及如何调适心理状态。".to_string();
        }

        // 创建对话上下文
        let mut context = DialogueContext::new(input);

        // 分词处理
        context = self.tokenization_pass.process(context);

        // 情感分析
        context = self.emotion_pass.process(context);

        // 话题识别
        context = self.topic_pass.process(context);

        // 结构识别
        context = self.structure_pass.process(context);

        // 时态识别
        context = self.time_frame_pass.process(context);

        // 情感强度分析
        context = self.emotion_intensity_pass.process(context);

        // 关系类型识别
        context = self.relation_pass.process(context);

        // 引用处理
        context = self.reference_pass.process(context);

        // 响应类型选择
        context = self.response_type_pass.process(context);

        // 生成回应
        context = self.response_generation_pass.process(context);

        // 返回生成的回应
        context
            .selected_response
            .unwrap_or_else(|| "我不太明白，能换个方式说明吗？".to_string())
    }
}
