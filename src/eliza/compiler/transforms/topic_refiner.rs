use std::collections::HashMap;
use super::{Transform, TransformConfig};
use crate::eliza::compiler::{LangNode, NodeType};
use crate::eliza::types::Topic;

/// 话题细化器 - 增强话题相关的表达
pub struct TopicRefiner {
    // 话题关键词
    topic_keywords: HashMap<Topic, Vec<String>>,
    // 话题转换词组
    topic_transitions: HashMap<(Topic, Topic), Vec<String>>,
    // 话题深化模板
    topic_deepening: HashMap<Topic, Vec<String>>,
}

impl TopicRefiner {
    pub fn new() -> Self {
        let mut topic_keywords = HashMap::new();
        let mut topic_transitions = HashMap::new();
        let mut topic_deepening = HashMap::new();
        
        // 初始化话题关键词
        topic_keywords.insert(Topic::SuicidalThought, vec![
            "自杀".to_string(),
            "轻生".to_string(),
            "想死".to_string(),
            "活不下去".to_string(),
            "结束生命".to_string(),
            "没有活着的意义".to_string(),
        ]);
        
        topic_keywords.insert(Topic::EmotionalCrisis, vec![
            "绝望".to_string(),
            "痛苦".to_string(),
            "活不下去".to_string(),
            "受不了".to_string(),
            "崩溃".to_string(),
        ]);
        
        topic_keywords.insert(Topic::MentalHealth, vec![
            "抑郁".to_string(),
            "焦虑".to_string(),
            "压力".to_string(),
            "失眠".to_string(),
            "心理".to_string(),
        ]);
        
        // 初始化话题转换
        topic_transitions.insert(
            (Topic::SuicidalThought, Topic::EmotionalCrisis),
            vec![
                "我理解你现在很痛苦，让我们先聊聊你的感受".to_string(),
                "生命是宝贵的，让我们一起面对这些困扰".to_string(),
            ],
        );
        
        // 初始化话题深化
        topic_deepening.insert(Topic::SuicidalThought, vec![
            "你现在是否有具体的自杀计划？".to_string(),
            "你身边有可以倾诉和帮助你的人吗？".to_string(),
            "你是从什么时候开始有这种想法的？".to_string(),
        ]);
        
        topic_deepening.insert(Topic::EmotionalCrisis, vec![
            "能详细说说是什么让你感到如此痛苦吗？".to_string(),
            "这种感觉持续多久了？".to_string(),
            "有没有尝试过寻求帮助？".to_string(),
        ]);
        
        Self {
            topic_keywords,
            topic_transitions,
            topic_deepening,
        }
    }
    
    /// 获取话题关键词
    fn get_topic_keyword(&self, topic: &Topic) -> Option<&String> {
        self.topic_keywords.get(topic).and_then(|words| words.first())
    }
    
    /// 获取话题转换词组
    fn get_topic_transition(&self, from: &Topic, to: &Topic) -> Option<&String> {
        self.topic_transitions.get(&(from.clone(), to.clone()))
            .and_then(|phrases| phrases.first())
    }
    
    /// 获取话题深化模板
    fn get_topic_deepening(&self, topic: &Topic) -> Option<&String> {
        self.topic_deepening.get(topic).and_then(|templates| templates.first())
    }
    
    /// 提取关键短语
    fn extract_key_phrase(&self, node: &LangNode) -> String {
        match node.node_type {
            NodeType::MainClause => node.text.clone(),
            NodeType::Subject | NodeType::Object => {
                if !node.text.is_empty() {
                    node.text.clone()
                } else {
                    // 如果当前节点为空，尝试从子节点获取
                    node.children.first()
                        .map(|child| child.text.clone())
                        .unwrap_or_else(|| "这个问题".to_string())
                }
            },
            _ => "这个问题".to_string(),
        }
    }
    
    /// 深化话题
    fn deepen_topic(&self, node: &mut LangNode, topic: &Topic) {
        if let Some(template) = self.get_topic_deepening(topic) {
            let key_phrase = self.extract_key_phrase(node);
            let text = template.replace("{key_phrase}", &key_phrase);
            node.text = text;
        }
    }
    
    /// 转换话题
    fn transition_topic(&self, node: &mut LangNode, from: &Topic, to: &Topic) {
        if let Some(transition) = self.get_topic_transition(from, to) {
            // 创建新的转换节点
            let mut transition_node = LangNode::new(NodeType::Transition, transition.clone());
            // 将原节点作为子节点
            transition_node.children.push(node.clone());
            // 更新当前节点
            *node = transition_node;
        }
    }
}

impl Transform for TopicRefiner {
    fn name(&self) -> &'static str {
        "TopicRefiner"
    }
    
    fn transform(&self, node: &LangNode, config: &TransformConfig) -> LangNode {
        let mut transformed = node.clone();
        
        if let Some(current_topic) = &config.topic {
            match transformed.node_type {
                NodeType::MainClause => {
                    // 深化当前话题
                    self.deepen_topic(&mut transformed, current_topic);
                },
                NodeType::Transition => {
                    // 如果是转换节点，尝试添加话题转换
                    // 这里简单演示从当前话题转向家庭话题
                    self.transition_topic(&mut transformed, current_topic, &Topic::Family);
                },
                _ => {}
            }
        }
        
        // 递归处理子节点
        transformed.children = transformed.children.iter()
            .map(|child| self.transform(child, config))
            .collect();
        
        transformed
    }
} 