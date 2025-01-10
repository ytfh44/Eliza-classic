pub mod compiler;
pub mod context;
pub mod core;
pub mod passes;
pub mod types;

// Re-export core functionality
pub use context::DialogueContext;
pub use core::Eliza;

// Re-export commonly used types
pub use types::{Emotion, EmotionIntensity, ResponseType, StructureType, TimeFrame, Topic};

// Re-export compiler components
pub use compiler::{
    // Types for syntax analysis
    LangNode,
    LangNodeBuilder,
    NodeType,
    RelationType,

    // Types for lexical analysis
    TokenInfo,
    WordType,
};
