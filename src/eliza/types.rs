use std::hash::Hash;

// 情感类型
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Emotion {
    Positive(String),  // 积极情感及其关键词
    Negative(String),  // 消极情感及其关键词
    Neutral,
}

// 话题类型
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Topic {
    Greeting,
    Family,
    Work,
    Study,
    Relationship,
    SelfIdentity,
    Aspiration,
    TimeRelated,
    Comparison,
    LifeStyle,
    Health,
    PhysicalSymptom,  // 新增：生理症状
    Finance,
    Career,
    Hobby,
    Question,
    General,
}

// 回应类型
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ResponseType {
    Support,
    Explore,
    Guide,
    Challenge,
    Reframe,
    Empathize,
    Encourage,
    Clarify,
    Summarize,
    MedicalAdvice,
    Combined,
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