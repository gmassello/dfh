use std::time::Duration;

use anyhow::{Context, Result, bail};
use aws_sdk_devicefarm::Client;
use clap::Args;
use indicatif::{ProgressBar, ProgressStyle};

use crate::client::build_client;
use crate::config::Config;
use crate::output::{render_output, render_table};

#[derive(Args)]
pub struct ListArgs {
    /// Maximum number of results
    #[arg(long, default_value = "20")]
    pub limit: u32,

    /// Filter by status
    #[arg(long)]
    pub status: Option<String>,
}

#[derive(Args)]
pub struct GetArgs {
    /// Run ARN
    pub arn: String,
}

#[derive(Args)]
pub struct WatchArgs {
    /// Run ARN
    pub arn: String,

    /// Polling interval in seconds
    #[arg(long, default_value = "10")]
    pub interval: u64,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct RunSummary {
    pub name: String,
    pub arn: String,
    pub status: String,
    pub result: Option<String>,
    pub total_jobs: u32,
    pub passed: u32,
    pub failed: u32,
    pub errored: u32,
    pub created: String,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct JobSummary {
    pub device_name: String,
    pub status: String,
    pub result: Option<String>,
    pub passed: u32,
    pub failed: u32,
    pub errored: u32,
}

pub fn format_run_row(run: &RunSummary) -> Vec<String> {
    let result_str = run.result.as_deref().unwrap_or("-");
    let counters = format!("{}/{} passed", run.passed, run.total_jobs);
    vec![
        run.name.clone(),
        run.status.clone(),
        result_str.to_string(),
        counters,
        run.created.clone(),
    ]
}

pub fn format_run_detail(jobs: &[JobSummary]) -> (Vec<&'static str>, Vec<Vec<String>>) {
    let headers = vec!["Device", "Status", "Result", "Passed", "Failed", "Errored"];
    let rows: Vec<Vec<String>> = jobs
        .iter()
        .map(|j| {
            vec![
                j.device_name.clone(),
                j.status.clone(),
                j.result.as_deref().unwrap_or("-").to_string(),
                j.passed.to_string(),
                j.failed.to_string(),
                j.errored.to_string(),
            ]
        })
        .collect();
    (headers, rows)
}

pub fn format_run_status_line(
    status: &str,
    result: Option<&str>,
    total: u32,
    passed: u32,
    failed: u32,
    errored: u32,
) -> String {
    let result_part = match result {
        Some(r) => format!(" | Result: {r}"),
        None => String::new(),
    };
    let counters = if failed > 0 || errored > 0 {
        format!(" | {passed}/{total} passed, {failed} failed, {errored} errored")
    } else {
        format!(" | {passed}/{total} passed")
    };
    format!("Status: {status}{result_part}{counters}")
}

fn resolve_project_arn(config: &Config) -> Result<String> {
    config.default_project.clone().context(
        "No project specified. Use --project or set a default with `dfh projects set-default`",
    )
}

async fn fetch_runs(client: &Client, project_arn: &str) -> Result<Vec<RunSummary>> {
    let resp = client
        .list_runs()
        .arn(project_arn)
        .send()
        .await
        .context("Failed to list runs")?;

    let runs = resp
        .runs()
        .iter()
        .map(|r| {
            let counters = r.counters();
            RunSummary {
                name: r.name().unwrap_or("unnamed").to_string(),
                arn: r.arn().unwrap_or("").to_string(),
                status: r
                    .status()
                    .map(|s| s.as_str().to_string())
                    .unwrap_or_default(),
                result: r.result().map(|r| r.as_str().to_string()),
                total_jobs: counters
                    .map(|c| c.total())
                    .flatten()
                    .map(|v| v as u32)
                    .unwrap_or(0),
                passed: counters
                    .map(|c| c.passed())
                    .flatten()
                    .map(|v| v as u32)
                    .unwrap_or(0),
                failed: counters
                    .map(|c| c.failed())
                    .flatten()
                    .map(|v| v as u32)
                    .unwrap_or(0),
                errored: counters
                    .map(|c| c.errored())
                    .flatten()
                    .map(|v| v as u32)
                    .unwrap_or(0),
                created: r.created().map(|d| d.to_string()).unwrap_or_default(),
            }
        })
        .collect();

    Ok(runs)
}

async fn fetch_run(client: &Client, arn: &str) -> Result<RunSummary> {
    let resp = client
        .get_run()
        .arn(arn)
        .send()
        .await
        .context("Failed to get run")?;

    let r = resp.run().context("Run not found in response")?;
    let counters = r.counters();

    Ok(RunSummary {
        name: r.name().unwrap_or("unnamed").to_string(),
        arn: r.arn().unwrap_or("").to_string(),
        status: r
            .status()
            .map(|s| s.as_str().to_string())
            .unwrap_or_default(),
        result: r.result().map(|r| r.as_str().to_string()),
        total_jobs: counters
            .map(|c| c.total())
            .flatten()
            .map(|v| v as u32)
            .unwrap_or(0),
        passed: counters
            .map(|c| c.passed())
            .flatten()
            .map(|v| v as u32)
            .unwrap_or(0),
        failed: counters
            .map(|c| c.failed())
            .flatten()
            .map(|v| v as u32)
            .unwrap_or(0),
        errored: counters
            .map(|c| c.errored())
            .flatten()
            .map(|v| v as u32)
            .unwrap_or(0),
        created: r.created().map(|d| d.to_string()).unwrap_or_default(),
    })
}

async fn fetch_jobs(client: &Client, run_arn: &str) -> Result<Vec<JobSummary>> {
    let resp = client
        .list_jobs()
        .arn(run_arn)
        .send()
        .await
        .context("Failed to list jobs")?;

    let jobs = resp
        .jobs()
        .iter()
        .map(|j| {
            let counters = j.counters();
            let device_name = j
                .device()
                .map(|d| d.name().unwrap_or("unknown").to_string())
                .unwrap_or_else(|| "unknown".to_string());

            JobSummary {
                device_name,
                status: j
                    .status()
                    .map(|s| s.as_str().to_string())
                    .unwrap_or_default(),
                result: j.result().map(|r| r.as_str().to_string()),
                passed: counters
                    .map(|c| c.passed())
                    .flatten()
                    .map(|v| v as u32)
                    .unwrap_or(0),
                failed: counters
                    .map(|c| c.failed())
                    .flatten()
                    .map(|v| v as u32)
                    .unwrap_or(0),
                errored: counters
                    .map(|c| c.errored())
                    .flatten()
                    .map(|v| v as u32)
                    .unwrap_or(0),
            }
        })
        .collect();

    Ok(jobs)
}

pub async fn execute_list(args: &ListArgs, config: &Config) -> Result<()> {
    let project_arn = resolve_project_arn(config)?;
    let client = build_client(config).await?;
    let runs = fetch_runs(&client, &project_arn).await?;

    let runs: Vec<_> = runs.into_iter().take(args.limit as usize).collect();

    if let Some(ref status_filter) = args.status {
        let filtered: Vec<_> = runs
            .iter()
            .filter(|r| r.status.eq_ignore_ascii_case(status_filter))
            .collect();
        let headers = &["Name", "Status", "Result", "Devices", "Created"];
        let rows: Vec<Vec<String>> = filtered.iter().map(|r| format_run_row(r)).collect();
        let output = render_output(&config.output_format, headers, &rows, &filtered)?;
        println!("{output}");
    } else {
        let headers = &["Name", "Status", "Result", "Devices", "Created"];
        let rows: Vec<Vec<String>> = runs.iter().map(|r| format_run_row(r)).collect();
        let output = render_output(&config.output_format, headers, &rows, &runs)?;
        println!("{output}");
    }

    Ok(())
}

pub async fn execute_get(args: &GetArgs, config: &Config) -> Result<()> {
    let client = build_client(config).await?;
    let run = fetch_run(&client, &args.arn).await?;
    let jobs = fetch_jobs(&client, &args.arn).await?;

    println!("Run: {}", run.name);
    println!("ARN: {}", run.arn);
    println!(
        "{}",
        format_run_status_line(
            &run.status,
            run.result.as_deref(),
            run.total_jobs,
            run.passed,
            run.failed,
            run.errored,
        )
    );
    println!();

    if !jobs.is_empty() {
        let (headers, rows) = format_run_detail(&jobs);
        let output = render_output(&config.output_format, &headers, &rows, &jobs)?;
        println!("{output}");
    }

    Ok(())
}

pub async fn execute_watch(args: &WatchArgs, config: &Config) -> Result<()> {
    let client = build_client(config).await?;
    let interval = Duration::from_secs(args.interval);

    let spinner = ProgressBar::new_spinner();
    spinner.set_style(
        ProgressStyle::with_template("{spinner:.cyan} {msg}")
            .unwrap()
            .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"]),
    );
    spinner.enable_steady_tick(Duration::from_millis(100));

    loop {
        let run = fetch_run(&client, &args.arn).await?;
        let status_line = format_run_status_line(
            &run.status,
            run.result.as_deref(),
            run.total_jobs,
            run.passed,
            run.failed,
            run.errored,
        );
        spinner.set_message(status_line);

        if run.status == "COMPLETED" {
            spinner.finish_and_clear();
            println!(
                "{}",
                format_run_status_line(
                    &run.status,
                    run.result.as_deref(),
                    run.total_jobs,
                    run.passed,
                    run.failed,
                    run.errored,
                )
            );

            let jobs = fetch_jobs(&client, &args.arn).await?;
            if !jobs.is_empty() {
                let (headers, rows) = format_run_detail(&jobs);
                println!("{}", render_table(&headers, &rows));
            }

            if run.result.as_deref() == Some("PASSED") {
                return Ok(());
            }
            bail!("Tests failed");
        }

        tokio::time::sleep(interval).await;
    }
}
