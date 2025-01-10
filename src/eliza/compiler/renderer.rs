use crate::eliza::compiler::lang_node::{LangNode, NodeType};

pub struct Renderer;

impl Renderer {
    pub fn new() -> Self {
        Self
    }

    pub fn render(&self, node: &LangNode) -> String {
        match node.node_type {
            NodeType::Root => {
                // 如果根节点有子节点，渲染第一个子节点
                if !node.children.is_empty() {
                    self.render(&node.children[0])
                } else {
                    // 否则直接返回根节点的文本
                    node.text.clone()
                }
            }
            NodeType::Response => {
                // 直接返回响应节点的文本
                node.text.clone()
            }
            NodeType::MainClause | NodeType::SubClause => {
                // 渲染子节点并用逗号连接
                let mut result = node.text.clone();
                if !node.children.is_empty() {
                    let children_text: Vec<String> = node
                        .children
                        .iter()
                        .map(|child| self.render(child))
                        .collect();
                    result.push_str(&children_text.join("，"));
                }
                result
            }
            NodeType::Transition => {
                // 添加过渡词
                format!("{}，", node.text)
            }
            NodeType::Word(_) => {
                // 直接返回词节点的文本
                node.text.clone()
            }
            _ => {
                // 对于其他类型的节点，直接返回其文本
                node.text.clone()
            }
        }
    }
}
