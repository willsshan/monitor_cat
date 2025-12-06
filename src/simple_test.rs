mod system_info;
mod data_manager;
mod chart_generator;
mod config;

use system_info::SystemMonitor;
use data_manager::DataManager;
use chart_generator::ChartGenerator;
use config::MonitorConfig;
use std::path::PathBuf;
use chrono::Local;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = MonitorConfig::simple_test();
    
    println!("Simple Chart Generation Test - {}", config.mode_name);
    println!("Collecting metrics every {} seconds for 30 seconds...", config.interval_secs);

    // Create test data
    let mut monitor = SystemMonitor::new();
    let mut data_manager = DataManager::new(config.cycle_minutes);
    
    println!("Collecting {} metrics with {}-second intervals...", 30, config.interval_secs);
    for i in 0..30 {
        let metric = monitor.collect_metrics();
        let timestamp_str = metric.timestamp.format("%H:%M:%S%.3f").to_string();
        println!("[{}] Metric {} collected", timestamp_str, i + 1);
        data_manager.add_metric(metric);
        std::thread::sleep(std::time::Duration::from_secs(config.interval_secs));
    }

    // Force complete cycle
    let cycle_data = data_manager.force_complete_cycle();
    
    if let Some(data) = cycle_data {
        println!("\n=== Detailed Time Analysis ===");
        println!("Start time: {}", data.start_time.format("%H:%M:%S%.3f"));
        println!("End time: {}", data.end_time.format("%H:%M:%S%.3f"));
        println!("Time span: {:?}", data.end_time - data.start_time);
        println!("Number of data points: {}", data.metrics.len());
        
        println!("\n=== Individual Data Points ===");
        for (i, metric) in data.metrics.iter().enumerate() {
            println!("Point {}: {} - CPU0: {:.1}%, Memory: {:.1}%", 
                i + 1,
                metric.timestamp.format("%H:%M:%S%.3f"),
                metric.cpu_usage_per_core.get(0).unwrap_or(&0.0),
                metric.memory_usage_percent
            );
        }
        
        // Calculate time range for chart
        let min_time = data.metrics.iter().map(|m| m.timestamp).min().unwrap();
        let max_time = data.metrics.iter().map(|m| m.timestamp).max().unwrap();
        let time_range = max_time - min_time;
        
        println!("\n=== Chart Configuration ===");
        println!("Chart time range: {} to {}", 
            min_time.format("%H:%M:%S%.3f"),
            max_time.format("%H:%M:%S%.3f")
        );
        println!("Time format for labels: %H:%M:%S");
        println!("Expected X-axis labels: 10");
        
        println!("\n=== Generating Enhanced Chart ===");
        
        let chart_generator = ChartGenerator::new(1920, 1080);  // 提高分辨率到Full HD
        let output_dir = PathBuf::from("simple_test_reports");
        std::fs::create_dir_all(&output_dir)?;
        
        let filename = format!("simple_test_{}sec_{}.png", 
            config.interval_secs,
            data.start_time.format("%Y%m%d_%H%M%S"));
        let output_path = output_dir.join(filename);

        match chart_generator.generate_chart(&data, &output_path) {
            Ok(_) => {
                println!("Enhanced chart generated successfully!");
                println!("Output file: {}", output_path.display());
                
                if output_path.exists() {
                    let file_size = std::fs::metadata(&output_path)?.len();
                    println!("File size: {} bytes", file_size);
                    
                    // Analyze the file creation time vs data time
                    println!("\n=== Verification ===");
                    println!("Chart file created at: {}", Local::now().format("%H:%M:%S"));
                    println!("Data time range: {} to {}",
                        data.start_time.format("%H:%M:%S"),
                        data.end_time.format("%H:%M:%S")
                    );
                }
            },
            Err(e) => {
                println!("Failed to generate chart: {}", e);
                return Err(e);
            }
        }
    } else {
        println!("No data collected!");
    }

    Ok(())
}