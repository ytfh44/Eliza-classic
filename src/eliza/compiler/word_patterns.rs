use std::collections::HashMap;
use lazy_static::lazy_static;
use jieba_rs::{Jieba, TokenizeMode};

// 词性标记
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WordType {
    // 实体词
    Noun,           // 名词
    Verb,           // 动词
    Adjective,      // 形容词
    Adverb,        // 副词
    Pronoun,       // 代词
    Numeral,       // 数词
    
    // 虚词
    Preposition,   // 介词
    Conjunction,   // 连词
    Auxiliary,     // 助词
    Particle,      // 语气词
    
    // 特殊
    Punctuation,   // 标点
    Unknown,       // 未知
    MentalHealth,  // 心理健康
    Emotion,       // 情感
    General,      // 一般
}

// 关系类型
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RelationType {
    // 基本句法关系
    Subject,        // 主语关系
    Predicate,      // 谓语关系
    Object,         // 宾语关系
    Attribute,      // 定语关系
    Adverbial,      // 状语关系
    Complement,     // 补语关系
    
    // 复杂句法关系
    Coordination,   // 并列关系
    Progression,    // 递进关系
    Causation,      // 因果关系
    Condition,      // 条件关系
    Purpose,        // 目的关系
    Concession,     // 让步关系
    Hypothesis,     // 假设关系
    
    // 时序关系
    Sequence,       // 顺序关系
    Parallel,       // 同时关系
    Contrast,       // 对比关系
    SuicidalIntent, // 自杀倾向
}

lazy_static! {
    static ref JIEBA: Jieba = Jieba::new();

    // 词性映射表 - 从jieba词性到我们的WordType
    static ref POS_MAP: HashMap<&'static str, WordType> = {
        let mut map = HashMap::new();
        // 名词类
        map.insert("n", WordType::Noun);      // 普通名词
        map.insert("nr", WordType::Noun);     // 人名
        map.insert("ns", WordType::Noun);     // 地名
        map.insert("nt", WordType::Noun);     // 机构名
        map.insert("nz", WordType::Noun);     // 其他专名
        
        // 动词类
        map.insert("v", WordType::Verb);      // 普通动词
        map.insert("vd", WordType::Verb);     // 动副词
        map.insert("vn", WordType::Verb);     // 名动词
        
        // 形容词类
        map.insert("a", WordType::Adjective); // 形容词
        map.insert("ad", WordType::Adjective);// 副形词
        map.insert("an", WordType::Adjective);// 名形词
        
        // 代词类
        map.insert("r", WordType::Pronoun);   // 代词
        
        // 数词和量词
        map.insert("m", WordType::Numeral);   // 数词
        map.insert("q", WordType::Numeral);   // 量词
        
        // 副词
        map.insert("d", WordType::Adverb);    // 副词
        
        // 介词
        map.insert("p", WordType::Preposition); // 介词
        
        // 连词
        map.insert("c", WordType::Conjunction); // 连词
        
        // 助词
        map.insert("u", WordType::Auxiliary);   // 助词
        map.insert("ud", WordType::Auxiliary);  // 结构助词
        map.insert("uj", WordType::Auxiliary);  // 结构助词的
        map.insert("ul", WordType::Auxiliary);  // 时态助词了
        map.insert("uz", WordType::Auxiliary);  // 时态助词着
        map.insert("ug", WordType::Auxiliary);  // 时态助词过
        
        // 语气词
        map.insert("y", WordType::Particle);    // 语气词
        
        // 标点符号
        map.insert("w", WordType::Punctuation); // 标点符号
        
        map
    };

    // 关系词表
    static ref RELATION_WORDS: HashMap<&'static str, RelationType> = {
        let mut map = HashMap::new();
        
        // 因果关系词
        map.insert("因为", RelationType::Causation);
        map.insert("所以", RelationType::Causation);
        map.insert("由于", RelationType::Causation);
        map.insert("导致", RelationType::Causation);
        map.insert("致使", RelationType::Causation);
        map.insert("引起", RelationType::Causation);
        map.insert("造成", RelationType::Causation);
        
        // 条件关系词
        map.insert("如果", RelationType::Condition);
        map.insert("要是", RelationType::Condition);
        map.insert("假如", RelationType::Condition);
        map.insert("除非", RelationType::Condition);
        map.insert("只要", RelationType::Condition);
        map.insert("一旦", RelationType::Condition);
        
        // 目的关系词
        map.insert("为了", RelationType::Purpose);
        map.insert("以便", RelationType::Purpose);
        map.insert("用来", RelationType::Purpose);
        map.insert("目的是", RelationType::Purpose);
        
        // 让步关系词
        map.insert("虽然", RelationType::Concession);
        map.insert("尽管", RelationType::Concession);
        map.insert("即使", RelationType::Concession);
        map.insert("哪怕", RelationType::Concession);
        map.insert("就算", RelationType::Concession);
        
        // 假设关系词
        map.insert("假设", RelationType::Hypothesis);
        map.insert("假如", RelationType::Hypothesis);
        map.insert("要是", RelationType::Hypothesis);
        map.insert("如果", RelationType::Hypothesis);
        
        // 并列关系词
        map.insert("和", RelationType::Coordination);
        map.insert("与", RelationType::Coordination);
        map.insert("而且", RelationType::Coordination);
        map.insert("并且", RelationType::Coordination);
        map.insert("以及", RelationType::Coordination);
        
        // 递进关系词
        map.insert("而且", RelationType::Progression);
        map.insert("况且", RelationType::Progression);
        map.insert("不但", RelationType::Progression);
        map.insert("何况", RelationType::Progression);
        map.insert("甚至", RelationType::Progression);
        
        // 时序关系词
        map.insert("首先", RelationType::Sequence);
        map.insert("然后", RelationType::Sequence);
        map.insert("接着", RelationType::Sequence);
        map.insert("最后", RelationType::Sequence);
        map.insert("之前", RelationType::Sequence);
        map.insert("之后", RelationType::Sequence);
        
        // 对比关系词
        map.insert("相比", RelationType::Contrast);
        map.insert("反而", RelationType::Contrast);
        map.insert("却", RelationType::Contrast);
        map.insert("但是", RelationType::Contrast);
        map.insert("然而", RelationType::Contrast);
        
        // 自杀倾向
        map.insert("想要自杀", RelationType::SuicidalIntent);
        map.insert("想自杀", RelationType::SuicidalIntent);
        map.insert("要自杀", RelationType::SuicidalIntent);
        map.insert("活不下去", RelationType::SuicidalIntent);
        map.insert("想死", RelationType::SuicidalIntent);
        
        map
    };
}

