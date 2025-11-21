// Task: Real-World Log Analysis with Iterators
//
// This task demonstrates:
// - Parsing and filtering complex structured data using iterators
// - Using filter_map() for safe data transformation
// - Combining multiple filter stages for complex queries
// - Using fold() for efficient aggregation and statistics calculation
// - Working with HashMap operations through iterator methods
// - Sorting and selecting top-N results with take()
// - Grouping and counting with iterative reduction
// - Building statistics from raw data through functional pipelines
//
// Key Learning: Iterators provide the foundation for clean, efficient log processing and analytics, transforming raw data into insights through composable functional transformations.

use chrono::{DateTime, Utc};
use std::fmt::Write as _;
use std::{
    collections::{HashMap, HashSet},
    error::Error,
}; // for writeln!

struct LogsFilter {
    min_timestamp_string: Option<String>,
    max_timestamp_string: Option<String>,
    min_status: Option<u16>,
    max_status: Option<u16>,
    max_response_time: Option<u64>,
}

fn main() {
    let raw_logs = sample_log_data();
    let filter = LogsFilter {
        min_timestamp_string: Some("2024-01-15T10:30:10Z".to_string()),
        max_timestamp_string: Some("2024-01-15T10:30:40Z".to_string()),
        min_status: Some(200),
        max_status: Some(499),
        max_response_time: Some(100),
    };
    analyze_logs(raw_logs, Some(filter));
}

fn analyze_logs(raw_logs: Vec<&str>, filter: Option<LogsFilter>) {
    let mut pasrsed_logs = parse_logs(raw_logs);
    if filter.is_some() {
        pasrsed_logs = filter_logs(
            &pasrsed_logs,
            filter.as_ref().unwrap().min_timestamp_string.clone(),
            filter.as_ref().unwrap().max_timestamp_string.clone(),
            filter.as_ref().unwrap().min_status,
            filter.as_ref().unwrap().max_status,
            filter.as_ref().unwrap().max_response_time,
        );
    };
    let stats = calculate_stats(&pasrsed_logs);
    let report = generate_report(&stats, &pasrsed_logs);
    println!("report : \n{}", report);
}

#[derive(Debug, Clone)]
struct RawLogLine {
    timestamp: String,
    ip_address: String,
    request_method: String,
    endpoint: String,
    status_code: u16,
    response_time_ms: u64,
}

#[derive(Debug)]
struct LogStats {
    total_requests: usize,
    successful_requests: usize, // status 200-299
    failed_requests: usize,     // status 400+
    average_response_time: f64,
    slowest_endpoint: (String, u64),
    most_active_ip: (String, usize),
    endpoint_hit_count: HashMap<String, usize>,
}

fn calculate_stats(logs: &[RawLogLine]) -> LogStats {
    let total_requests = logs.len();
    let successful_requests = logs
        .iter()
        .filter(|l| l.status_code >= 200 && l.status_code <= 299)
        .count();
    let failed_requests = logs.iter().filter(|l| l.status_code >= 400).count();
    let average_response_time =
        logs.iter().map(|l| l.response_time_ms).sum::<u64>() as f64 / total_requests as f64;
    let first = logs.first().unwrap();
    let slowest_endpoint = logs
        .iter()
        .filter(|l| l.status_code >= 200 && l.status_code <= 299)
        .fold((&first.endpoint, first.response_time_ms), |acc, log| {
            if log.response_time_ms < acc.1 {
                return (&log.endpoint, log.response_time_ms);
            }
            acc
        });
    let most_active_ip = logs
        .iter()
        .fold(HashMap::<String, usize>::new(), |mut acc, log| {
            *acc.entry(log.ip_address.to_string()).or_insert(0) += 1;
            acc
        })
        .into_iter()
        .max_by_key(|k| k.1)
        .unwrap();
    let endpoint_hit_count = logs
        .iter()
        .fold(HashMap::<String, usize>::new(), |mut acc, log| {
            *acc.entry(log.endpoint.clone()).or_insert(0) += 1;
            acc
        });
    LogStats {
        total_requests,
        successful_requests,
        failed_requests,
        average_response_time,
        slowest_endpoint: (slowest_endpoint.0.to_string(), slowest_endpoint.1),
        most_active_ip,
        endpoint_hit_count,
    }
}

fn filter_logs(
    logs: &[RawLogLine],
    min_timestamp_string: Option<String>,
    max_timestamp_string: Option<String>,
    min_status: Option<u16>,
    max_status: Option<u16>,
    max_response_time: Option<u64>,
) -> Vec<RawLogLine> {
    let dt_min =
        DateTime::parse_from_rfc3339(&min_timestamp_string.clone().unwrap_or_default()).unwrap();
    let dt_max =
        DateTime::parse_from_rfc3339(&max_timestamp_string.clone().unwrap_or_default()).unwrap();
    let utc_dt_min = dt_min.with_timezone(&Utc).timestamp();
    let utc_dt_max = dt_max.with_timezone(&Utc).timestamp();

    logs.iter()
        .filter(|log| {
            let dt = DateTime::parse_from_rfc3339(&&log.timestamp).unwrap();
            let dt_utc = dt.with_timezone(&Utc).timestamp();
            let mut to_return = true;
            if min_timestamp_string.is_some() && dt_utc < utc_dt_min {
                to_return = false;
            }
            if max_timestamp_string.is_some() && dt_utc > utc_dt_max {
                to_return = false
            }
            to_return
        })
        .filter(|log| {
            let mut to_return = true;
            if min_status.is_some() && log.status_code < min_status.unwrap() {
                to_return = false;
            }
            if max_status.is_some() && log.status_code > max_status.unwrap() {
                to_return = false
            }
            to_return
        })
        .filter(|log| {
            if max_response_time.is_some() && log.response_time_ms > max_response_time.unwrap() {
                return false;
            }
            true
        })
        .cloned()
        .collect()
}

