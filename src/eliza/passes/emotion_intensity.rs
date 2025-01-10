use super::DialoguePass;
use crate::eliza::context::DialogueContext;
use crate::eliza::types::EmotionIntensity;
use regex::Regex;

pub struct EmotionIntensityPass {
    intensity_patterns: Vec<(EmotionIntensity, Vec<Regex>)>,
}

impl EmotionIntensityPass {
    pub fn new() -> Self {
        let intensity_patterns = vec![
            // 轻微程度
            (
                EmotionIntensity::Mild,
                vec![
                    r"(?i).*(?:有点|稍微|略微|一点|些许).*",
                    r"(?i).*(?:不太|不怎么|不大|不是很).*",
                    r"(?i).*(?:轻微|轻度|轻轻|微微).*",
                ]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
            ),
            // 中等程度
            (
                EmotionIntensity::Moderate,
                vec![
                    r"(?i).*(?:比较|相当|还算|还是|挺).*",
                    r"(?i).*(?:一般|普通|正常|中等).*",
                    r"(?i).*(?:基本|基本上|大致|大概).*",
                ]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
            ),
            // 强烈程度
            (
                EmotionIntensity::Strong,
                vec![
                    r"(?i).*(?:很|非常|特别|十分|相当).*",
                    r"(?i).*(?:真的|确实|实在|真是).*",
                    r"(?i).*(?:太|好|特|超|真).*",
                    r"(?i).*(?:严重|强烈|深深|深刻).*",
                ]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
            ),
            // 极端程度
            (
                EmotionIntensity::Extreme,
                vec![
                    r"(?i).*(?:极其|极度|极为|无比|至极).*",
                    r"(?i).*(?:完全|彻底|绝对|死|透).*",
                    r"(?i).*(?:最|顶|绝|超级|究极).*",
                    r"(?i).*(?:要命|要死|不行|受不了).*",
                    r"(?i).*(?:恨不得|巴不得|恨死|爱死).*",
                ]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
            ),
        ];

        Self { intensity_patterns }
    }

    fn identify_intensity(&self, input: &str) -> Option<EmotionIntensity> {
        // 从强到弱检查，因为强烈的表达可能包含较弱的词
        let ordered_intensities = [
            EmotionIntensity::Extreme,
            EmotionIntensity::Strong,
            EmotionIntensity::Moderate,
            EmotionIntensity::Mild,
        ];

        for intensity in ordered_intensities.iter() {
            if let Some(patterns) = self
                .intensity_patterns
                .iter()
                .find(|(i, _)| i == intensity)
                .map(|(_, patterns)| patterns)
            {
                for pattern in patterns {
                    if pattern.is_match(input) {
                        return Some(intensity.clone());
                    }
                }
            }
        }

        None
    }
}

impl DialoguePass for EmotionIntensityPass {
    fn process(&self, mut context: DialogueContext) -> DialogueContext {
        // 如果已经有情感强度，直接返回
        if context.emotion_intensity.is_some() {
            return context;
        }

        // 识别情感强度
        context.emotion_intensity = self.identify_intensity(&context.input);

        context
    }
}