/// 分词结果
#[derive(Debug, Clone)]
pub struct TokenInfo {
    pub text: String,
    pub word_type: WordType,
    pub relation_type: Option<RelationType>,
}

/// 对文本进行分词和词性标注
pub fn tokenize(text: &str) -> Vec<TokenInfo> {
    let mut tokens = Vec::new();
    
    // 使用jieba进行分词
    let words = JIEBA.tokenize(text, TokenizeMode::Search, false);
    
    for word in words {
        let word_text = word.word.to_string();
        
        // 由于jieba-rs不提供词性标注，我们使用简单的启发式规则
        let word_type = if RELATION_WORDS.contains_key(word.word) {
            WordType::Conjunction
        } else {
            // 这里可以添加更多启发式规则
            WordType::Unknown
        };
        
        // 检查是否是关系词
        let relation_type = RELATION_WORDS.get(word.word).cloned();
        
        tokens.push(TokenInfo {
            text: word_text,
            word_type,
            relation_type,
        });
    }
    
    tokens
}

/// 获取词的类型
pub fn get_word_type(word: &str) -> WordType {
    // 心理健康相关词汇
    let mental_health_words = vec![
        "自杀", "轻生", "死", "活不下去",
        "抑郁", "焦虑", "绝望", "痛苦",
        "没有希望", "活着没意思", "想结束",
    ];

    // 情感词汇
    let emotion_words = vec![
        "难过", "伤心", "悲伤", "痛苦",
        "压抑", "烦躁", "愤怒", "恐惧",
    ];

    if mental_health_words.iter().any(|&w| word.contains(w)) {
        WordType::MentalHealth
    } else if emotion_words.iter().any(|&w| word.contains(w)) {
        WordType::Emotion
    } else {
        WordType::General
    }
}

/// 获取关系类型
pub fn get_relation_type(word: &str) -> Option<RelationType> {
    RELATION_WORDS.get(word).cloned()
}

/// 检查句子是否匹配特定关系类型的模式
pub fn match_relation_pattern(text: &str, relation_type: &RelationType) -> bool {
    // 使用jieba分词
    let words = JIEBA.tokenize(text, TokenizeMode::Search, false);
    
    // 检查是否包含对应的关系词
    for word in words {
        if let Some(rel_type) = RELATION_WORDS.get(word.word) {
            if rel_type == relation_type {
                return true;
            }
        }
    }
    
    false
}

/// 分析句子的语法结构
pub fn analyze_syntax(text: &str) -> Vec<(RelationType, String)> {
    let mut relations = Vec::new();
    
    // 自杀倾向相关的关键词组合
    let suicidal_patterns = vec![
        ("想要自杀", RelationType::SuicidalIntent),
        ("想自杀", RelationType::SuicidalIntent),
        ("要自杀", RelationType::SuicidalIntent),
        ("活不下去", RelationType::SuicidalIntent),
        ("想死", RelationType::SuicidalIntent),
    ];

    // 检查自杀倾向
    for (pattern, relation) in suicidal_patterns {
        if text.contains(pattern) {
            relations.push((relation, pattern.to_string()));
        }
    }

    relations
} 