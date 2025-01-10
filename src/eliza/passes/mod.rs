use crate::eliza::context::DialogueContext;

pub trait DialoguePass {
    fn process(&self, context: DialogueContext) -> DialogueContext;
}

mod tokenization;
mod emotion;
mod topic;
mod response_type;
mod reference;
mod response_generation;
mod structure;
mod time_frame;
mod emotion_intensity;
mod relation;

pub use tokenization::TokenizationPass;
pub use emotion::EmotionPass;
pub use topic::TopicPass;
pub use response_type::ResponseTypePass;
pub use reference::ReferencePass;
pub use response_generation::ResponseGenerationPass;
pub use structure::StructurePass;
pub use time_frame::TimeFramePass;
pub use emotion_intensity::EmotionIntensityPass;
pub use relation::RelationPass; 