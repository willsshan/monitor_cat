use crate::system_info::SystemMetrics;
use chrono::{DateTime, Local, Duration};
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitoringData {
    pub start_time: DateTime<Local>,
    pub end_time: DateTime<Local>,
    pub metrics: Vec<SystemMetrics>,
}

pub struct DataManager {
    current_cycle_data: Vec<SystemMetrics>,
    cycle_start_time: DateTime<Local>,
    max_cycle_minutes: i64,
}

impl DataManager {
    pub fn new(cycle_minutes: i64) -> Self {
        Self {
            current_cycle_data: Vec::new(),
            cycle_start_time: Local::now(),
            max_cycle_minutes: cycle_minutes,
        }
    }

    pub fn add_metric(&mut self, metric: SystemMetrics) -> Option<MonitoringData> {
        self.current_cycle_data.push(metric);
        
        let current_time = Local::now();
        let cycle_duration = current_time - self.cycle_start_time;
        
        // Check if cycle is complete (2 hours)
        if cycle_duration >= Duration::minutes(self.max_cycle_minutes) {
            self.complete_cycle()
        } else {
            None
        }
    }

    fn complete_cycle(&mut self) -> Option<MonitoringData> {
        if self.current_cycle_data.is_empty() {
            return None;
        }

        let start_time = self.cycle_start_time;
        let end_time = Local::now();
        
        let data = MonitoringData {
            start_time,
            end_time,
            metrics: self.current_cycle_data.clone(),
        };

        // Reset for new cycle
        self.current_cycle_data.clear();
        self.cycle_start_time = Local::now();

        Some(data)
    }

    pub fn force_complete_cycle(&mut self) -> Option<MonitoringData> {
        self.complete_cycle()
    }
}