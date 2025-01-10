use super::DialoguePass;
use crate::eliza::context::DialogueContext;
use crate::eliza::types::RelationType;
use regex::Regex;

pub struct RelationPass {
    relation_patterns: Vec<(RelationType, Vec<Regex>)>,
}

impl RelationPass {
    pub fn new() -> Self {
        let relation_patterns = vec![
            // 家庭关系
            (
                RelationType::Family,
                vec![
                    r"(?i).*(?:父母|爸爸|妈妈|父亲|母亲|爹|娘).*",
                    r"(?i).*(?:儿子|女儿|孩子|宝宝|小孩).*",
                    r"(?i).*(?:哥哥|姐姐|弟弟|妹妹|兄弟|姐妹).*",
                    r"(?i).*(?:爷爷|奶奶|外公|外婆|祖父|祖母).*",
                    r"(?i).*(?:叔叔|阿姨|舅舅|姑姑|姨妈|姑父|姨父).*",
                    r"(?i).*(?:堂兄|堂弟|堂姐|堂妹|表兄|表弟|表姐|表妹).*",
                    r"(?i).*(?:公公|婆婆|岳父|岳母|婆家|娘家).*",
                    r"(?i).*(?:老公|丈夫|先生|老婆|妻子|夫人).*",
                ]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
            ),
            // 朋友关系
            (
                RelationType::Friend,
                vec![
                    r"(?i).*(?:朋友|好友|密友|挚友|闺蜜).*",
                    r"(?i).*(?:同学|校友|室友|舍友|同窗).*",
                    r"(?i).*(?:玩伴|伙伴|搭档|哥们|兄弟).*",
                    r"(?i).*(?:发小|老友|老同学|老朋友).*",
                    r"(?i).*(?:网友|笔友|聊友|微友).*",
                ]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
            ),
            // 同事关系
            (
                RelationType::Colleague,
                vec![
                    r"(?i).*(?:同事|同僚|同行|同仁|伙伴).*",
                    r"(?i).*(?:上司|领导|老板|主管|经理).*",
                    r"(?i).*(?:下属|手下|员工|同组|组员).*",
                    r"(?i).*(?:师傅|徒弟|前辈|后辈|同期).*",
                    r"(?i).*(?:合作伙伴|客户|供应商|甲方|乙方).*",
                ]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
            ),
            // 恋爱关系
            (
                RelationType::Romantic,
                vec![
                    r"(?i).*(?:男朋友|女朋友|对象|恋人|情人).*",
                    r"(?i).*(?:前男友|前女友|前任|暧昧|暗恋).*",
                    r"(?i).*(?:喜欢的人|爱的人|心上人|意中人).*",
                    r"(?i).*(?:追求者|追求|表白|示好|约会).*",
                    r"(?i).*(?:相亲|联谊|约会|恋爱|爱情).*",
                ]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
            ),
            // 专业关系
            (
                RelationType::Professional,
                vec![
                    r"(?i).*(?:老师|教授|导师|辅导员|班主任).*",
                    r"(?i).*(?:学生|学员|实习生|研究生|博士生).*",
                    r"(?i).*(?:医生|护士|病人|患者|医护).*",
                    r"(?i).*(?:律师|会计|顾问|咨询师|专家).*",
                    r"(?i).*(?:客服|销售|技术|工程师|设计师).*",
                ]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
            ),
            // 社交关系
            (
                RelationType::Social,
                vec![
                    r"(?i).*(?:邻居|街坊|左邻右舍|社区).*",
                    r"(?i).*(?:群友|粉丝|关注|博主|up主).*",
                    r"(?i).*(?:陌生人|路人|过客|熟人|生人).*",
                    r"(?i).*(?:队友|对手|竞争者|敌人|对方).*",
                    r"(?i).*(?:社团|协会|组织|团体|圈子).*",
                ]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
            ),
            // 自我关系
            (
                RelationType::SelfRelation,
                vec![
                    r"(?i).*(?:我自己|自己|本人|个人|自我).*",
                    r"(?i).*(?:内心|内在|心理|性格|个性).*",
                    r"(?i).*(?:过去的我|现在的我|未来的我).*",
                    r"(?i).*(?:理想中的我|真实的我|另一个我).*",
                    r"(?i).*(?:自我认知|自我评价|自我认识).*",
                ]
                .into_iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
            ),
        ];

        Self { relation_patterns }
    }

    fn identify_relation(&self, input: &str) -> Option<RelationType> {
        for (relation_type, patterns) in &self.relation_patterns {
            for pattern in patterns {
                if pattern.is_match(input) {
                    return Some(relation_type.clone());
                }
            }
        }
        None
    }
}

impl DialoguePass for RelationPass {
    fn process(&self, mut context: DialogueContext) -> DialogueContext {
        // 如果已经有关系类型，直接返回
        if context.relation_type.is_some() {
            return context;
        }

        // 识别关系类型
        context.relation_type = self.identify_relation(&context.input);

        context
    }
}
