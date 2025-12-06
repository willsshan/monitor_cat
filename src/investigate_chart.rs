mod system_info;
mod data_manager;
mod chart_generator;

use data_manager::MonitoringData;
use plotters::prelude::*;
use chrono::{DateTime, Local, Timelike};
use std::path::PathBuf;
use crate::chart_generator::ChartGenerator;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Investigating Chart X-axis Time Display Issue");

    // Create synthetic test data with known time intervals
    let start_time = Local::now();
    let mut metrics = Vec::new();
    
    // Create 20 data points, 3 seconds apart
    for i in 0..20 {
        let timestamp = start_time + chrono::Duration::seconds(i * 3);
        println!("Synthetic data point {}: {}", i, timestamp.format("%H:%M:%S"));
        
        metrics.push(crate::system_info::SystemMetrics {
            timestamp,
            cpu_usage_per_core: vec![(i as f32) * 5.0, (i as f32) * 3.0, (i as f32) * 2.0], // 3 cores
            memory_usage_percent: 50.0 + (i as f32) * 2.0,
            disk_io_usage: vec![
                crate::system_info::DiskIoMetrics {
                    name: "sda1".to_string(),
                    io_utilization_percent: (i as f32) * 1.5,
                },
                crate::system_info::DiskIoMetrics {
                    name: "sdb1".to_string(),
                    io_utilization_percent: (i as f32) * 1.0,
                },
            ],
        });
    }

    let test_data = MonitoringData {
        start_time,
        end_time: start_time + chrono::Duration::seconds(19 * 3),
        metrics,
    };

    println!("\n=== Test Data Summary ===");
    println!("Start time: {}", test_data.start_time.format("%H:%M:%S"));
    println!("End time: {}", test_data.end_time.format("%H:%M:%S"));
    println!("Time span: {:?}", test_data.end_time - test_data.start_time);
    println!("Number of points: {}", test_data.metrics.len());
    println!("Interval: 3 seconds between points");

    // Create a detailed chart with full debugging
    let root = BitMapBackend::new("investigate_chart_reports/investigation.png", (1200, 800))
        .into_drawing_area();
    root.fill(&WHITE)?;

    let mut chart = ChartBuilder::on(&root)
        .caption("Time Axis Investigation", ("sans-serif", 40))
        .margin(20)
        .x_label_area_size(80)
        .y_label_area_size(80)
        .build_cartesian_2d(
            test_data.start_time..test_data.end_time,
            0f32..100f32
        )?;

    // Configure X axis with detailed debugging
    println!("\n=== Chart Configuration ===");
    println!("X-axis range: {} to {}", 
        test_data.start_time.format("%H:%M:%S"),
        test_data.end_time.format("%H:%M:%S")
    );
    println!("Time format: %H:%M:%S (showing seconds)");
    println!("Number of X labels: 15");

    chart.configure_mesh()
        .x_desc("Time (HH:MM:SS)")
        .y_desc("Usage %")
        .x_label_formatter(&|x| x.format("%H:%M:%S").to_string())
        .x_labels(15) // More labels for better visibility
        .draw()?;

    // Add a simple test line with time-based data
    let test_data_line: Vec<(DateTime<Local>, f32)> = test_data.metrics.iter()
        .map(|m| (m.timestamp, 30.0 + (m.timestamp.second() as f32)))
        .collect();

    chart.draw_series(LineSeries::new(
        test_data_line,
        ShapeStyle::from(&RED).stroke_width(3)
    ))?
    .label("Test Line")
    .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 10, y)], ShapeStyle::from(&RED)));

    // Add some markers at specific time points
    use plotters::element::Circle;
    for (i, metric) in test_data.metrics.iter().step_by(5).enumerate() {
        chart.draw_series(std::iter::once(
            Circle::new((metric.timestamp, 50.0), 5, BLUE.filled())
        ))?
        .label(format!("Marker {}", i + 1))
        .legend(move |(x, y)| PathElement::new(vec![(x, y), (x + 10, y)], ShapeStyle::from(&BLUE)));
    }

    chart.configure_series_labels()
        .background_style(&WHITE.mix(0.8))
        .border_style(&BLACK)
        .draw()?;

    root.present()?;
    
    println!("\n=== Investigation Complete ===");
    println!("Chart saved to: investigate_chart_reports/investigation.png");
    println!("File size: {} bytes", std::fs::metadata("investigate_chart_reports/investigation.png")?.len());
    
    // Now test with the actual chart generator
    println!("\n=== Testing with ChartGenerator ===");
    let chart_generator = ChartGenerator::new(1920, 1080);  // 提高分辨率到Full HD
    let output_path = PathBuf::from("investigate_chart_reports/chart_generator_test.png");
    
    match chart_generator.generate_chart(&test_data, &output_path) {
        Ok(_) => {
            println!("ChartGenerator test successful!");
            println!("Output: {}", output_path.display());
        }
        Err(e) => println!("ChartGenerator failed: {}", e),
    }

    Ok(())
}