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
use tokio::task::JoinHandle;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = MonitorConfig::normal();
    
    println!("System Monitor Started - {}", config.mode_name);
    println!("Collecting metrics every {} seconds", config.interval_secs);
    println!("Generating reports every {} minutes", config.cycle_minutes);
    println!("Type 'exit' or press Ctrl+C to stop monitoring and save current data");

    let running = Arc::new(AtomicBool::new(true));
    let running_clone = running.clone();

    // Handle Ctrl+C
    ctrlc::set_handler(move || {
        println!("\n🛑 Received interrupt signal. Shutting down gracefully...");
        running_clone.store(false, Ordering::SeqCst);
    })?;

    let monitor = Arc::new(Mutex::new(SystemMonitor::new()));
    let data_manager = Arc::new(Mutex::new(DataManager::new(config.cycle_minutes)));
    let chart_generator = Arc::new(ChartGenerator::new(1920, 1080));  // 提高分辨率到Full HD

    // Create output directory
    let output_dir = PathBuf::from("monitoring_reports");
    std::fs::create_dir_all(&output_dir)?;

    let monitor_clone = monitor.clone();
    let data_manager_clone = data_manager.clone();
    let chart_generator_clone = chart_generator.clone();
    let running_clone = running.clone();
    let output_dir_clone = output_dir.clone();

    // Spawn monitoring task
    let monitoring_task: JoinHandle<Result<(), Box<dyn std::error::Error>>> = tokio::spawn(async move {
        let mut interval = interval(Duration::from_secs(config.interval_secs));
        let mut collection_count = 0;
        
        println!("🚀 Monitoring task started...");
        
        while running_clone.load(Ordering::SeqCst) {
            interval.tick().await;
            collection_count += 1;
            
            // Collect metrics
            let metric = {
                let mut monitor = monitor_clone.lock().unwrap();
                monitor.collect_metrics()
            };

            println!("[{}] 📊 Collected metrics (#{}) - CPU cores: {}, Memory: {:.1}%, Disks: {}",
                metric.timestamp.format("%H:%M:%S"),
                collection_count,
                metric.cpu_usage_per_core.len(),
                metric.memory_usage_percent,
                metric.disk_io_usage.len()
            );

            // Add to data manager
            let completed_cycle = {
                let mut manager = data_manager_clone.lock().unwrap();
                manager.add_metric(metric)
            };

            // If cycle is complete, generate chart
            if let Some(cycle_data) = completed_cycle {
                println!("📈 Generating report for completed cycle...");
                let filename = format!("monitoring_report_{}.png", 
                    cycle_data.start_time.format("%Y%m%d_%H%M%S"));
                let output_path = output_dir_clone.join(filename);

                match chart_generator_clone.generate_chart(&cycle_data, &output_path) {
                    Ok(_) => println!("✅ Generated report: {} to {} ({} data points)",
                        cycle_data.start_time.format("%H:%M:%S"),
                        cycle_data.end_time.format("%H:%M:%S"),
                        cycle_data.metrics.len()),
                    Err(e) => eprintln!("❌ Failed to generate chart: {}", e),
                }
            }
        }
        
        println!("🛑 Monitoring task stopped.");
        Ok(())
    });

    // Handle user input (with timeout to allow graceful shutdown)
    let running_clone = running.clone();
    let data_manager_clone = data_manager.clone();
    let chart_generator_clone = chart_generator.clone();
    let output_dir_clone = output_dir.clone();

    let input_task: JoinHandle<Result<(), Box<dyn std::error::Error>>> = tokio::spawn(async move {
        use std::io::{self, BufRead};
        use tokio::time::{timeout, Duration as TokioDuration};
        
        println!("💬 Input handler started. Type 'exit' to stop monitoring.");
        
        let stdin = io::stdin();
        let mut lines = stdin.lock().lines();
        
        while running_clone.load(Ordering::SeqCst) {
            // Use timeout to periodically check if we should stop
            match timeout(TokioDuration::from_millis(100), lines.next()).await {
                Ok(Some(Ok(input))) => {
                    if input.trim().eq_ignore_ascii_case("exit") {
                        println!("🚪 Exit command received. Stopping monitoring...");
                        running_clone.store(false, Ordering::SeqCst);
                        break;
                    }
                }
                Ok(Some(Err(e))) => {
                    eprintln!("❌ Input error: {}", e);
                    break;
                }
                Ok(None) => {
                    // EOF reached
                    break;
                }
                Err(_) => {
                    // Timeout - check if we should continue
                    continue;
                }
            }
        }
        
        println!("🛑 Input handler stopped.");
        Ok(())
    });

    // Wait for tasks to complete
    println!("⏳ Waiting for tasks to complete...");
    
    let monitoring_result = monitoring_task.await;
    let input_result = input_task.await;
    
    // Handle results
    match (monitoring_result, input_result) {
        (Ok(_), Ok(_)) => {
            println!("✅ All tasks completed successfully.");
        }
        (Err(e), _) => {
            eprintln!("❌ Monitoring task failed: {}", e);
        }
        (_, Err(e)) => {
            eprintln!("❌ Input task failed: {}", e);
        }
    }

    // Generate final report with remaining data
    println!("📋 Generating final report with remaining data...");
    let final_data = {
        let mut manager = data_manager.lock().unwrap();
        manager.force_complete_cycle()
    };

    if let Some(cycle_data) = final_data {
        if !cycle_data.metrics.is_empty() {
            println!("📊 Found {} data points in current cycle, generating final report...", 
                cycle_data.metrics.len());
            
            let filename = format!("monitoring_report_{}_final.png", 
                cycle_data.start_time.format("%Y%m%d_%H%M%S"));
            let output_path = output_dir.join(filename);

            match chart_generator.generate_chart(&cycle_data, &output_path) {
                Ok(_) => {
                    println!("✅ Final report saved successfully!");
                    println!("📁 File: {}", output_path.display());
                }
                Err(e) => {
                    eprintln!("❌ Failed to save final chart: {}", e);
                }
            }
        } else {
            println!("ℹ️  No data in current cycle to save.");
        }
    } else {
        println!("ℹ️  No current cycle data to save.");
    }

    println!("🎉 System Monitor stopped gracefully.");
    println!("📁 Reports saved in: {}", output_dir.display());
    Ok(())
}