use std::io::{self, Write};
use colored::*;
use regex::Regex;

mod eliza;
use eliza::Eliza;

fn main() {
    let eliza = Eliza::new();
    let quit_patterns = vec![
        Regex::new(r"(?i)\b(quit|exit|bye|goodbye)\b").unwrap(),
        Regex::new(r"(?i).*(再见|拜拜|退出|结束|停止|不聊了|回头见).*").unwrap(),
    ];

    // 打印欢迎信息
    println!("{}", "你好，我是Eliza，今天我是你的心理治疗师。".green());
    println!("{}", "请告诉我最近有什么烦恼？（输入'再见'结束对话）".green());

    loop {
        print!("{}", "你说: ".cyan());
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        if input.is_empty() {
            continue;
        }

        // 检查是否要退出
        if quit_patterns.iter().any(|pattern| pattern.is_match(input)) {
            println!("{}", "再见！保重！".green());
            break;
        }

        // 获取Eliza的回应
        let response = eliza.respond(input.to_string());
        println!("{} {}", "Eliza:".yellow(), response.green());
    }
}
