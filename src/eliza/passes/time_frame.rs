use super::DialoguePass;
use crate::eliza::context::DialogueContext;
use crate::eliza::types::TimeFrame;
use regex::Regex;

pub struct TimeFramePass {
    time_frame_patterns: Vec<(TimeFrame, Vec<Regex>)>,
}

impl TimeFramePass {
    pub fn new() -> Self {
        let time_frame_patterns = vec![
            // 过去时态
            (
                TimeFrame::Past,
                vec![
                    r"(?i).*(?:以前|从前|曾经|过去|那时|当时|之前).*",
                    r"(?i).*(?:记得|想起|忘记|忘了).*",
                    r"(?i).*(?:已经|早已|已|曾|过).*",
                    r"(?i).*(?:昨天|上周|上个月|去年|前年).*",
                    r"(?i).*(?:小时候|年轻时|读书时).*",
                ]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
            ),
            // 现在时态
            (
                TimeFrame::Present,
                vec![
                    r"(?i).*(?:现在|此时|此刻|目前|当前|眼下).*",
                    r"(?i).*(?:正在|在|着).*",
                    r"(?i).*(?:今天|这周|这个月|今年).*",
                    r"(?i).*(?:最近|近来|这段时间).*",
                    r"(?i).*(?:每天|每次|总是|一直).*",
                ]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
            ),
            // 将来时态
            (
                TimeFrame::Future,
                vec![
                    r"(?i).*(?:将来|未来|以后|今后|往后).*",
                    r"(?i).*(?:打算|计划|准备|想要|希望).*",
                    r"(?i).*(?:会|能|可能|可以|要).*",
                    r"(?i).*(?:明天|下周|下个月|明年|后年).*",
                    r"(?i).*(?:即将|快要|将要|马上|就要).*",
                ]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
            ),
            // 习惯时态
            (
                TimeFrame::Habitual,
                vec![
                    r"(?i).*(?:经常|常常|总是|一直|向来).*",
                    r"(?i).*(?:习惯|惯例|规律|一般|通常).*",
                    r"(?i).*(?:每天|每周|每月|每年|每次).*",
                    r"(?i).*(?:反复|重复|循环|周而复始).*",
                    r"(?i).*(?:从来|一向|始终|永远).*",
                ]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
            ),
            // 假设时态
            (
                TimeFrame::Hypothetical,
                vec![
                    r"(?i).*(?:如果|假如|要是|假设|设想).*",
                    r"(?i).*(?:或许|可能|也许|大概|估计).*",
                    r"(?i).*(?:万一|倘若|一旦|若是).*",
                    r"(?i).*(?:恐怕|似乎|好像|仿佛).*",
                    r"(?i).*(?:应该|该|得|要).*",
                ]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
            ),
        ];

        Self {
            time_frame_patterns,
        }
    }

    fn identify_time_frame(&self, input: &str) -> Option<TimeFrame> {
        for (time_frame, patterns) in &self.time_frame_patterns {
            for pattern in patterns {
                if pattern.is_match(input) {
                    return Some(time_frame.clone());
                }
            }
        }
        None
    }
}

impl DialoguePass for TimeFramePass {
    fn process(&self, mut context: DialogueContext) -> DialogueContext {
        // 如果已经有时态，直接返回
        if context.time_frame.is_some() {
            return context;
        }

        // 识别时态
        context.time_frame = self.identify_time_frame(&context.input);

        context
    }
}
