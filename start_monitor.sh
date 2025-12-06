#!/bin/bash

echo "System Monitor Tool - Mode Selection"
echo "===================================="
echo "1) Normal Mode     - 5s intervals, 2-hour cycles (推荐日常监控)"
echo "2) Fast Mode       - 1s intervals, 5-minute cycles (高速详细监控)"
echo "3) Test Mode       - 10s intervals, 2-minute cycles (功能测试)"
echo "4) Simple Test     - 1s intervals, 30s demo (快速图表测试)"
echo ""

# 读取用户选择
read -p "Select monitoring mode (1-4) [default: 1]: " mode

# 默认选择正常模式
if [ -z "$mode" ]; then
    mode=1
fi

case $mode in
    1)
        echo "Starting Normal Mode Monitor..."
        echo "Collecting metrics every 5 seconds, generating reports every 2 hours"
        echo "Press Ctrl+C or type 'exit' to stop monitoring"
        echo ""
        cargo run --release --bin monitor_cat
        ;;
    2)
        echo "Starting Fast Mode Monitor..."
        echo "Collecting metrics every 1 second, generating reports every 5 minutes"
        echo "Warning: High-frequency monitoring may increase system load"
        echo "Press Ctrl+C or type 'exit' to stop monitoring"
        echo ""
        cargo run --release --bin fast_monitor
        ;;
    3)
        echo "Starting Test Mode Monitor..."
        echo "Collecting metrics every 10 seconds for 2 minutes"
        echo "Press Ctrl+C to stop monitoring"
        echo ""
        cargo run --release --bin test_monitor
        ;;
    4)
        echo "Starting Simple Test..."
        echo "Collecting 30 metrics every 1 second (30-second demo)"
        echo ""
        cargo run --release --bin simple_test
        ;;
    *)
        echo "Invalid selection. Please choose 1-4"
        exit 1
        ;;
esac