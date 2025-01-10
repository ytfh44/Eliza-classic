use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;

extern crate eliza_traditional;
use eliza_traditional::eliza::core::Eliza;

fn main() -> io::Result<()> {
    // 读取测试输入
    let inputs = read_lines("tests/dialogue_tests/inputs.txt")?;
    let input_count = inputs.len();  // 保存长度
    
    // 初始化对话管理器
    let eliza = Eliza::new();

    // 创建输出文件
    let mut output_file = File::create("tests/dialogue_tests/actual_outputs.txt")?;
    
    // 生成并保存回应
    for input in inputs {
        let response = eliza.respond(input);
        writeln!(output_file, "{}", response.trim())?;
    }

    // 如果需要，也可以读取并打印期望输出作为参考
    println!("\n=== 生成的回应已保存到 actual_outputs.txt ===\n");
    if let Ok(expected_outputs) = read_lines("tests/dialogue_tests/expected_outputs.txt") {
        println!("参考回应数量: {}", expected_outputs.len());
        println!("生成回应数量: {}", input_count);
    }

    Ok(())
}

// 辅助函数：读取文件内容到字符串向量
fn read_lines<P>(filename: P) -> io::Result<Vec<String>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    let reader = BufReader::new(file);
    reader.lines().collect()
} 