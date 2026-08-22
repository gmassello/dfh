use dfh::commands::runs::{
    JobSummary, RunSummary, format_run_detail, format_run_row, format_run_status_line,
};

#[test]
fn format_run_row_completed_passed() {
    let run = RunSummary {
        name: "Test Run 1".to_string(),
        arn: "arn:aws:devicefarm:us-west-2:123:run:abc".to_string(),
        status: "COMPLETED".to_string(),
        result: Some("PASSED".to_string()),
        total_jobs: 5,
        passed: 5,
        failed: 0,
        errored: 0,
        created: "2026-03-09T10:00:00Z".to_string(),
    };
    let row = format_run_row(&run);
    assert_eq!(row[0], "Test Run 1");
    assert_eq!(row[1], "COMPLETED");
    assert_eq!(row[2], "PASSED");
    assert!(row[3].contains("5"));
}

#[test]
fn format_run_row_running_no_result() {
    let run = RunSummary {
        name: "Test Run 2".to_string(),
        arn: "arn:aws:devicefarm:us-west-2:123:run:def".to_string(),
        status: "RUNNING".to_string(),
        result: None,
        total_jobs: 3,
        passed: 1,
        failed: 0,
        errored: 0,
        created: "2026-03-09T11:00:00Z".to_string(),
    };
    let row = format_run_row(&run);
    assert_eq!(row[1], "RUNNING");
    assert_eq!(row[2], "-");
}

#[test]
fn format_run_row_with_failures() {
    let run = RunSummary {
        name: "Failing Run".to_string(),
        arn: "arn:aws:devicefarm:us-west-2:123:run:ghi".to_string(),
        status: "COMPLETED".to_string(),
        result: Some("FAILED".to_string()),
        total_jobs: 4,
        passed: 2,
        failed: 1,
        errored: 1,
        created: "2026-03-09T12:00:00Z".to_string(),
    };
    let row = format_run_row(&run);
    assert_eq!(row[2], "FAILED");
    assert!(row[3].contains("2"));
}

#[test]
fn format_run_detail_shows_jobs() {
    let jobs = vec![
        JobSummary {
            device_name: "Google Pixel 7".to_string(),
            status: "COMPLETED".to_string(),
            result: Some("PASSED".to_string()),
            passed: 10,
            failed: 0,
            errored: 0,
        },
        JobSummary {
            device_name: "Samsung Galaxy S23".to_string(),
            status: "COMPLETED".to_string(),
            result: Some("FAILED".to_string()),
            passed: 8,
            failed: 2,
            errored: 0,
        },
    ];
    let (headers, rows) = format_run_detail(&jobs);
    assert_eq!(headers[0], "Device");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0][0], "Google Pixel 7");
    assert_eq!(rows[1][0], "Samsung Galaxy S23");
    assert!(rows[1][4].contains("2")); // failed column is index 4
}

#[test]
fn format_run_status_line_running() {
    let line = format_run_status_line("RUNNING", None, 5, 2, 0, 0);
    assert!(line.contains("RUNNING"));
    assert!(line.contains("2/5"));
}

#[test]
fn format_run_status_line_completed() {
    let line = format_run_status_line("COMPLETED", Some("PASSED"), 5, 5, 0, 0);
    assert!(line.contains("COMPLETED"));
    assert!(line.contains("PASSED"));
}

#[test]
fn format_run_status_line_completed_with_failures() {
    let line = format_run_status_line("COMPLETED", Some("FAILED"), 5, 3, 2, 0);
    assert!(line.contains("FAILED"));
    assert!(line.contains("2"));
}
