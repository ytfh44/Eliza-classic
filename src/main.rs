mod eliza;

use eliza::Eliza;
use eliza::compiler::transforms::{
    EmotionAdjuster,
    ResponseGenerator,
    ClauseGenerator,
    TransformConfig,
    TransformPipeline,
};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    // 获取命令行参数
    let args: Vec<String> = std::env::args().collect();
    
    // 创建转换管线
    let mut pipeline = TransformPipeline::new();
    
    // 添加转换器
    pipeline.add_transform(EmotionAdjuster::new());
    pipeline.add_transform(ClauseGenerator::new());
    pipeline.add_transform(ResponseGenerator::new());
    
    // 创建 Eliza 实例
    let eliza = Eliza::new();

    // 检查是否有命令行参数
    if args.len() > 1 {
        // 非对话模式：处理单句输入
        let input = args[1..].join(" ");
        let response = eliza.respond(input);
        println!("{}", response);
        return Ok(());
    }
    
    // 对话模式
    println!("你好！我是 Eliza，一个心理咨询聊天机器人。");
    println!("你可以和我分享任何困扰或者想法，我会尽力帮助你。");
    println!("如果你想结束对话，请输入 'quit' 或 'exit'。");
    println!("让我们开始吧！");
    
    // 主循环
    loop {
        // 读取用户输入
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).unwrap();
        let input = input.trim().to_string();
        
        // 检查退出条件
        if input.as_str() == "quit" || input.as_str() == "exit" {
            println!("谢谢你的分享，希望我们的对话对你有帮助。再见！");
            break;
        }
        
        // 生成回应
        let response = eliza.respond(input);
        
        // 输出回应
        println!("{}", response);
    }
    Ok(())
} 