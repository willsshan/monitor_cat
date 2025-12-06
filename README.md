# System Monitor Tool

一个用Rust编写的Linux系统监控工具，可以实时监控CPU、内存和磁盘IO使用情况，并生成可视化图表报告。

## 功能特性

- **多种监控模式**: 支持正常、高速、测试等多种采样频率
- **可配置采样间隔**: 从1秒到60秒可调整
- **多维度监控**: 
  - CPU每个核心的利用率
  - 内存使用率
  - 磁盘IO使用率
- **图表生成**: 自动生成PNG格式的监控报告，支持时间序列显示
- **时间序列**: X轴为时间（支持秒级精度），Y轴为使用率百分比
- **彩色标识**: 不同颜色标识不同指标，包含完整图例
- **安全退出**: 支持输入"exit"命令或Ctrl+C安全退出，自动保存当前周期数据

## 安装和运行

### 前提要求
- Linux操作系统
- Rust工具链 (cargo)

### 编译
```bash
cargo build --release
```

### 运行模式

#### 🚀 快速启动（推荐）
使用交互式启动脚本：
```bash
./start_monitor.sh
```

#### 📊 监控模式详解

| 模式 | 命令 | 采样间隔 | 报告周期 | 用途 |
|------|------|----------|----------|------|
| **正常模式** | `cargo run --release --bin monitor_cat` | **5秒** | 2小时 | **推荐** - 平衡精度和系统负载 |
| **高速模式** | `cargo run --release --bin fast_monitor` | 1秒 | 5分钟 | 详细性能分析 |
| **测试模式** | `cargo run --release --bin test_monitor` | 10秒 | 2分钟 | 功能验证测试 |
| **简单测试** | `cargo run --release --bin simple_test` | 1秒 | 30秒 | 快速图表验证 |

### 详细使用说明

#### 1. 正常监控模式（推荐）⭐
**默认模式，推荐日常使用** - 平衡了监控精度和系统负载：
```bash
cargo run --release --bin monitor_cat
```
- 采样间隔：**5秒**（已更新！）
- 报告周期：2小时
- 输出目录：`monitoring_reports/`
- 特点：既能捕捉系统变化，又不会对系统造成明显负载

#### 2. 高速监控模式
适合详细性能分析，可捕捉短时间内的系统变化：
```bash
cargo run --release --bin fast_monitor
```
- 采样间隔：1秒
- 报告周期：5分钟
- 输出目录：`fast_monitoring_reports/`
- ⚠️ 注意：可能增加轻微系统负载

#### 3. 测试模式
适合功能验证和测试：
```bash
cargo run --release --bin test_monitor
```
- 采样间隔：10秒
- 测试时长：2分钟
- 输出目录：`test_reports/`

#### 4. 简单测试
快速验证图表生成功能：
```bash
cargo run --release --bin simple_test
```
- 采样间隔：1秒
- 测试时长：30秒
- 输出目录：`simple_test_reports/`

## 使用方法

1. **选择模式**: 根据监控需求选择合适的模式
2. **启动监控**: 运行相应的命令或启动脚本
3. **查看状态**: 控制台会显示每次数据采集的状态和时间戳
4. **生成报告**: 按设定周期自动生成监控报告
5. **安全退出**: 
   - 输入 `exit` 命令
   - 或按 `Ctrl+C`

## 输出文件

监控报告保存在不同的目录下，避免混淆：

| 模式 | 输出目录 | 文件命名 |
|------|----------|----------|
| 正常模式 | `monitoring_reports/` | `monitoring_report_YYYYMMDD_HHMMSS.png` |
| 高速模式 | `fast_monitoring_reports/` | `fast_monitoring_report_YYYYMMDD_HHMMSS.png` |
| 测试模式 | `test_reports/` | `test_report_YYYYMMDD_HHMMSS.png` |
| 简单测试 | `simple_test_reports/` | `simple_test_1sec_YYYYMMDD_HHMMSS.png` |

## 图表说明

生成的图表包含：
- **X轴**: 时间（格式：HH:MM:SS）- 支持秒级精度
- **Y轴**: 使用率百分比（0-100%）
- **CPU核心**: 不同颜色的线条表示每个CPU核心的使用率
- **内存使用率**: 黑色粗线表示整体内存使用率
- **磁盘IO**: 不同颜色表示不同磁盘的使用率

### 🕐 时间轴特性
✅ **秒级精度**: 支持1秒采样的高分辨率时间序列
✅ **动态格式化**: 根据时间跨度自动调整显示格式
✅ **唯一时间戳**: 每个数据点都有独立的时间标签

## 技术实现

- **系统信息采集**: 使用 `sysinfo` crate
- **图表生成**: 使用 `plotters` crate
- **异步处理**: 使用 `tokio` runtime
- **时间处理**: 使用 `chrono` crate
- **数据序列化**: 使用 `serde` crate

## 项目结构

```
src/
├── main.rs              # 主程序入口（正常模式 - 5秒间隔）
├── fast_monitor.rs      # 高速监控模式（1秒间隔）
├── test.rs              # 标准测试模式（10秒间隔）
├── simple_test.rs       # 简单测试模式（1秒间隔，30秒演示）
├── system_info.rs       # 系统信息采集模块
├── data_manager.rs      # 数据管理模块
├── chart_generator.rs   # 图表生成模块
├── config.rs            # 配置管理模块
├── debug_time.rs        # 时间戳调试工具
├── debug_chart.rs       # 图表调试工具
└── investigate_chart.rs # 图表调查工具
```

## 注意事项

- ✅ **5秒正常模式**: 已更新为5秒间隔，提供更好的监控精度
- ⚡ **高速模式**: 1秒间隔适合短时间详细监控，不建议长时间运行
- 💾 **磁盘空间**: 每个图表文件约150-250KB
- 🔒 **权限要求**: 需要读取系统信息的权限
- ⏰ **系统负载**: 5秒模式对系统影响很小，适合长期运行

## 更新日志

- **✅ 正常模式优化**: 采样间隔从60秒调整为**5秒**，提供更好的监控精度
- **⏱️ 动态时间格式**: 根据时间跨度自动选择显示精度
- **🔧 配置管理**: 新增集中式配置管理，便于调整参数
- **🚀 启动脚本**: 新增交互式启动脚本，简化模式选择