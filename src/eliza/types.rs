use std::hash::Hash;
use std::fmt;

// 情感类型
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Emotion {
    Positive(String),  // 积极情感及其关键词
    Negative(String),  // 消极情感及其关键词
    Neutral,
}

impl fmt::Display for Emotion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Emotion::Positive(word) => write!(f, "{}", word),
            Emotion::Negative(word) => write!(f, "{}", word),
            Emotion::Neutral => write!(f, "平静"),
        }
    }
}

// 话题类型
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Topic {
    Study,          // 学习
    Work,           // 工作
    Relationship,   // 人际关系
    Family,         // 家庭
    Health,         // 健康
    Hobby,          // 兴趣爱好
    Future,         // 未来规划
    MentalHealth,   // 心理健康
    EmotionalCrisis, // 情感危机
    SuicidalThought, // 自杀倾向
    PhysicalSymptom, // 身体症状
    Greeting,       // 打招呼
    SelfIdentity,   // 自我认知
    Aspiration,     // 理想抱负
    TimeRelated,    // 时间相关
    Comparison,     // 比较
    LifeStyle,      // 生活方式
    Finance,        // 财务
    Career,         // 职业发展
    Question,       // 问题
    General,        // 通用话题
}

// 回应类型
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ResponseType {
    Support,        // 支持
    Explore,        // 探索
    Guide,          // 引导
    Challenge,      // 挑战
    Reframe,        // 重构
    Empathize,      // 共情
    Encourage,      // 鼓励
    Clarify,        // 澄清
    Summarize,      // 总结
    MedicalAdvice,  // 医疗建议
    EmergencyHelp,  // 紧急帮助
    EmotionalSupport, // 情感支持
    Combined,       // 组合回应
}

// 语言结构类型
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum StructureType {
    Statement,      // 陈述
    Question,       // 问题
    Condition,      // 条件
    Comparison,     // 比较
    Causation,      // 因果
    Sequence,       // 时序
    Contrast,       // 对比
    Hypothesis,     // 假设
}

// 时态类型
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TimeFrame {
    Past,           // 过去
    Present,        // 现在
    Future,         // 未来
    Habitual,       // 习惯性
    Hypothetical,   // 假设性
}

// 情感强度
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EmotionIntensity {
    Mild,           // 轻微
    Moderate,       // 中等
    Strong,         // 强烈
    Extreme,        // 极端
}

// 关系类型
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RelationType {
    Family,         // 家庭关系
    Friend,         // 朋友关系
    Colleague,      // 同事关系
    Romantic,       // 恋爱关系
    Professional,   // 专业关系
    Social,         // 社交关系
    SelfRelation,   // 自我关系
} 