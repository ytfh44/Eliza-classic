use crate::eliza::context::DialogueContext;

pub trait DialoguePass {
    fn process(&self, context: DialogueContext) -> DialogueContext;
}

mod emotion;
mod emotion_intensity;
mod reference;
mod relation;
mod response_generation;
mod response_type;
mod structure;
mod time_frame;
mod tokenization;
mod topic;

pub use emotion::EmotionPass;
pub use emotion_intensity::EmotionIntensityPass;
pub use reference::ReferencePass;
pub use relation::RelationPass;
pub use response_generation::ResponseGenerationPass;
pub use response_type::ResponseTypePass;
pub use structure::StructurePass;
pub use time_frame::TimeFramePass;
pub use tokenization::TokenizationPass;
pub use topic::TopicPass;
