use crate::data_manager::MonitoringData;
use plotters::prelude::*;
use chrono::{DateTime, Local};
use std::path::Path;
use plotters::style::RGBColor;

pub struct ChartGenerator {
    width: u32,
    height: u32,
}

impl ChartGenerator {
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    pub fn generate_chart(&self, data: &MonitoringData, output_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
        let root = BitMapBackend::new(output_path, (self.width, self.height)).into_drawing_area();
        root.fill(&WHITE)?;

        // Calculate time span to determine appropriate time format
        let time_span = data.end_time - data.start_time;
        let time_format = if time_span.num_seconds() < 60 {
            "%H:%M:%S"  // Show seconds for sub-minute spans
        } else if time_span.num_minutes() < 60 {
            "%H:%M"    // Show minutes for sub-hour spans
        } else {
            "%H:%M"    // Show hours for longer spans
        };

        let mut chart = ChartBuilder::on(&root)
            .caption("System Monitoring Report", ("sans-serif", 40))
            .margin(20)
            .x_label_area_size(60)
            .y_label_area_size(80)
            .right_y_label_area_size(60)
            .build_cartesian_2d(
                data.start_time..data.end_time,
                0f32..100f32
            )?;

        // Configure X axis (time) with dynamic formatting
        chart.configure_mesh()
            .x_desc("Time")
            .y_desc("Usage %")
            .x_label_formatter(&|x| x.format(time_format).to_string())
            .x_labels(15) // 增加标签数量，提高时间轴精度
            .y_labels(10) // 增加Y轴标签数量
            .label_style(("sans-serif", 14))  // 增大标签字体
            .axis_desc_style(("sans-serif", 16))  // 增大轴描述字体
            .draw()?;

        // CPU usage per core - 使用柔和优雅的颜色方案
        let cpu_colors = vec![
            &RGBColor(255, 100, 100),   // 柔和的红色
            &RGBColor(100, 200, 100),   // 柔和的绿色
            &RGBColor(100, 150, 255),   // 柔和的蓝色
            &RGBColor(255, 200, 100),   // 柔和的橙色
            &RGBColor(200, 100, 200),   // 柔和的紫色
            &RGBColor(100, 200, 200),   // 柔和的蓝绿色
        ];

        // 获取CPU核心数量
        let num_cores = data.metrics.first()
            .map(|m| m.cpu_usage_per_core.len())
            .unwrap_or(0);

        // 为每个CPU核心绘制平滑的线条
        for core_idx in 0..num_cores {
            let mut cpu_data: Vec<(DateTime<Local>, f32)> = data.metrics.iter()
                .map(|m| (m.timestamp, m.cpu_usage_per_core[core_idx]))
                .collect();

            // 简单的数据平滑处理 - 移动平均
            if cpu_data.len() > 3 {
                let smoothed_data = cpu_data.clone();
                for i in 1..cpu_data.len()-1 {
                    cpu_data[i].1 = (smoothed_data[i-1].1 + smoothed_data[i].1 * 2.0 + smoothed_data[i+1].1) / 4.0;
                }
            }

            let color = cpu_colors[core_idx % cpu_colors.len()];
            chart.draw_series(LineSeries::new(
                cpu_data,
                ShapeStyle::from(color).stroke_width(1)  // 精致的线条粗细
            ))?
            .label(format!("CPU Core {}", core_idx))
            .legend(move |(x, y)| PathElement::new(vec![(x, y), (x + 10, y)], ShapeStyle::from(color).clone()));
        }
        let num_cores = data.metrics.first()
            .map(|m| m.cpu_usage_per_core.len())
            .unwrap_or(0);



        // Memory usage - 应用平滑处理
        let mut memory_data: Vec<(DateTime<Local>, f32)> = data.metrics.iter()
            .map(|m| (m.timestamp, m.memory_usage_percent))
            .collect();

        // 内存数据平滑处理
        if memory_data.len() > 3 {
            let smoothed_memory = memory_data.clone();
            for i in 1..memory_data.len()-1 {
                memory_data[i].1 = (smoothed_memory[i-1].1 + smoothed_memory[i].1 * 2.0 + smoothed_memory[i+1].1) / 4.0;
            }
        }

        chart.draw_series(LineSeries::new(
            memory_data,
            ShapeStyle::from(&BLACK).stroke_width(2)  // 内存线条稍粗以突出重要性
        ))?
        .label("Memory Usage")
        .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 10, y)], ShapeStyle::from(&BLACK)));

        // Disk IO usage - 应用平滑处理
        if let Some(first_metric) = data.metrics.first() {
            for (disk_idx, disk) in first_metric.disk_io_usage.iter().enumerate() {
                let mut disk_data: Vec<(DateTime<Local>, f32)> = data.metrics.iter()
                    .map(|m| (m.timestamp, m.disk_io_usage[disk_idx].io_utilization_percent))
                    .collect();

                // 磁盘IO数据平滑处理
                if disk_data.len() > 3 {
                    let smoothed_disk = disk_data.clone();
                    for i in 1..disk_data.len()-1 {
                        disk_data[i].1 = (smoothed_disk[i-1].1 + smoothed_disk[i].1 * 2.0 + smoothed_disk[i+1].1) / 4.0;
                    }
                }

                let disk_color = match disk_idx {
                    0 => RGBColor(255, 180, 100), // 柔和的橙色
                    1 => RGBColor(180, 100, 180), // 柔和的紫色
                    2 => RGBColor(100, 180, 180), // 柔和的蓝绿色
                    _ => RGBColor(150, 150, 150), // 柔和的灰色
                };

                chart.draw_series(LineSeries::new(
                    disk_data,
                    ShapeStyle::from(&disk_color).stroke_width(1)  // 磁盘IO线条精致化
                ))?
                .label(format!("Disk: {}", disk.name))
                .legend(move |(x, y)| PathElement::new(vec![(x, y), (x + 10, y)], ShapeStyle::from(&disk_color).clone()));
            }
        }

        chart.configure_series_labels()
            .background_style(&WHITE.mix(0.9))
            .border_style(&BLACK)
            .label_font(("sans-serif", 14))  // 增大图例字体
            .position(SeriesLabelPosition::UpperRight)  // 固定图例位置
            .draw()?;

        root.present()?;
        println!("Chart saved to: {}", output_path.display());
        
        Ok(())
    }
}