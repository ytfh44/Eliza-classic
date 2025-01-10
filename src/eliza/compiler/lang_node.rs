use std::collections::HashMap;
use super::word_patterns::{self, TokenInfo, WordType, RelationType};

/// 语法节点类型
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum NodeType {
    // 句子级别
    Root,           // 根节点
    MainClause,     // 主句
    SubClause,      // 从句
    Response,       // 响应节点
    Transition,     // 转换节点
    
    // 语法成分
    Subject,        // 主语
    Predicate,      // 谓语
    Object,         // 宾语
    Attribute,      // 定语
    Adverbial,      // 状语
    Complement,     // 补语
    
    // 词性节点
    Word(WordType), // 词性节点
}

/// 语法节点
#[derive(Debug, Clone)]
pub struct LangNode {
    pub node_type: NodeType,
    pub text: String,
    pub tokens: Vec<TokenInfo>,
    pub children: Vec<LangNode>,
    pub relation: Option<RelationType>,
}

impl LangNode {
    /// 创建新节点
    pub fn new(node_type: NodeType, text: String) -> Self {
        Self {
            node_type,
            text,
            tokens: Vec::new(),
            children: Vec::new(),
            relation: None,
        }
    }

    /// 添加子节点
    pub fn add_child(&mut self, child: LangNode) {
        self.children.push(child);
    }

    /// 设置关系类型
    pub fn set_relation(&mut self, relation: RelationType) {
        self.relation = Some(relation);
    }
}

/// 从句分割点
#[derive(Debug, Clone)]
struct ClauseSplit {
    start: usize,
    end: usize,
    relation: RelationType,
}

/// 语法树构建器
pub struct LangNodeBuilder {
    text: String,
    tokens: Vec<TokenInfo>,
}

impl LangNodeBuilder {
    /// 创建新的构建器
    pub fn new(text: String) -> Self {
        let tokens = word_patterns::tokenize(&text);
        Self { text, tokens }
    }

    /// 构建语法树
    pub fn build(self) -> LangNode {
        let mut root = LangNode::new(NodeType::Root, self.text.clone());
        
        // 分析从句
        let clauses = self.split_clauses();
        if clauses.is_empty() {
            // 如果没有从句，整个句子作为主句
            let main = self.build_clause(0, self.tokens.len(), None);
            root.add_child(main);
        } else {
            // 处理所有从句
            let mut last_end = 0;
            for split in clauses {
                // 主句部分
                if last_end < split.start {
                    let main = self.build_clause(last_end, split.start, None);
                    root.add_child(main);
                }
                
                // 从句部分
                let sub = self.build_clause(split.start, split.end, Some(split.relation));
                root.add_child(sub);
                
                last_end = split.end;
            }
            
            // 处理最后一个主句部分
            if last_end < self.tokens.len() {
                let main = self.build_clause(last_end, self.tokens.len(), None);
                root.add_child(main);
            }
        }
        
        root
    }

    /// 分割从句
    fn split_clauses(&self) -> Vec<ClauseSplit> {
        let mut splits = Vec::new();
        let mut current_split: Option<ClauseSplit> = None;
        
        // 遍历所有token，寻找从句标记
        for (i, token) in self.tokens.iter().enumerate() {
            if let Some(relation) = &token.relation_type {
                match relation {
                    // 从句开始标记
                    RelationType::Condition |
                    RelationType::Causation |
                    RelationType::Purpose |
                    RelationType::Concession |
                    RelationType::Hypothesis => {
                        current_split = Some(ClauseSplit {
                            start: i,
                            end: i + 1,  // 临时设置，会在找到对应词时更新
                            relation: relation.clone(),
                        });
                    },
                    
                    // 从句结束标记
                    _ => {
                        if let Some(split) = &mut current_split {
                            // 检查是否是对应的结束词
                            if self.is_matching_end(relation, &split.relation) {
                                split.end = i + 1;
                                splits.push(split.clone());
                                current_split = None;
                            }
                        }
                    }
                }
            }
        }
        
        splits
    }

    /// 检查是否是匹配的结束词
    fn is_matching_end(&self, end: &RelationType, start: &RelationType) -> bool {
        match (start, end) {
            (RelationType::Condition, RelationType::Predicate) => true,  // 如果...就...
            (RelationType::Causation, RelationType::Causation) => true,  // 因为...所以...
            (RelationType::Purpose, RelationType::Predicate) => true,    // 为了...而...
            (RelationType::Concession, RelationType::Contrast) => true,  // 虽然...但是...
            (RelationType::Hypothesis, RelationType::Predicate) => true, // 假如...就...
            _ => false,
        }
    }

    /// 构建单个从句节点
    fn build_clause(&self, start: usize, end: usize, relation: Option<RelationType>) -> LangNode {
        let text = self.tokens[start..end]
            .iter()
            .map(|t| t.text.clone())
            .collect::<Vec<_>>()
            .join("");
            
        let node_type = match relation {
            Some(_) => NodeType::SubClause,
            None => NodeType::MainClause,
        };
        
        let mut node = LangNode::new(node_type, text);
        node.tokens = self.tokens[start..end].to_vec();
        if let Some(rel) = relation {
            node.set_relation(rel);
        }
        
        // 分析句子成分
        self.analyze_components(&mut node);
        
        node
    }

    /// 分析句子成分
    fn analyze_components(&self, node: &mut LangNode) {
        let mut current_component: Option<LangNode> = None;
        let tokens = node.tokens.clone();  // 克隆tokens避免借用冲突
        
        for token in &tokens {
            match token.word_type {
                WordType::Pronoun | WordType::Noun => {
                    // 可能是主语或宾语
                    if current_component.is_none() {
                        // 句首的名词性成分作为主语
                        let mut subject = LangNode::new(NodeType::Subject, token.text.clone());
                        subject.tokens.push(token.clone());
                        current_component = Some(subject);
                    }
                },
                WordType::Verb => {
                    // 谓语部分
                    if let Some(comp) = current_component.take() {
                        node.add_child(comp);
                    }
                    let mut predicate = LangNode::new(NodeType::Predicate, token.text.clone());
                    predicate.tokens.push(token.clone());
                    node.add_child(predicate);
                },
                _ => {
                    // 其他成分暂时简单处理
                    if let Some(comp) = &mut current_component {
                        comp.text.push_str(&token.text);
                        comp.tokens.push(token.clone());
                    }
                }
            }
        }
        
        // 添加最后一个未处理的成分
        if let Some(comp) = current_component {
            node.add_child(comp);
        }
    }
} 