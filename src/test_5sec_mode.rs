mod system_info;
mod data_manager;
mod chart_generator;
mod config;

use system_info::SystemMonitor;
use data_manager::DataManager;
use chart_generator::ChartGenerator;
use config::MonitorConfig;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 使用正常模式配置（5秒间隔）
    let config = MonitorConfig::normal();
    
    println!("=== 5秒采样模式测试 ===");
    println!("模式: {}", config.mode_name);
    println!("采样间隔: {}秒", config.interval_secs);
    println!("报告周期: {}分钟", config.cycle_minutes);
    println!("");
    println!("测试说明：采集6个数据点，每个间隔5秒，总时长25秒");
    println!("");

    let mut monitor = SystemMonitor::new();
    let mut data_manager = DataManager::new(config.cycle_minutes);
    let chart_generator = ChartGenerator::new(1920, 1080);  // 提高分辨率到Full HD

    // 创建输出目录
    let output_dir = PathBuf::from("test_5sec_reports");
    std::fs::create_dir_all(&output_dir)?;

    println!("开始5秒采样测试...");
    
    // 采集6个数据点，每个间隔5秒，总时长25秒
    for i in 0..6 {
        let start_collect = std::time::Instant::now();
        let metric = monitor.collect_metrics();
        let collect_time = start_collect.elapsed();
        
        println!("[{}] 第{}个数据点采集完成 (耗时{:?}) - CPU核心: {}, 内存: {:.1}%, 磁盘: {}",
            metric.timestamp.format("%H:%M:%S%.3f"),
            i + 1,
            collect_time,
            metric.cpu_usage_per_core.len(),
            metric.memory_usage_percent,
            metric.disk_io_usage.len()
        );
        
        data_manager.add_metric(metric);
        
        // 除了最后一次，都等待5秒
        if i < 5 {
            println!("等待5秒进行下一次采集...");
            std::thread::sleep(std::time::Duration::from_secs(config.interval_secs));
        }
    }

    println!("\n数据采集完成，生成测试报告...");
    
    // 强制完成当前周期并生成报告
    if let Some(cycle_data) = data_manager.force_complete_cycle() {
        println!("数据汇总：");
        println!("- 采集点数: {}", cycle_data.metrics.len());
        println!("- 开始时间: {}", cycle_data.start_time.format("%H:%M:%S"));
        println!("- 结束时间: {}", cycle_data.end_time.format("%H:%M:%S"));
        println!("- 总时长: {:?}", cycle_data.end_time - cycle_data.start_time);
        
        let filename = format!("5sec_test_report_{}.png", 
            cycle_data.start_time.format("%Y%m%d_%H%M%S"));
        let output_path = output_dir.join(filename);

        match chart_generator.generate_chart(&cycle_data, &output_path) {
            Ok(_) => {
                println!("✅ 5秒采样测试报告生成成功!");
                println!("输出文件: {}", output_path.display());
                
                if output_path.exists() {
                    let file_size = std::fs::metadata(&output_path)?.len();
                    println!("文件大小: {} bytes", file_size);
                    println!("图表时间跨度: {} 到 {}",
                        cycle_data.start_time.format("%H:%M:%S"),
                        cycle_data.end_time.format("%H:%M:%S")
                    );
                }
            },
            Err(e) => {
                println!("❌ 报告生成失败: {}", e);
                return Err(e);
            }
        }
    } else {
        println!("没有收集到数据!");
    }

    println!("\n=== 5秒采样模式测试完成 ===");
    println!("报告保存在: {}", output_dir.display());
    Ok(())
}