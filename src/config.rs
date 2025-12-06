// 监控配置参数

pub struct MonitorConfig {
    pub interval_secs: u64,
    pub cycle_minutes: i64,
    pub mode_name: &'static str,
}

impl MonitorConfig {
    pub fn normal() -> Self {
        Self {
            interval_secs: 5,     // 5秒（修改为5秒间隔）
            cycle_minutes: 120,   // 2小时
            mode_name: "Normal Mode (5s intervals)",
        }
    }

    pub fn fast() -> Self {
        Self {
            interval_secs: 1,     // 1秒
            cycle_minutes: 5,     // 5分钟
            mode_name: "Fast Mode",
        }
    }

    pub fn test() -> Self {
        Self {
            interval_secs: 10,    // 10秒
            cycle_minutes: 2,     // 2分钟
            mode_name: "Test Mode",
        }
    }

    pub fn simple_test() -> Self {
        Self {
            interval_secs: 1,     // 1秒
            cycle_minutes: 1,     // 1分钟
            mode_name: "Simple Test Mode",
        }
    }
}