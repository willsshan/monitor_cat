mod system_info;
mod data_manager;
mod chart_generator;
mod config;

use system_info::SystemMonitor;
use data_manager::DataManager;
use chart_generator::ChartGenerator;
use config::MonitorConfig;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use std::path::PathBuf;
use tokio::time::interval;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = MonitorConfig::normal();
    
    println!("=== 🚀 调试版系统监控器 ===");
    println!("模式: {}", config.mode_name);
    println!("采样间隔: {}秒", config.interval_secs);
    println!("报告周期: {}分钟", config.cycle_minutes);
    println!("");
    println!("🔍 调试信息已启用，将显示详细的处理流程");
    println("按Ctrl+C或输入'exit'停止监控并保存数据");
    println!("");

    let running = Arc::new(AtomicBool::new(true));
    let running_clone = running.clone();

    // Handle Ctrl+C
    ctrlc::set_handler(move || {
        println!("\n🛑 收到中断信号，开始优雅关闭...");
        running_clone.store(false, Ordering::SeqCst);
    })?;

    let monitor = Arc::new(Mutex::new(SystemMonitor::new()));
    let data_manager = Arc::new(Mutex::new(DataManager::new(config.cycle_minutes)));
    let chart_generator = Arc::new(ChartGenerator::new(1200, 800));

    // Create output directory
    let output_dir = PathBuf::from("monitoring_reports");
    std::fs::create_dir_all(&output_dir)?;
    println!("📁 输出目录已创建: {}", output_dir.display());

    let monitor_clone = monitor.clone();
    let data_manager_clone = data_manager.clone();
    let chart_generator_clone = chart_generator.clone();
    let running_clone = running.clone();
    let output_dir_clone = output_dir.clone();

    // Spawn monitoring task
    let monitoring_task = tokio::spawn(async move {
        let mut interval = interval(Duration::from_secs(config.interval_secs));
        let mut collection_count = 0;
        
        println!("🚀 监控任务已启动");
        
        while running_clone.load(Ordering::SeqCst) {
            println!("⏰ 等待下一次采样...");
            interval.tick().await;
            
            if !running_clone.load(Ordering::SeqCst) {
                println!("🛑 检测到停止信号，退出采样循环");
                break;
            }
            
            collection_count += 1;
            println!("📊 开始采集第{}个数据点...", collection_count);
            
            // Collect metrics
            let metric = {
                let mut monitor = monitor_clone.lock().unwrap();
                monitor.collect_metrics()
            };

            println!("[{}] ✅ 数据点采集完成 - CPU核心: {}, 内存: {:.1}%, 磁盘: {}",
                metric.timestamp.format("%H:%M:%S"),
                metric.cpu_usage_per_core.len(),
                metric.memory_usage_percent,
                metric.disk_io_usage.len()
            );

            // Add to data manager
            println!("📝 将数据点添加到数据管理器...");
            let completed_cycle = {
                let mut manager = data_manager_clone.lock().unwrap();
                let current_data = manager.get_current_data();
                if let Some(data) = current_data {
                    println!("📊 当前数据管理器状态: {} 个数据点", data.metrics.len());
                } else {
                    println!("📊 当前数据管理器状态: 空");
                }
                manager.add_metric(metric)
            };

            // If cycle is complete, generate chart
            if let Some(cycle_data) = completed_cycle {
                println!("🎯 检测到完整周期，开始生成报告...");
                println!("📈 周期数据: {} 到 {} ({} 个数据点)",
                    cycle_data.start_time.format("%H:%M:%S"),
                    cycle_data.end_time.format("%H:%M:%S"),
                    cycle_data.metrics.len()
                );
                
                let filename = format!("monitoring_report_{}.png", 
                    cycle_data.start_time.format("%Y%m%d_%H%M%S"));
                let output_path = output_dir_clone.join(filename);

                println!("🎨 正在生成图表: {}", output_path.display());
                match chart_generator_clone.generate_chart(&cycle_data, &output_path) {
                    Ok(_) => {
                        println!("✅ 报告生成成功: {}", output_path.display());
                        if output_path.exists() {
                            let size = std::fs::metadata(&output_path).map(|m| m.len()).unwrap_or(0);
                            println!("📊 文件大小: {} bytes", size);
                        }
                    },
                    Err(e) => {
                        eprintln!("❌ 报告生成失败: {}", e);
                    }
                }
            } else {
                println!("⏭️  未达到完整周期，继续采集...");
            }
        }
        
        println!("🛑 监控任务停止");
    });

    // Handle user input
    let running_clone = running.clone();
    let data_manager_clone = data_manager.clone();
    let chart_generator_clone = chart_generator.clone();
    let output_dir_clone = output_dir.clone();

    let input_task = tokio::spawn(async move {
        use std::io::{self, BufRead};
        
        println!("💬 输入处理器已启动，输入'exit'停止监控");
        
        let stdin = io::stdin();
        for line in stdin.lock().lines() {
            if let Ok(input) = line {
                if input.trim().eq_ignore_ascii_case("exit") {
                    println!("🚪 收到退出命令，停止监控...");
                    running_clone.store(false, Ordering::SeqCst);
                    break;
                }
            }
        }
        
        println!("🛑 输入处理器停止");
    });

    // Wait for tasks to complete
    println!("⏳ 等待任务完成...");
    
    tokio::select! {
        _ = monitoring_task => {
            println!("✅ 监控任务已完成");
        },
        _ = input_task => {
            println!("✅ 输入任务已完成");
        },
    }

    // Generate final report with remaining data
    println!("📋 正在生成最终报告...");
    println!("🔒 获取数据管理器锁...");
    let final_data = {
        let mut manager = data_manager.lock().unwrap();
        println!("📊 强制完成当前周期...");
        let result = manager.force_complete_cycle();
        
        if let Some(ref data) = result {
            println!("📋 找到数据: {} 个数据点", data.metrics.len());
        } else {
            println!("📋 没有找到当前周期数据");
        }
        result
    };

    if let Some(cycle_data) = final_data {
        if !cycle_data.metrics.is_empty() {
            println!("🎯 找到{}个数据点，生成最终报告...", cycle_data.metrics.len());
            println!("📊 最终数据详情:");
            println!("  - 开始时间: {}", cycle_data.start_time.format("%H:%M:%S"));
            println!("  - 结束时间: {}", cycle_data.end_time.format("%H:%M:%S"));
            println!("  - 总时长: {:?}", cycle_data.end_time - cycle_data.start_time);
            
            let filename = format!("monitoring_report_{}_final.png", 
                cycle_data.start_time.format("%Y%m%d_%H%M%S"));
            let output_path = output_dir.join(filename);

            println!("🎨 正在生成最终图表: {}", output_path.display());
            match chart_generator.generate_chart(&cycle_data, &output_path) {
                Ok(_) => {
                    println!("✅ 最终报告生成成功!");
                    if output_path.exists() {
                        let size = std::fs::metadata(&output_path).map(|m| m.len()).unwrap_or(0);
                        println!("📊 最终文件大小: {} bytes", size);
                    }
                }
                Err(e) => {
                    eprintln!("❌ 最终报告生成失败: {}", e);
                }
            }
        } else {
            println!("ℹ️  当前周期中没有数据需要保存");
        }
    } else {
        println!("ℹ️  没有当前周期数据需要保存");
    }

    println!("");
    println!("🎉 系统监控器已优雅停止");
    println!("📁 所有报告已保存到: {}", output_dir.display());
    
    // 列出目录内容
    if output_dir.exists() {
        println!("📋 输出目录内容:");
        if let Ok(entries) = std::fs::read_dir(&output_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                    println!("  📄 {} ({} bytes)", 
                        path.file_name().unwrap().to_string_lossy(), 
                        size
                    );
                }
            }
        }
    }
    
    Ok(())
}