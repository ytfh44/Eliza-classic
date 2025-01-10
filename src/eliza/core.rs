use jieba_rs::Jieba;
use crate::eliza::context::DialogueContext;
use crate::eliza::passes::{
    DialoguePass,
    TokenizationPass,
    EmotionPass,
    TopicPass,
    ResponseTypePass,
    ReferencePass,
    ResponseGenerationPass,
    StructurePass,
    TimeFramePass,
    EmotionIntensityPass,
    RelationPass,
};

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
        context.selected_response.unwrap_or_else(|| "我不太明白，能换个方式说明吗？".to_string())
    }
} 