fn generate_report(stats: &LogStats, logs: &[RawLogLine]) -> String {
    let mut out = String::new();

    // Header
    writeln!(&mut out, "  === Log Analysis Report ===\n").unwrap();

    // Totals
    writeln!(&mut out, "  Total Requests: {}", stats.total_requests).unwrap();
    writeln!(
        &mut out,
        "  Successful (2xx): {}",
        stats.successful_requests
    )
    .unwrap();
    writeln!(&mut out, "  Failed (4xx/5xx): {}\n", stats.failed_requests).unwrap();

    // Timing + top stats
    writeln!(
        &mut out,
        "  Average Response Time: {:.1}ms",
        stats.average_response_time
    )
    .unwrap();
    writeln!(
        &mut out,
        "  Slowest Endpoint: {} ({}ms)",
        stats.slowest_endpoint.0, stats.slowest_endpoint.1
    )
    .unwrap();
    writeln!(
        &mut out,
        "  Most Active IP: {} ({} requests)\n",
        stats.most_active_ip.0, stats.most_active_ip.1
    )
    .unwrap();

    // Endpoint hit counts (sorted by count desc, then name asc)
    writeln!(&mut out, "  Endpoint Hit Count:").unwrap();
    let mut endpoints: Vec<(&String, &usize)> = stats.endpoint_hit_count.iter().collect();
    endpoints.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
    for (ep, count) in endpoints {
        writeln!(&mut out, "    {}: {}", ep, count).unwrap();
    }
    writeln!(&mut out).unwrap(); // blank line after the section

    // Unique IPs (you already have this helper)
    let ips = get_unique_ips_sorted(logs);
    writeln!(&mut out, "  Unique IPs: {}", ips.join(", ")).unwrap();

    out
}

fn group_by_endpoint(logs: &[RawLogLine]) -> HashMap<String, Vec<RawLogLine>> {
    logs.iter().fold(HashMap::new(), |mut acc, log| {
        acc.entry(log.endpoint.to_string())
            .or_insert(Vec::new())
            .push(log.clone());
        acc
    })
}

fn get_unique_ips_sorted(logs: &[RawLogLine]) -> Vec<String> {
    let mut ips: Vec<String> = logs
        .iter()
        .map(|log| log.ip_address.clone())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();

    // Sort numerically by each IPv4 segment
    ips.sort_by(|a, b| {
        let pa: Vec<u32> = a.split('.').map(|s| s.parse().unwrap_or(0)).collect();
        let pb: Vec<u32> = b.split('.').map(|s| s.parse().unwrap_or(0)).collect();
        pa.cmp(&pb)
    });

    ips
}

fn parse_logs(raw: Vec<&str>) -> Vec<RawLogLine> {
    raw.iter()
        .filter_map(|l| {
            let mut itr = l.split_whitespace();
            if itr.clone().count() == 6 {
                return Some(RawLogLine {
                    timestamp: itr.next()?.to_string(),
                    ip_address: itr.next()?.to_string(),
                    request_method: itr.next()?.to_string(),
                    endpoint: itr.next()?.to_string(),
                    status_code: itr.next()?.parse().unwrap(),
                    response_time_ms: itr.next()?.parse().unwrap(),
                });
            }
            None
        })
        .collect::<Vec<_>>()
}

fn sample_log_data() -> Vec<&'static str> {
    vec![
        "2024-01-15T10:30:00Z 192.168.1.1 GET /api/users 200 45",
        "2024-01-15T10:30:05Z 192.168.1.2 POST /api/login 200 120",
        "2024-01-15T10:30:10Z 192.168.1.1 GET /api/posts 200 30",
        "2024-01-15T10:30:15Z 192.168.1.3 GET /api/users 404 15",
        "2024-01-15T10:30:20Z 192.168.1.2 GET /api/profile 500 250",
        "2024-01-15T10:30:25Z 192.168.1.1 POST /api/comments 201 80",
        "2024-01-15T10:30:30Z 192.168.1.4 GET /api/users 200 40",
        "2024-01-15T10:30:35Z 192.168.1.1 DELETE /api/posts 204 60",
        "2024-01-15T10:30:40Z 192.168.1.2 GET /api/users 200 35",
        "2024-01-15T10:30:45Z 192.168.1.3 GET /api/login 401 10",
    ]
}
