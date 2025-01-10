mod eliza;

use eliza::Eliza;
use std::io::{self, Write, BufRead};

fn main() -> io::Result<()> {
    // 创建 Eliza 实例
    let eliza = Eliza::new();
    
    // 获取命令行参数
    let args: Vec<String> = std::env::args().collect();
    
    // 检查是否有命令行参数
    if args.len() > 1 {
        // 非交互模式：处理单句输入
        let input = args[1..].join(" ");
        let response = eliza.respond(input);
        println!("{}", response);
        return Ok(());
    }
    
    // 交互模式
    let stdin = io::stdin();
    let reader = stdin.lock();
    
    // 处理每一行输入
    for line in reader.lines() {
        let input = line?.trim().to_string();
        
        // 检查退出条件
        if input.as_str() == "quit" || input.as_str() == "exit" {
            break;
        }
        
        // 生成回应并立即输出
        let response = if input.as_str() == "你好" {
            "你好！我是 Eliza，一个心理咨询助手。很高兴见到你，让我们开始对话吧。".to_string()
        } else {
            eliza.respond(input)
        };
        
        println!("{}", response);
        io::stdout().flush()?;
    }
    
    Ok(())
} 