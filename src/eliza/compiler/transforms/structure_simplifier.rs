use std::collections::HashMap;
use super::{Transform, TransformConfig};
use crate::eliza::compiler::{LangNode, NodeType};

/// 结构简化器 - 简化和优化语言结构
pub struct StructureSimplifier {
    // 最大子句深度
    max_clause_depth: usize,
    // 最大子节点数量
    max_children: usize,
    // 简化规则
    simplification_rules: HashMap<NodeType, Vec<SimplificationRule>>,
}

/// 简化规则
struct SimplificationRule {
    // 条件检查
    condition: Box<dyn Fn(&LangNode) -> bool>,
    // 简化处理
    handler: Box<dyn Fn(&LangNode) -> LangNode>,
}

impl StructureSimplifier {
    pub fn new() -> Self {
        let mut simplification_rules = HashMap::new();
        
        // 初始化主句简化规则
        let main_clause_rules = vec![
            SimplificationRule {
                condition: Box::new(|node| node.text.len() > 20),
                handler: Box::new(|node| {
                    // 将过长的主句拆分为多个子句
                    let mut simplified = LangNode::new(NodeType::MainClause, String::new());
                    let parts: Vec<&str> = node.text.split("，").collect();
                    
                    for part in parts {
                        let sub_clause = LangNode::new(NodeType::SubClause, part.to_string());
                        simplified.children.push(sub_clause);
                    }
                    
                    simplified
                }),
            },
        ];
        
        simplification_rules.insert(NodeType::MainClause, main_clause_rules);
        
        // 初始化从句简化规则
        let sub_clause_rules = vec![
            SimplificationRule {
                condition: Box::new(|node| node.children.len() > 3),
                handler: Box::new(|node| {
                    // 合并过多的子节点
                    let mut simplified = LangNode::new(NodeType::SubClause, String::new());
                    let combined_text: String = node.children.iter()
                        .map(|child| child.text.clone())
                        .collect::<Vec<_>>()
                        .join("，");
                    simplified.text = combined_text;
                    simplified
                }),
            },
        ];
        
        simplification_rules.insert(NodeType::SubClause, sub_clause_rules);
        
        Self {
            max_clause_depth: 3,
            max_children: 5,
            simplification_rules,
        }
    }
    
    /// 检查节点深度
    fn check_depth(&self, node: &LangNode) -> usize {
        let mut max_depth = 0;
        for child in &node.children {
            max_depth = max_depth.max(1 + self.check_depth(child));
        }
        max_depth
    }
    
    /// 简化节点结构
    fn simplify_structure(&self, node: &LangNode) -> LangNode {
        let mut simplified = node.clone();
        
        // 应用简化规则
        if let Some(rules) = self.simplification_rules.get(&node.node_type) {
            for rule in rules {
                if (rule.condition)(node) {
                    simplified = (rule.handler)(node);
                    break;
                }
            }
        }
        
        // 限制子节点数量
        if simplified.children.len() > self.max_children {
            simplified.children.truncate(self.max_children);
        }
        
        simplified
    }
    
    /// 合并相邻的相似节点
    fn merge_similar_nodes(&self, nodes: Vec<LangNode>) -> Vec<LangNode> {
        let mut merged = Vec::new();
        let mut current_text = String::new();
        let mut current_type = None;
        
        for node in nodes {
            if let Some(ref node_type) = current_type {
                if node.node_type == *node_type {
                    // 合并相同类型的节点
                    current_text.push_str("，");
                    current_text.push_str(&node.text);
                } else {
                    // 保存当前合并的节点
                    if !current_text.is_empty() {
                        merged.push(LangNode::new(node_type.clone(), current_text));
                    }
                    current_text = node.text;
                    current_type = Some(node.node_type);
                }
            } else {
                current_text = node.text;
                current_type = Some(node.node_type);
            }
        }
        
        // 添加最后一个合并的节点
        if let Some(ref node_type) = current_type {
            if !current_text.is_empty() {
                merged.push(LangNode::new(node_type.clone(), current_text));
            }
        }
        
        merged
    }
}

impl Transform for StructureSimplifier {
    fn name(&self) -> &'static str {
        "StructureSimplifier"
    }
    
    fn transform(&self, node: &LangNode, config: &TransformConfig) -> LangNode {
        // 检查深度
        let depth = self.check_depth(node);
        
        if depth > self.max_clause_depth {
            // 如果深度过大，进行简化
            return self.simplify_structure(node);
        }
        
        let mut transformed = node.clone();
        
        // 递归处理子节点
        transformed.children = transformed.children.iter()
            .map(|child| self.transform(child, config))
            .collect();
        
        // 合并相似的子节点
        transformed.children = self.merge_similar_nodes(transformed.children);
        
        transformed
    }
} 