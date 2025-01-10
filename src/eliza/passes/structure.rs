use regex::Regex;
use super::DialoguePass;
use crate::eliza::context::DialogueContext;
use crate::eliza::types::StructureType;

pub struct StructurePass {
    structure_patterns: Vec<(StructureType, Vec<Regex>)>,
}

impl StructurePass {
    pub fn new() -> Self {
        let structure_patterns = vec![
            // 陈述句模式
            (StructureType::Statement, vec![
                r"(?i).*(?:是|有|在|我|他|她|它|这|那|这个|那个).*",
            ].into_iter().map(|p| Regex::new(p).unwrap()).collect()),

            // 疑问句模式
            (StructureType::Question, vec![
                r"(?i).*(?:吗|呢|吧|啊|么|什么|谁|哪|怎么|为什么|如何|是不是|能不能|可不可以|会不会).*[?？]?",
            ].into_iter().map(|p| Regex::new(p).unwrap()).collect()),

            // 条件句模式
            (StructureType::Condition, vec![
                r"(?i).*如果.*(?:就|那么|便|则).*",
                r"(?i).*要是.*(?:就|那么|便|则).*",
                r"(?i).*假如.*(?:就|那么|便|则).*",
                r"(?i).*只要.*(?:就|那么|便|则).*",
                r"(?i).*除非.*(?:才|不然|否则).*",
            ].into_iter().map(|p| Regex::new(p).unwrap()).collect()),

            // 比较句模式
            (StructureType::Comparison, vec![
                r"(?i).*比.*",
                r"(?i).*(?:更|较|最).*",
                r"(?i).*(?:不如|胜过|优于|差于).*",
                r"(?i).*跟.*(?:一样|不一样|相似|不同).*",
                r"(?i).*与.*(?:相比|对比|比较).*",
            ].into_iter().map(|p| Regex::new(p).unwrap()).collect()),

            // 因果句模式
            (StructureType::Causation, vec![
                r"(?i).*因为.*所以.*",
                r"(?i).*由于.*(?:所以|因此|故|以致).*",
                r"(?i).*既然.*(?:就|那么|便|则).*",
                r"(?i).*为了.*(?:才|而|所以).*",
                r"(?i).*导致.*",
                r"(?i).*造成.*",
            ].into_iter().map(|p| Regex::new(p).unwrap()).collect()),

            // 时序句模式
            (StructureType::Sequence, vec![
                r"(?i).*(?:首先|然后|接着|最后).*",
                r"(?i).*(?:先|后|再|又).*",
                r"(?i).*(?:开始|继续|结束).*",
                r"(?i).*(?:以前|现在|将来).*",
                r"(?i).*(?:曾经|正在|即将).*",
            ].into_iter().map(|p| Regex::new(p).unwrap()).collect()),

            // 对比句模式
            (StructureType::Contrast, vec![
                r"(?i).*(?:虽然|尽管|即使).*(?:但是|可是|然而|不过).*",
                r"(?i).*(?:一方面|另一方面).*",
                r"(?i).*(?:不但|不仅).*(?:而且|还|也).*",
                r"(?i).*(?:与其|不如).*",
                r"(?i).*(?:相反|反而|却).*",
            ].into_iter().map(|p| Regex::new(p).unwrap()).collect()),

            // 假设句模式
            (StructureType::Hypothesis, vec![
                r"(?i).*(?:假如|假设|设想|要是).*",
                r"(?i).*(?:万一|倘若|如果).*",
                r"(?i).*(?:或许|可能|也许).*",
                r"(?i).*(?:恐怕|大概|估计).*",
                r"(?i).*(?:似乎|好像|仿佛).*",
            ].into_iter().map(|p| Regex::new(p).unwrap()).collect()),
        ];

        Self { structure_patterns }
    }

    fn identify_structure(&self, input: &str) -> Option<StructureType> {
        for (structure_type, patterns) in &self.structure_patterns {
            for pattern in patterns {
                if pattern.is_match(input) {
                    return Some(structure_type.clone());
                }
            }
        }
        None
    }
}

impl DialoguePass for StructurePass {
    fn process(&self, mut context: DialogueContext) -> DialogueContext {
        // 如果已经有结构类型，直接返回
        if context.structure_type.is_some() {
            return context;
        }

        // 识别结构类型
        context.structure_type = self.identify_structure(&context.input);

        context
    }
} 