use super::{Transform, TransformConfig};
use crate::eliza::compiler::lang_node::{LangNode, NodeType};
use crate::eliza::types::{Emotion, ResponseType, StructureType, TimeFrame, Topic};
use std::collections::HashMap;

// 人称转换规则
#[derive(Debug, Clone)]
struct PronounRule {
    pattern: String,
    replacement: String,
}

pub struct ClauseGenerator {
    // 基础句型模板
    base_templates: HashMap<StructureType, Vec<String>>,
    // 从句模板
    subordinate_templates: HashMap<StructureType, Vec<String>>,
    // 连接词
    connectives: HashMap<StructureType, Vec<String>>,
    // 语言模式识别
    patterns: HashMap<StructureType, Vec<String>>,
    // 语义关系模式
    semantic_patterns: HashMap<String, Vec<String>>,
    // 情感词模式
    emotion_patterns: HashMap<String, Vec<String>>,
    // 添加人称转换规则
    pronoun_rules: Vec<PronounRule>,
}

impl ClauseGenerator {
    pub fn new() -> Self {
        let mut base_templates = HashMap::new();
        let mut subordinate_templates = HashMap::new();
        let mut connectives = HashMap::new();
        let mut patterns = HashMap::new();
        let mut semantic_patterns = HashMap::new();
        let mut emotion_patterns = HashMap::new();

        // 初始化人称转换规则
        let pronoun_rules = vec![
            // 第一人称 -> 第二人称
            PronounRule {
                pattern: "我是".to_string(),
                replacement: "你是".to_string(),
            },
            PronounRule {
                pattern: "我的".to_string(),
                replacement: "你的".to_string(),
            },
            PronounRule {
                pattern: "我们".to_string(),
                replacement: "你们".to_string(),
            },
            PronounRule {
                pattern: "我".to_string(),
                replacement: "你".to_string(),
            },
            // 第二人称 -> 第一人称
            PronounRule {
                pattern: "你是".to_string(),
                replacement: "我是".to_string(),
            },
            PronounRule {
                pattern: "你的".to_string(),
                replacement: "我的".to_string(),
            },
            PronounRule {
                pattern: "你们".to_string(),
                replacement: "我们".to_string(),
            },
            PronounRule {
                pattern: "你".to_string(),
                replacement: "我".to_string(),
            },
            // 亲属称谓转换
            PronounRule {
                pattern: "我爸".to_string(),
                replacement: "你父亲".to_string(),
            },
            PronounRule {
                pattern: "我妈".to_string(),
                replacement: "你母亲".to_string(),
            },
            PronounRule {
                pattern: "我父亲".to_string(),
                replacement: "你父亲".to_string(),
            },
            PronounRule {
                pattern: "我母亲".to_string(),
                replacement: "你母亲".to_string(),
            },
            PronounRule {
                pattern: "爸爸".to_string(),
                replacement: "父亲".to_string(),
            },
            PronounRule {
                pattern: "妈妈".to_string(),
                replacement: "母亲".to_string(),
            },
            // 指代词转换
            PronounRule {
                pattern: "这个".to_string(),
                replacement: "那个".to_string(),
            },
            PronounRule {
                pattern: "这些".to_string(),
                replacement: "那些".to_string(),
            },
            PronounRule {
                pattern: "这里".to_string(),
                replacement: "那里".to_string(),
            },
        ];

        // 初始化语义关系模式
        semantic_patterns.insert(
            "自我否定".to_string(),
            vec![
                "我是",
                "我真是",
                "我就是",
                "我这个人",
                "傻",
                "笨",
                "蠢",
                "无能",
                "废物",
                "没用",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        );

        semantic_patterns.insert(
            "假设关系".to_string(),
            vec![
                "如果我",
                "要是我",
                "假如我",
                "万一我",
                "会不会",
                "是不是",
                "可能会",
                "应该会",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        );

        semantic_patterns.insert(
            "时间关系".to_string(),
            vec![
                "以前", "现在", "将来", "未来", "过去", "一直", "总是", "从来", "永远", "曾经",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        );

        // 初始化情感词模式
        emotion_patterns.insert(
            "消极".to_string(),
            vec![
                "讨厌", "恨", "烦", "怕", "担心", "焦虑", "难过", "伤心", "痛苦", "绝望", "失望",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        );

        emotion_patterns.insert(
            "积极".to_string(),
            vec![
                "喜欢", "爱", "开心", "高兴", "快乐", "期待", "希望", "憧憬", "向往", "渴望",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        );

        // 初始化语言模式识别
        patterns.insert(
            StructureType::Statement,
            vec![
                "是", "有", "在", "会", "能", "要", "想", "觉得", "认为", "感觉", "希望", "打算",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        );

        patterns.insert(
            StructureType::Question,
            vec![
                "吗",
                "么",
                "什么",
                "为什么",
                "怎么",
                "如何",
                "谁",
                "哪里",
                "何时",
                "多久",
                "是不是",
                "能不能",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        );

        patterns.insert(
            StructureType::Condition,
            vec![
                "如果", "要是", "假如", "假设", "万一", "除非", "只要", "即使", "虽然",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        );

        patterns.insert(
            StructureType::Causation,
            vec![
                "因为",
                "所以",
                "由于",
                "导致",
                "使得",
                "致使",
                "以至于",
                "结果",
                "原因",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        );

        patterns.insert(
            StructureType::Sequence,
            vec![
                "首先", "然后", "接着", "最后", "终于", "先", "后", "才", "就", "再",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        );

        patterns.insert(
            StructureType::Comparison,
            vec![
                "比", "更", "最", "相比", "较", "不如", "胜过", "不及", "一样",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        );

        // 初始化基础句型模板
        base_templates.insert(
            StructureType::Statement,
            vec![
                // 自我否定回应模板
                "每个人都有自己的价值和优点",
                "我觉得你对自己要求太严格了",
                "也许我们可以换个角度看这个问题",
                "你的想法和感受都是有价值的",
                // 假设情况回应模板
                "让我们先关注当下的你",
                "与其担心假设的情况，不如关注现在的感受",
                "这个假设背后，是否有什么特别的想法",
                // 时间相关回应模板
                "现在的感受和以前相比有什么不同",
                "让我们一起探讨未来的可能性",
                "过去的经历确实会影响现在的想法",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        );

        base_templates.insert(
            StructureType::Question,
            vec![
                "你对{topic}有什么具体的想法吗",
                "这种{emotion}的感受持续多久了",
                "你平时是怎么面对{topic}的",
                "能详细说说{topic}的情况吗",
                "关于{topic}，你最关心的是什么",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        );

        base_templates.insert(
            StructureType::Condition,
            vec![
                "如果{topic}一直这样，你会怎么做",
                "假设{topic}有所改变，你期待什么结果",
                "要是能重新面对{topic}，你会选择什么方式",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        );

        // 初始化从句模板
        subordinate_templates.insert(
            StructureType::Causation,
            vec![
                // 自我否定回应从句
                "因为每个人都有不同的特点和长处",
                "这种想法可能会影响你的自我认知",
                "这样的评判往往不够客观",
                // 假设情况回应从句
                "因为未来有很多种可能性",
                "这种假设可能反映了你内心的期待",
                "这样的想象可能暗示了某些担忧",
                // 时间相关回应从句
                "因为时间会带来新的视角和理解",
                "这种变化是很自然的过程",
                "这表明你在思考人生的走向",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        );

        subordinate_templates.insert(
            StructureType::Condition,
            vec![
                "如果你愿意的话",
                "当你感到准备好的时候",
                "假如这个问题继续存在",
                "只要你觉得合适",
                "如果这对你有帮助的话",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        );

        subordinate_templates.insert(
            StructureType::Sequence,
            vec![
                "接下来我们可以继续探讨",
                "然后再一起寻找解决方案",
                "之后你可以尝试新的方法",
                "再慢慢调整心态",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        );

        // 初始化连接词
        connectives.insert(
            StructureType::Causation,
            vec!["因为", "由于", "所以", "因此", "以至于"]
                .into_iter()
                .map(String::from)
                .collect(),
        );

        connectives.insert(
            StructureType::Sequence,
            vec!["接着", "然后", "之后", "随后", "紧接着"]
                .into_iter()
                .map(String::from)
                .collect(),
        );

        connectives.insert(
            StructureType::Condition,
            vec!["如果", "假如", "只要", "除非", "即使"]
                .into_iter()
                .map(String::from)
                .collect(),
        );

        Self {
            base_templates,
            subordinate_templates,
            connectives,
            patterns,
            semantic_patterns,
            emotion_patterns,
            pronoun_rules,
        }
    }

    /// 转换人称
    fn transform_pronouns(&self, text: &str) -> String {
        let mut result = text.to_string();
        for rule in &self.pronoun_rules {
            result = result.replace(&rule.pattern, &rule.replacement);
        }
        result
    }

    /// 提取关键短语
    fn extract_key_phrase(&self, text: &str) -> String {
        let trimmed = text.trim();

        // 如果是单个词，直接返回
        if !trimmed.contains(' ') {
            return trimmed.to_string();
        }

        // 移除常见的语气词和助词
        let filters = vec!["啊", "呢", "吧", "了", "的", "地", "得"];
        let mut phrase = text.to_string();
        for filter in filters {
            phrase = phrase.replace(filter, "");
        }

        // 如果包含特定的关系词，提取相关部分
        if let Some(idx) = phrase.find("是") {
            if idx + 1 < phrase.len() {
                return phrase[idx + 1..].to_string();
            }
        }

        phrase
    }

    /// 识别句子结构类型
    fn identify_structure_type(&self, text: &str) -> StructureType {
        for (structure_type, patterns) in &self.patterns {
            for pattern in patterns {
                if text.contains(pattern) {
                    return structure_type.clone();
                }
            }
        }
        StructureType::Statement // 默认为陈述句
    }

    /// 识别语义关系
    fn identify_semantic_relation(&self, text: &str) -> Vec<String> {
        let mut relations = Vec::new();
        for (relation, patterns) in &self.semantic_patterns {
            for pattern in patterns {
                if text.contains(pattern) {
                    relations.push(relation.clone());
                    break;
                }
            }
        }
        relations
    }

    /// 识别情感倾向
    fn identify_emotion_tendency(&self, text: &str) -> Option<String> {
        for (tendency, patterns) in &self.emotion_patterns {
            for pattern in patterns {
                if text.contains(pattern) {
                    return Some(tendency.clone());
                }
            }
        }
        None
    }

    /// 生成语义相关的回应
    fn generate_semantic_response(
        &self,
        relations: &[String],
        emotion: Option<&String>,
    ) -> Option<String> {
        use rand::seq::SliceRandom;
        let mut rng = rand::thread_rng();

        // 根据语义关系和情感倾向选择合适的模板
        let mut suitable_templates = Vec::new();

        // 单词回应模板
        if relations.is_empty() {
            suitable_templates.extend(vec![
                "你提到了{key_phrase}，能具体说说这方面的想法吗",
                "关于{key_phrase}，你有什么特别的感受",
                "{key_phrase}对你来说意味着什么",
                "当你说到{key_phrase}时，想到了什么",
                "能详细说说{key_phrase}这个话题吗",
            ]);
        }

        for relation in relations {
            match relation.as_str() {
                "自我否定" => {
                    suitable_templates.extend(vec![
                        "每个人都是独特的，不需要过分否定自己",
                        "也许我们可以一起探讨这种想法的来源",
                        "你愿意和我分享为什么会这样想吗",
                    ]);
                }
                "假设关系" => {
                    suitable_templates.extend(vec![
                        "与其担心假设的情况，不如关注当下的感受",
                        "这个假设背后，是否有什么特别的期待",
                        "让我们先谈谈现在的你吧",
                    ]);
                }
                "时间关系" => {
                    suitable_templates.extend(vec![
                        "时间会带来很多改变和机会",
                        "过去的经历确实会影响现在的想法",
                        "让我们一起展望更好的可能性",
                    ]);
                }
                _ => {}
            }
        }

        // 如果有情感倾向，添加相应的模板
        if let Some(emotion) = emotion {
            match emotion.as_str() {
                "消极" => {
                    suitable_templates.extend(vec![
                        "这种感受确实让人不舒服，要不要说说具体的情况",
                        "面对这样的情绪很正常，我们可以一起探讨",
                    ]);
                }
                "积极" => {
                    suitable_templates.extend(vec![
                        "很高兴听到你有这样的想法",
                        "这种正向的态度很棒",
                        "能分享一下是什么让你有这样的感受吗",
                    ]);
                }
                _ => {}
            }
        }

        suitable_templates.choose(&mut rng).map(|s| s.to_string())
    }

    /// 生成基础句子节点（增强版）
    fn generate_base_clause(
        &self,
        structure_type: &StructureType,
        config: &TransformConfig,
        text: &str,
    ) -> LangNode {
        // 首先进行人称转换
        let transformed_text = self.transform_pronouns(text);

        // 提取关键短语
        let key_phrase = self.extract_key_phrase(&transformed_text);

        // 识别语义关系和情感倾向
        let semantic_relations = self.identify_semantic_relation(&transformed_text);
        let emotion_tendency = self.identify_emotion_tendency(&transformed_text);

        // 尝试生成语义相关的回应
        if let Some(mut response) =
            self.generate_semantic_response(&semantic_relations, emotion_tendency.as_ref())
        {
            // 替换回应中的关键短语
            response = response.replace("{key_phrase}", &key_phrase);
            return LangNode::new(NodeType::MainClause, response);
        }

        // 如果没有特定的语义回应，使用通用模板
        use rand::seq::SliceRandom;
        let mut rng = rand::thread_rng();

        let templates = self
            .base_templates
            .get(structure_type)
            .unwrap_or_else(|| self.base_templates.get(&StructureType::Statement).unwrap());

        let template = templates.choose(&mut rng).unwrap_or(&templates[0]).clone();

        // 替换模板中的占位符
        let mut response = template;
        if let Some(topic) = &config.topic {
            response = response.replace("{topic}", &format!("{:?}", topic));
        }
        if let Some(emotion) = &config.emotion {
            response = response.replace("{emotion}", &format!("{:?}", emotion));
        }
        response = response.replace("{key_phrase}", &key_phrase);

        LangNode::new(NodeType::MainClause, response)
    }

    /// 生成从句节点
    fn generate_subordinate_clause(
        &self,
        structure_type: &StructureType,
        config: &TransformConfig,
    ) -> Option<LangNode> {
        use rand::seq::SliceRandom;
        let mut rng = rand::thread_rng();

        // 根据主句类型选择合适的从句类型
        let sub_type = match structure_type {
            StructureType::Statement => StructureType::Causation,
            StructureType::Question => StructureType::Condition,
            _ => structure_type.clone(),
        };

        if let Some(templates) = self.subordinate_templates.get(&sub_type) {
            if let Some(template) = templates.choose(&mut rng) {
                let mut text = template.clone();
                if let Some(emotion) = &config.emotion {
                    text = text.replace("{emotion}", &format!("{:?}", emotion));
                }
                return Some(LangNode::new(NodeType::SubClause, text));
            }
        }
        None
    }

    /// 获取连接词
    fn get_connective(&self, structure_type: &StructureType) -> String {
        use rand::seq::SliceRandom;
        let mut rng = rand::thread_rng();

        let connective_type = match structure_type {
            StructureType::Statement => StructureType::Causation,
            StructureType::Question => StructureType::Condition,
            _ => structure_type.clone(),
        };

        if let Some(connectives) = self.connectives.get(&connective_type) {
            if let Some(connective) = connectives.choose(&mut rng) {
                return connective.clone();
            }
        }
        String::from("，")
    }

    /// 组合句子节点
    fn combine_clauses(
        &self,
        main_clause: LangNode,
        sub_clause: Option<LangNode>,
        structure_type: &StructureType,
    ) -> LangNode {
        let mut root = LangNode::new(NodeType::Root, String::new());

        // 添加主句
        root.add_child(main_clause);

        // 添加连接词和从句
        if let Some(sub) = sub_clause {
            let connective = self.get_connective(structure_type);
            let mut transition = LangNode::new(NodeType::Transition, connective);
            transition.add_child(sub);
            root.add_child(transition);
        }

        root
    }
}

impl Transform for ClauseGenerator {
    fn name(&self) -> &'static str {
        "ClauseGenerator"
    }

    fn transform(&self, node: &LangNode, config: &TransformConfig) -> LangNode {
        // 识别输入的句子结构类型
        let structure_type = self.identify_structure_type(&node.text);

        // 生成主句（使用增强版的生成方法）
        let main_clause = self.generate_base_clause(&structure_type, config, &node.text);

        // 生成从句
        let sub_clause = self.generate_subordinate_clause(&structure_type, config);

        // 组合句子
        self.combine_clauses(main_clause, sub_clause, &structure_type)
    }
}
