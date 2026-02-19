use std::fs;

/// Function to get CPU usage from `/proc/stat`
pub fn get_cpu_usage() -> String {
    // Read the contents of `/proc/stat` to get CPU info
    let cpu_info = fs::read_to_string("/proc/stat").unwrap_or_default();
    
    // Extract CPU usage data from the first line
    // This assumes that the first line contains the CPU stats
    let cpu_stats = cpu_info.split_whitespace().collect::<Vec<&str>>();
    if cpu_stats.len() > 1 {
        // Return the second item (this will typically be the total time spent by the CPU)
        // Modify this as per the required metric for CPU usage
        cpu_stats[1].to_string()
    } else {
        "0".to_string() // In case we can't find any data, return "0"
    }
}

/// Function to get memory usage from `/proc/meminfo`
pub fn get_memory_usage() -> String {
    // Read the contents of `/proc/meminfo` to get memory info
    let memory_info = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    
    // Find the lines that contain the total and available memory
    let total = memory_info.lines()
        .find(|line| line.starts_with("MemTotal"))
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("0");

    let available = memory_info.lines()
        .find(|line| line.starts_with("MemAvailable"))
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("0");

    // Format memory usage as "available / total"
    format!("{} / {}", available, total)
}

