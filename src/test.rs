mod system_info;
mod data_manager;
mod chart_generator;
mod config;

use system_info::SystemMonitor;
use data_manager::DataManager;
use chart_generator::ChartGenerator;
use config::MonitorConfig;
use std::path::PathBuf;
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = MonitorConfig::test();
    
    println!("System Monitor Test Mode - {}", config.mode_name);
    println!("Collecting metrics every {} seconds for 2 minutes...", config.interval_secs);

    let mut monitor = SystemMonitor::new();
    let mut data_manager = DataManager::new(config.cycle_minutes);
    let chart_generator = ChartGenerator::new(1920, 1080);  // 提高分辨率到Full HD

    // Create output directory
    let output_dir = PathBuf::from("test_reports");
    std::fs::create_dir_all(&output_dir)?;

    // Calculate number of iterations for 2 minutes
    let total_duration = std::time::Duration::from_secs(120); // 2 minutes
    let interval = Duration::from_secs(config.interval_secs);
    let iterations = (total_duration.as_secs() / interval.as_secs()) as usize;

    println!("Running {} iterations with {}-second intervals...", iterations, config.interval_secs);
    
    for i in 0..iterations {
        let metric = monitor.collect_metrics();
        println!("[{}] Iteration {}/{} - CPU cores: {}, Memory: {:.1}%, Disks: {}",
            metric.timestamp.format("%H:%M:%S"),
            i + 1,
            iterations,
            metric.cpu_usage_per_core.len(),
            metric.memory_usage_percent,
            metric.disk_io_usage.len()
        );
        
        // Add to data manager
        let completed_cycle = data_manager.add_metric(metric);

        // If cycle is complete, generate chart
        if let Some(cycle_data) = completed_cycle {
            let filename = format!("test_report_{}.png", 
                cycle_data.start_time.format("%Y%m%d_%H%M%S"));
            let output_path = output_dir.join(filename);

            match chart_generator.generate_chart(&cycle_data, &output_path) {
                Ok(_) => println!("Test report generated successfully!"),
                Err(e) => eprintln!("Failed to generate chart: {}", e),
            }
        }

        std::thread::sleep(interval);
    }

    // Generate final report
    let final_data = data_manager.force_complete_cycle();
    
    if let Some(cycle_data) = final_data {
        let filename = format!("test_report_{}_final.png", 
            cycle_data.start_time.format("%Y%m%d_%H%M%S"));
        let output_path = output_dir.join(filename);

        match chart_generator.generate_chart(&cycle_data, &output_path) {
            Ok(_) => println!("Final test report saved successfully!"),
            Err(e) => eprintln!("Failed to save final chart: {}", e),
        }
    }

    println!("Test completed. Reports saved in: {}", output_dir.display());
    Ok(())
}