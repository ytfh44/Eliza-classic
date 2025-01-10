#!/bin/bash

# 编译项目
cargo build --release

# 检查输入文件是否存在
if [ ! -f "tests/dialogue_tests/inputs.txt" ]; then
    echo "Error: tests/dialogue_tests/inputs.txt not found"
    exit 1
fi

# 创建输出目录
mkdir -p test_results

# 创建测试结果文件
result_file="test_results/test_results_$(date +%s).txt"
echo "=== Test Results ===" > "$result_file"
echo "Timestamp: $(date)" >> "$result_file"
echo "====================\n" >> "$result_file"

# 启动 Eliza 进程
coproc eliza { cargo run --release --bin eliza-traditional; }

# 逐行读取输入文件并进行对话
while IFS= read -r input || [ -n "$input" ]; do
    # 跳过空行
    if [ -z "$input" ]; then
        continue
    fi
    
    # 记录输入
    echo "Input: $input" >> "$result_file"
    echo "Processing: $input"
    
    # 发送输入到 Eliza
    echo "$input" >&${eliza[1]}
    
    # 等待3秒
    sleep 3
    
    # 读取 Eliza 的响应
    read -r response <&${eliza[0]}
    
    # 记录输出
    echo "Output: $response" >> "$result_file"
    echo "--------------------\n" >> "$result_file"
done < "tests/dialogue_tests/inputs.txt"

# 发送退出命令
echo "exit" >&${eliza[1]}

# 等待 Eliza 进程结束
wait $eliza_PID

echo "=== Test Complete ===" >> "$result_file"
echo "Test completed. Results are in $result_file" 