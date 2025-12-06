#!/bin/bash

echo "=== 测试优雅关闭功能 ==="
echo "将启动监控程序，5秒后发送SIGINT信号模拟Ctrl+C"
echo ""

# 启动监控程序
export RUST_LOG=info
echo "🚀 启动监控程序..."
cargo run --release --bin monitor_cat &
MONITOR_PID=$!

echo "📝 监控程序PID: $MONITOR_PID"
echo "⏳ 等待5秒让程序采集一些数据..."
sleep 5

echo "🛑 发送SIGINT信号模拟Ctrl+C..."
kill -INT $MONITOR_PID

echo "⏳ 等待程序优雅关闭..."
wait $MONITOR_PID
EXIT_CODE=$?

echo ""
echo "=== 测试结果 ==="
echo "退出代码: $EXIT_CODE"
echo ""

# 检查是否生成了报告文件
echo "📁 检查报告文件..."
if [ -d "monitoring_reports" ]; then
    echo "✅ monitoring_reports 目录存在"
    ls -la monitoring_reports/
    echo ""
    
    # 查找最新的报告文件
    LATEST_REPORT=$(ls -t monitoring_reports/*.png 2>/dev/null | head -1)
    if [ -n "$LATEST_REPORT" ]; then
        echo "✅ 找到报告文件: $LATEST_REPORT"
        echo "📊 文件大小: $(stat -c%s "$LATEST_REPORT") bytes"
        echo "🕐 修改时间: $(stat -c%y "$LATEST_REPORT")"
    else
        echo "⚠️  未找到报告文件"
    fi
else
    echo "❌ monitoring_reports 目录不存在"
fi

echo ""
echo "=== 测试完成 ==="