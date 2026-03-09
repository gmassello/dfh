use dfh::config::OutputFormat;
use dfh::output::{render_output, render_table};

#[test]
fn render_table_with_headers_and_rows() {
    let headers = &["Name", "Status"];
    let rows = &[
        vec!["Run 1".to_string(), "COMPLETED".to_string()],
        vec!["Run 2".to_string(), "RUNNING".to_string()],
    ];
    let output = render_table(headers, rows);
    assert!(output.contains("Name"));
    assert!(output.contains("Status"));
    assert!(output.contains("Run 1"));
    assert!(output.contains("COMPLETED"));
    assert!(output.contains("Run 2"));
    assert!(output.contains("RUNNING"));
}

#[test]
fn render_table_empty_rows() {
    let headers = &["Name", "ARN"];
    let rows: &[Vec<String>] = &[];
    let output = render_table(headers, rows);
    assert!(output.contains("Name"));
    assert!(output.contains("ARN"));
}

#[test]
fn render_output_table_format() {
    let headers = &["Project"];
    let rows = &[vec!["MyProject".to_string()]];
    let json_data = serde_json::json!({"project": "MyProject"});
    let result = render_output(&OutputFormat::Table, headers, rows, &json_data).unwrap();
    assert!(result.contains("MyProject"));
    assert!(!result.contains("{"));
}

#[test]
fn render_output_json_format() {
    let headers = &["Project"];
    let rows = &[vec!["MyProject".to_string()]];
    let json_data = serde_json::json!({"project": "MyProject"});
    let result = render_output(&OutputFormat::Json, headers, rows, &json_data).unwrap();
    assert!(result.contains("\"project\""));
    assert!(result.contains("\"MyProject\""));
}
