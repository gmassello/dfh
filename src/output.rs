use comfy_table::{ContentArrangement, Table};
use serde::Serialize;

use crate::config::OutputFormat;

#[must_use] 
pub fn render_table(headers: &[&str], rows: &[Vec<String>]) -> String {
    let mut table = Table::new();
    table.set_content_arrangement(ContentArrangement::Dynamic);
    table.set_header(headers);
    for row in rows {
        table.add_row(row);
    }
    table.to_string()
}

pub fn render_output<T: Serialize>(
    format: &OutputFormat,
    headers: &[&str],
    rows: &[Vec<String>],
    json_data: &T,
) -> anyhow::Result<String> {
    match format {
        OutputFormat::Table => Ok(render_table(headers, rows)),
        OutputFormat::Json => serde_json::to_string_pretty(json_data)
            .map_err(|e| anyhow::anyhow!("JSON serialization failed: {e}")),
    }
}
