use sysinfo::{System, Disks};
use chrono::{DateTime, Local};
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemMetrics {
    pub timestamp: DateTime<Local>,
    pub cpu_usage_per_core: Vec<f32>,
    pub memory_usage_percent: f32,
    pub disk_io_usage: Vec<DiskIoMetrics>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskIoMetrics {
    pub name: String,
    pub io_utilization_percent: f32,
}

pub struct SystemMonitor {
    system: System,
    disks: Disks,
}

impl SystemMonitor {
    pub fn new() -> Self {
        let mut system = System::new_all();
        let mut disks = Disks::new_with_refreshed_list();
        system.refresh_all();
        disks.refresh();
        Self { system, disks }
    }

    pub fn collect_metrics(&mut self) -> SystemMetrics {
        self.system.refresh_all();
        self.disks.refresh();
        
        let timestamp = Local::now();
        
        // CPU usage per core
        let cpu_usage_per_core: Vec<f32> = self.system.cpus()
            .iter()
            .map(|cpu| cpu.cpu_usage())
            .collect();
        
        // Memory usage percentage
        let total_memory = self.system.total_memory() as f32;
        let used_memory = self.system.used_memory() as f32;
        let memory_usage_percent = (used_memory / total_memory) * 100.0;
        
        // Disk usage (simplified - using disk usage as proxy for IO)
        let disk_io_usage: Vec<DiskIoMetrics> = self.disks.iter()
            .map(|disk| {
                let total_space = disk.total_space() as f32;
                let available_space = disk.available_space() as f32;
                let used_space_percent = ((total_space - available_space) / total_space) * 100.0;
                
                DiskIoMetrics {
                    name: disk.name().to_string_lossy().to_string(),
                    io_utilization_percent: used_space_percent,
                }
            })
            .collect();
        
        SystemMetrics {
            timestamp,
            cpu_usage_per_core,
            memory_usage_percent,
            disk_io_usage,
        }
    }
}