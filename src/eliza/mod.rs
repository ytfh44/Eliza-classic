pub mod passes;
pub mod types;
pub mod core;
pub mod context;
pub mod compiler;

// Re-export core functionality
pub use core::Eliza;
pub use context::DialogueContext;

// Re-export commonly used types
pub use types::{
    Emotion,
    Topic,
    ResponseType,
    StructureType,
    TimeFrame,
    EmotionIntensity,
};

// Re-export compiler components
pub use compiler::{
    // Types for lexical analysis
    TokenInfo,
    WordType,
    RelationType,
    
    // Types for syntax analysis
    LangNode,
    NodeType,
    LangNodeBuilder,
}; 