use std::collections::{HashMap, HashSet};
use crate::eliza::types::{
    Emotion, Topic, ResponseType, StructureType,
    TimeFrame, EmotionIntensity, RelationType,
};

pub struct DialogueContext {
    pub input: String,
    pub tokens: Vec<String>,
    pub emotion: Option<Emotion>,
    pub topics: HashSet<Topic>,
    pub response_type: Option<ResponseType>,
    pub structure_type: Option<StructureType>,
    pub time_frame: Option<TimeFrame>,
    pub emotion_intensity: Option<EmotionIntensity>,
    pub relation_type: Option<RelationType>,
    pub key_phrases: Vec<String>,
    pub selected_response: Option<String>,
}

impl DialogueContext {
    pub fn new(input: String) -> Self {
        Self {
            input,
            tokens: Vec::new(),
            emotion: None,
            topics: HashSet::new(),
            response_type: None,
            structure_type: None,
            time_frame: None,
            emotion_intensity: None,
            relation_type: None,
            key_phrases: Vec::new(),
            selected_response: None,
        }
    }
} 