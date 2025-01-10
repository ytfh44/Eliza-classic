pub mod word_patterns;
pub mod lang_node;
pub mod transforms;
pub mod renderer;

pub use word_patterns::{TokenInfo, WordType, RelationType};
pub use lang_node::{LangNode, NodeType, LangNodeBuilder};
pub use transforms::{Transform, TransformConfig, TransformPipeline, EmotionAdjuster, ResponseGenerator};
pub use renderer::Renderer;

pub struct Compiler {
    pipeline: TransformPipeline,
    renderer: Renderer,
}

impl Compiler {
    pub fn new() -> Self {
        let mut pipeline = TransformPipeline::new();
        
        // 添加转换器
        pipeline.add_transform(EmotionAdjuster::new());
        pipeline.add_transform(ResponseGenerator::new());
        
        Self {
            pipeline,
            renderer: Renderer::new(),
        }
    }
    
    pub fn compile(&self, input: &str) -> String {
        // 创建初始节点
        let node = LangNode::new(NodeType::Root, input.to_string());
        
        // 创建配置
        let config = TransformConfig {
            emotion: None,
            emotion_intensity: None,
            topic: None,
            response_type: None,
        };
        
        // 应用转换管线
        let transformed = self.pipeline.transform(&node, &config);
        
        // 渲染结果
        self.renderer.render(&transformed)
    }
} 