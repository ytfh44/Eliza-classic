use super::{LangNode, NodeType, WordType, RelationType};
use crate::eliza::types::{Emotion, Topic, ResponseType};

/// 转换器配置
#[derive(Debug, Clone)]
pub struct TransformConfig {
    pub emotion: Option<Emotion>,
    pub topic: Option<Topic>,
    pub response_type: Option<ResponseType>,
}

/// 转换器 - 负责将输入语法树转换为输出语法树
pub struct Transformer {
    config: TransformConfig,
}

impl Transformer {
    /// 创建新的转换器
    pub fn new(config: TransformConfig) -> Self {
        Self { config }
    }

    /// 转换语法树
    pub fn transform(&self, node: &LangNode) -> LangNode {
        match node.node_type {
            NodeType::Root => self.transform_root(node),
            NodeType::MainClause => self.transform_main_clause(node),
            NodeType::SubClause => self.transform_sub_clause(node),
            _ => self.transform_component(node),
        }
    }

    /// 转换根节点
    fn transform_root(&self, node: &LangNode) -> LangNode {
        let mut transformed = LangNode::new(NodeType::Root, String::new());
        
        // 根据配置生成回应的主句
        let main = self.generate_response_clause();
        transformed.add_child(main);
        
        // 转换并添加原始语法树的内容
        for child in &node.children {
            let transformed_child = self.transform(child);
            transformed.add_child(transformed_child);
        }
        
        transformed
    }

    /// 转换主句
    fn transform_main_clause(&self, node: &LangNode) -> LangNode {
        let mut transformed = LangNode::new(NodeType::MainClause, node.text.clone());
        
        // 根据情感和主题调整主句内容
        if let Some(emotion) = &self.config.emotion {
            // TODO: 根据情感调整语气和用词
        }
        
        // 转换子节点
        for child in &node.children {
            let transformed_child = self.transform(child);
            transformed.add_child(transformed_child);
        }
        
        transformed
    }

    /// 转换从句
    fn transform_sub_clause(&self, node: &LangNode) -> LangNode {
        let mut transformed = LangNode::new(NodeType::SubClause, node.text.clone());
        
        // 保持原有的关系类型
        if let Some(relation) = &node.relation {
            transformed.set_relation(relation.clone());
        }
        
        // 转换子节点
        for child in &node.children {
            let transformed_child = self.transform(child);
            transformed.add_child(transformed_child);
        }
        
        transformed
    }

    /// 转换语法成分
    fn transform_component(&self, node: &LangNode) -> LangNode {
        // 暂时保持语法成分不变
        let mut transformed = LangNode::new(node.node_type.clone(), node.text.clone());
        transformed.tokens = node.tokens.clone();
        
        for child in &node.children {
            let transformed_child = self.transform(child);
            transformed.add_child(transformed_child);
        }
        
        transformed
    }

    /// 生成回应主句
    fn generate_response_clause(&self) -> LangNode {
        let mut clause = LangNode::new(NodeType::MainClause, String::new());
        
        // 根据回应类型生成不同的句式
        match &self.config.response_type {
            Some(ResponseType::Empathize) => {
                // 生成共情句式
                let subject = LangNode::new(NodeType::Subject, "我".to_string());
                let predicate = LangNode::new(NodeType::Predicate, "理解".to_string());
                
                clause.add_child(subject);
                clause.add_child(predicate);
            },
            Some(ResponseType::Explore) => {
                // 生成探索句式
                let subject = LangNode::new(NodeType::Subject, "你".to_string());
                let predicate = LangNode::new(NodeType::Predicate, "能详细说说".to_string());
                
                clause.add_child(subject);
                clause.add_child(predicate);
            },
            // 其他回应类型...
            _ => {
                // 默认句式
                let subject = LangNode::new(NodeType::Subject, "我".to_string());
                let predicate = LangNode::new(NodeType::Predicate, "明白了".to_string());
                
                clause.add_child(subject);
                clause.add_child(predicate);
            }
        }
        
        clause
    }
} 