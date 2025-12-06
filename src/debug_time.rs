mod system_info;
mod data_manager;

use system_info::SystemMonitor;
use data_manager::DataManager;
use chrono::Local;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Debug Time Analysis - Checking timestamp generation");

    let mut monitor = SystemMonitor::new();
    let mut data_manager = DataManager::new(1); // 1 minute cycle
    
    println!("Collecting 5 metrics with 1-second intervals...");
    for i in 0..5 {
        let metric = monitor.collect_metrics();
        let timestamp_str = metric.timestamp.format("%Y-%m-%d %H:%M:%S%.3f").to_string();
        
        println!("Metric {}: timestamp = {}", i + 1, timestamp_str);
        println!("         CPU: {} cores, Memory: {:.1}%", 
            metric.cpu_usage_per_core.len(), 
            metric.memory_usage_percent);
        
        data_manager.add_metric(metric);
        std::thread::sleep(std::time::Duration::from_secs(1));
    }

    // Get the data and analyze timestamps
    let cycle_data = data_manager.force_complete_cycle();
    
    if let Some(data) = cycle_data {
        println!("\n=== Time Analysis ===");
        println!("Start time: {}", data.start_time.format("%Y-%m-%d %H:%M:%S%.3f"));
        println!("End time: {}", data.end_time.format("%Y-%m-%d %H:%M:%S%.3f"));
        println!("Number of metrics: {}", data.metrics.len());
        
        println!("\n=== Individual Timestamps ===");
        for (i, metric) in data.metrics.iter().enumerate() {
            println!("Metric {}: {}", 
                i + 1, 
                metric.timestamp.format("%Y-%m-%d %H:%M:%S%.3f"));
        }
        
        // Check if timestamps are different
        let unique_timestamps: std::collections::HashSet<_> = data.metrics.iter()
            .map(|m| m.timestamp.timestamp_millis())
            .collect();
        
        println!("\n=== Analysis ===");
        println!("Unique timestamps: {}", unique_timestamps.len());
        println!("Total metrics: {}", data.metrics.len());
        
        if unique_timestamps.len() == data.metrics.len() {
            println!("✅ All timestamps are unique!");
        } else {
            println!("❌ Some timestamps are duplicated!");
        }
        
        // Check time range
        if let (Some(first), Some(last)) = (data.metrics.first(), data.metrics.last()) {
            let duration = last.timestamp - first.timestamp;
            println!("Time span: {:?}", duration);
        }
    }

    Ok(())
}