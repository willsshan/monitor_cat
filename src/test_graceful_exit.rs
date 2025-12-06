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
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = MonitorConfig::normal();
    
    println!("=== 🧪 Ctrl+C 优雅退出测试 ===");
    println!("模式: {}", config.mode_name);
    println!("采样间隔: {}秒", config.interval_secs);
    println!("测试说明: 程序将运行直到收到Ctrl+C信号");
    println!("预期行为: 收到信号后应保存当前数据并生成报告");
    println!("");

    let running = Arc::new(AtomicBool::new(true));
    let running_clone = running.clone();

    // Handle Ctrl+C
    ctrlc::set_handler(move || {
        println!("\n🛑 收到Ctrl+C信号，开始优雅关闭...");
        running_clone.store(false, Ordering::SeqCst);
    })?;

    let monitor = Arc::new(Mutex::new(SystemMonitor::new()));
    let data_manager = Arc::new(Mutex::new(DataManager::new(config.cycle_minutes)));
    let chart_generator = Arc::new(ChartGenerator::new(1920, 1080));  // 提高分辨率到Full HD

    // Create output目录
    let output_dir = PathBuf::from("graceful_exit_test_reports");
    std::fs::create_dir_all(&output_dir)?;
    println!("📁 输出目录: {}", output_dir.display());

    println!("🚀 开始监控... (按Ctrl+C停止)");
    
    let mut collection_count = 0;
    
    // 主监控循环
    while running.load(Ordering::SeqCst) {
        collection_count += 1;
        println!("📊 采集第{}个数据点...", collection_count);
        
        let mut monitor = monitor.lock().unwrap();
        let metric = monitor.collect_metrics();
        
        println!("[{}] ✅ 数据点{}采集完成 - CPU: {}核, 内存: {:.1}%", 
            metric.timestamp.format("%H:%M:%S"),
            collection_count,
            metric.cpu_usage_per_core.len(),
            metric.memory_usage_percent
        );
        
        // 添加到数据管理器
        println!("📝 添加到数据管理器...");
        let mut manager = data_manager.lock().unwrap();
        let completed_cycle = manager.add_metric(metric);
        
        if let Some(cycle_data) = completed_cycle {
            println!("🎯 检测到完整周期，生成报告...");
            let filename = format!("test_report_{}.png", cycle_data.start_time.format("%Y%m%d_%H%M%S"));
            let output_path = output_dir.join(filename);
            
            match chart_generator.generate_chart(&cycle_data, &output_path) {
                Ok(_) => println!("✅ 周期报告生成成功: {}", output_path.display()),
                Err(e) => eprintln!("❌ 周期报告生成失败: {}", e),
            }
        }
        
        if running.load(Ordering::SeqCst) {
            println!("⏰ 等待{}秒进行下一次采集...", config.interval_secs);
            std::thread::sleep(std::time::Duration::from_secs(config.interval_secs));
        }
    }

    // 优雅关闭处理
    println!("\n🛑 检测到停止信号，开始保存数据...");
    
    // 获取当前数据
    println!("🔒 强制完成当前周期...");
    let final_data = {
        let mut manager = data_manager.lock().unwrap();
        manager.force_complete_cycle()
    };
    
    if let Some(cycle_data) = final_data {
        if !cycle_data.metrics.is_empty() {
            println!("🎯 找到{}个数据点，生成最终报告...", cycle_data.metrics.len());
            println!("📊 数据详情:");
            println!("  - 开始时间: {}", cycle_data.start_time.format("%H:%M:%S"));
            println!("  - 结束时间: {}", cycle_data.end_time.format("%H:%M:%S"));
            println!("  - 总时长: {:?}", cycle_data.end_time - cycle_data.start_time);
            
            let filename = format!("final_report_{}.png", cycle_data.start_time.format("%Y%m%d_%H%M%S"));
            let output_path = output_dir.join(filename);
            
            println!("🎨 正在生成最终图表...");
            match chart_generator.generate_chart(&cycle_data, &output_path) {
                Ok(_) => {
                    println!("✅ 最终报告生成成功!");
                    println!("📁 文件路径: {}", output_path.display());
                    
                    if output_path.exists() {
                        let size = std::fs::metadata(&output_path).map(|m| m.len()).unwrap_or(0);
                        println!("📊 文件大小: {} bytes", size);
                    }
                }
                Err(e) => eprintln!("❌ 最终报告生成失败: {}", e),
            }
        } else {
            println!("ℹ️  没有数据需要保存");
        }
    } else {
        println!("ℹ️  没有周期数据需要保存");
    }

    println!("\n🎉 优雅关闭完成!");
    println!("📁 所有报告已保存到: {}", output_dir.display());
    
    // 列出目录内容
    if output_dir.exists() {
        println!("📋 输出文件:");
        if let Ok(entries) = std::fs::read_dir(&output_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() && path.extension().map_or(false, |ext| ext == "png") {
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