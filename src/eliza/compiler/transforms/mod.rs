use crate::eliza::types::{Emotion, EmotionIntensity, Topic, ResponseType};
use crate::eliza::compiler::lang_node::LangNode;

#[derive(Clone)]
pub struct TransformConfig {
    pub emotion: Option<Emotion>,
    pub emotion_intensity: Option<EmotionIntensity>,
    pub topic: Option<Topic>,
    pub response_type: Option<ResponseType>,
}

impl TransformConfig {
    pub fn from_input(_input: &str) -> Self {
        Self {
            emotion: None,
            emotion_intensity: None,
            topic: None,
            response_type: None,
        }
    }
}

pub trait Transform {
    fn name(&self) -> &'static str;
    fn transform(&self, node: &LangNode, config: &TransformConfig) -> LangNode;
}

pub mod emotion_adjuster;
pub mod response_generator;
pub mod clause_generator;

pub use emotion_adjuster::EmotionAdjuster;
pub use response_generator::ResponseGenerator;
pub use clause_generator::ClauseGenerator;

pub struct TransformPipeline {
    transforms: Vec<Box<dyn Transform>>,
}

impl TransformPipeline {
    pub fn new() -> Self {
        Self {
            transforms: Vec::new(),
        }
    }

    pub fn add_transform<T: Transform + 'static>(&mut self, transform: T) {
        self.transforms.push(Box::new(transform));
    }

    pub fn transform(&self, node: &LangNode, config: &TransformConfig) -> LangNode {
        let mut result = node.clone();
        
        for transform in &self.transforms {
            println!("Applying transform: {}", transform.name());
            result = transform.transform(&result, config);
        }
        
        result
    }
} 