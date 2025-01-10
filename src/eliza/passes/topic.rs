use super::DialoguePass;
use crate::eliza::context::DialogueContext;
use crate::eliza::types::Topic;
use regex::Regex;
use std::collections::{HashMap, HashSet};

pub struct TopicPass {
    topic_patterns: HashMap<Topic, Vec<Regex>>,
    topic_keywords: HashMap<Topic, HashSet<String>>,
}

impl TopicPass {
    pub fn new() -> Self {
        let mut topic_patterns = HashMap::new();
        let mut topic_keywords = HashMap::new();

        // 问候模式
        topic_patterns.insert(
            Topic::Greeting,
            vec![r"(?i)^(?:你好|您好|早上好|下午好|晚上好|嗨|哈喽|在吗|在不在|有人吗).*"]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
        );

        // 家庭模式
        topic_patterns.insert(
            Topic::Family,
            vec![r"(?i).*(?:父母|爸爸|妈妈|父亲|母亲|儿子|女儿|孩子|家人|家庭|婚姻|结婚|离婚).*"]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
        );

        // 工作模式
        topic_patterns.insert(
            Topic::Work,
            vec![r"(?i).*(?:工作|职业|事业|公司|老板|同事|项目|任务|工资|薪水|加班|升职|跳槽).*"]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
        );

        // 学习模式
        topic_patterns.insert(
            Topic::Study,
            vec![r"(?i).*(?:学习|考试|成绩|课程|作业|论文|毕业|学校|老师|同学|教育|培训).*"]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
        );

        // 人际关系模式
        topic_patterns.insert(
            Topic::Relationship,
            vec![r"(?i).*(?:朋友|友谊|关系|相处|交往|沟通|信任|背叛|分手|恋爱|爱情).*"]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
        );

        // 自我认知模式
        topic_patterns.insert(
            Topic::SelfIdentity,
            vec![r"(?i).*(?:我是|我觉得自己|我认为自己|我的性格|我的个性|我的缺点|我的优点).*"]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
        );

        // 理想抱负模式
        topic_patterns.insert(
            Topic::Aspiration,
            vec![r"(?i).*(?:理想|梦想|目标|追求|希望|期待|未来|规划|计划).*"]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
        );

        // 时间相关模式
        topic_patterns.insert(
            Topic::TimeRelated,
            vec![r"(?i).*(?:过去|现在|将来|以前|从前|曾经|未来|最近|这段时间).*"]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
        );

        // 比较模式
        topic_patterns.insert(
            Topic::Comparison,
            vec![r"(?i).*(?:比较|相比|对比|不如|胜过|优于|差于|更加|更好|更差).*"]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
        );

        // 生活方式模式
        topic_patterns.insert(
            Topic::LifeStyle,
            vec![r"(?i).*(?:生活|习惯|作息|饮食|运动|休息|娱乐|爱好|兴趣).*"]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
        );

        // 健康模式
        topic_patterns.insert(
            Topic::Health,
            vec![r"(?i).*(?:健康|身体|疾病|症状|医生|医院|治疗|药物|康复|保养).*"]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
        );

        // 身体症状模式
        topic_patterns.insert(
            Topic::PhysicalSymptom,
            vec![
                r"(?i).*(?:头疼|头痛|牙疼|胃痛|腹痛|心痛|浑身疼|关节痛|肌肉痛).*",
                r"(?i).*(?:恶心|呕吐|发烧|感冒|咳嗽|喉咙痛|鼻塞|流鼻涕|打喷嚏).*",
                r"(?i).*(?:失眠|睡不着|多梦|噩梦|疲劳|乏力|没精神|头晕|眩晕).*",
                r"(?i).*(?:心悸|胸闷|气短|呼吸困难|出汗|发抖|手脚发麻|皮疹|瘙痒).*",
            ]
            .into_iter()
            .map(|p| Regex::new(p).unwrap())
            .collect(),
        );

        // 财务模式
        topic_patterns.insert(
            Topic::Finance,
            vec![r"(?i).*(?:钱|财务|经济|收入|支出|储蓄|投资|理财|债务|贷款).*"]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
        );

        // 职业发展模式
        topic_patterns.insert(
            Topic::Career,
            vec![r"(?i).*(?:职业规划|发展方向|晋升|转行|创业|职场|竞争|机会|挑战).*"]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
        );

        // 兴趣爱好模式
        topic_patterns.insert(
            Topic::Hobby,
            vec![r"(?i).*(?:兴趣|爱好|特长|才艺|音乐|绘画|运动|阅读|写作|摄影).*"]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
        );

        // 问题模式
        topic_patterns.insert(
            Topic::Question,
            vec![r"(?i).*(?:为什么|怎么|如何|是不是|能不能|可不可以|会不会).*"]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
        );

        // 初始化关键词集合
        for (topic, patterns) in &topic_patterns {
            let mut keywords = HashSet::new();
            match topic {
                Topic::Greeting => {
                    keywords.extend(vec![
                        "你好",
                        "您好",
                        "早上好",
                        "下午好",
                        "晚上好",
                        "嗨",
                        "哈喽",
                        "在吗",
                        "在不在",
                        "有人吗",
                    ]);
                }
                Topic::Family => {
                    keywords.extend(vec![
                        "父母", "爸爸", "妈妈", "父亲", "母亲", "儿子", "女儿", "孩子", "家人",
                        "家庭", "婚姻", "结婚", "离婚",
                    ]);
                }
                Topic::Work => {
                    keywords.extend(vec![
                        "工作", "职业", "事业", "公司", "老板", "同事", "项目", "任务", "工资",
                        "薪水", "加班", "升职", "跳槽",
                    ]);
                }
                Topic::Study => {
                    keywords.extend(vec![
                        "学习", "考试", "成绩", "课程", "作业", "论文", "毕业", "学校", "老师",
                        "同学", "教育", "培训",
                    ]);
                }
                Topic::Relationship => {
                    keywords.extend(vec![
                        "朋友", "友谊", "关系", "相处", "交往", "沟通", "信任", "背叛", "分手",
                        "恋爱", "爱情",
                    ]);
                }
                Topic::SelfIdentity => {
                    keywords.extend(vec![
                        "我是", "自己", "性格", "个性", "缺点", "优点", "特点", "个人", "身份",
                        "角色",
                    ]);
                }
                Topic::Aspiration => {
                    keywords.extend(vec![
                        "理想", "梦想", "目标", "追求", "希望", "期待", "未来", "规划", "计划",
                    ]);
                }
                Topic::TimeRelated => {
                    keywords.extend(vec![
                        "过去",
                        "现在",
                        "将来",
                        "以前",
                        "从前",
                        "曾经",
                        "未来",
                        "最近",
                        "这段时间",
                    ]);
                }
                Topic::Comparison => {
                    keywords.extend(vec![
                        "比较", "相比", "对比", "不如", "胜过", "优于", "差于", "更加", "更好",
                        "更差",
                    ]);
                }
                Topic::LifeStyle => {
                    keywords.extend(vec![
                        "生活", "习惯", "作息", "饮食", "运动", "休息", "娱乐", "爱好", "兴趣",
                    ]);
                }
                Topic::Health => {
                    keywords.extend(vec![
                        "健康", "身体", "疾病", "症状", "医生", "医院", "治疗", "药物", "康复",
                        "保养",
                    ]);
                }
                Topic::PhysicalSymptom => {
                    keywords.extend(vec![
                        "头疼",
                        "头痛",
                        "牙疼",
                        "胃痛",
                        "腹痛",
                        "心痛",
                        "浑身疼",
                        "关节痛",
                        "肌肉痛",
                        "恶心",
                        "呕吐",
                        "发烧",
                        "感冒",
                        "咳嗽",
                        "喉咙痛",
                        "鼻塞",
                        "流鼻涕",
                        "打喷嚏",
                        "失眠",
                        "睡不着",
                        "多梦",
                        "噩梦",
                        "疲劳",
                        "乏力",
                        "没精神",
                        "头晕",
                        "眩晕",
                        "心悸",
                        "胸闷",
                        "气短",
                        "呼吸困难",
                        "出汗",
                        "发抖",
                        "手脚发麻",
                        "皮疹",
                        "瘙痒",
                    ]);
                }
                Topic::Finance => {
                    keywords.extend(vec![
                        "钱", "财务", "经济", "收入", "支出", "储蓄", "投资", "理财", "债务",
                        "贷款",
                    ]);
                }
                Topic::Career => {
                    keywords.extend(vec![
                        "职业规划",
                        "发展方向",
                        "晋升",
                        "转行",
                        "创业",
                        "职场",
                        "竞争",
                        "机会",
                        "挑战",
                    ]);
                }
                Topic::Hobby => {
                    keywords.extend(vec![
                        "兴趣", "爱好", "特长", "才艺", "音乐", "绘画", "运动", "阅读", "写作",
                        "摄影",
                    ]);
                }
                Topic::Question => {
                    keywords.extend(vec![
                        "为什么",
                        "怎么",
                        "如何",
                        "是不是",
                        "能不能",
                        "可不可以",
                        "会不会",
                    ]);
                }
                Topic::General => {
                    keywords.extend(vec!["这个", "那个", "事情", "问题", "情况", "状况"]);
                }
                Topic::MentalHealth => {
                    keywords.extend(vec![
                        "心理", "精神", "压力", "焦虑", "抑郁", "烦恼", "困扰", "心情",
                    ]);
                }
                Topic::EmotionalCrisis => {
                    keywords.extend(vec!["崩溃", "绝望", "痛苦", "受不了", "撑不住", "活不下去"]);
                }
                Topic::SuicidalThought => {
                    keywords.extend(vec!["自杀", "轻生", "死", "结束生命", "不想活"]);
                }
                Topic::Future => {
                    keywords.extend(vec!["未来", "将来", "前途", "发展", "规划", "计划", "展望"]);
                }
            }
            topic_keywords.insert(
                topic.clone(),
                keywords.into_iter().map(String::from).collect(),
            );
        }

        Self {
            topic_patterns,
            topic_keywords,
        }
    }

    fn identify_topics(&self, input: &str, tokens: &[String]) -> HashSet<Topic> {
        let mut topics = HashSet::new();

        // 使用正则表达式匹配
        for (topic, patterns) in &self.topic_patterns {
            for pattern in patterns {
                if pattern.is_match(input) {
                    topics.insert(topic.clone());
                    break;
                }
            }
        }

        // 使用关键词匹配
        for token in tokens {
            for (topic, keywords) in &self.topic_keywords {
                if keywords.contains(token) {
                    topics.insert(topic.clone());
                }
            }
        }

        // 如果没有识别出任何主题，使用通用主题
        if topics.is_empty() {
            topics.insert(Topic::General);
        }

        topics
    }
}

impl DialoguePass for TopicPass {
    fn process(&self, mut context: DialogueContext) -> DialogueContext {
        // 如果已经有主题识别结果，直接返回
        if !context.topics.is_empty() {
            return context;
        }

        // 识别主题
        context.topics = self.identify_topics(&context.input, &context.tokens);

        context
    }
}
