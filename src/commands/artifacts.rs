use clap::Args;

#[derive(Args)]
pub struct ListArgs {
    /// Run ARN
    pub run_arn: String,
}

#[derive(Args)]
pub struct DownloadArgs {
    /// Run ARN
    pub run_arn: String,

    /// Output directory
    #[arg(long)]
    pub output: Option<String>,

    /// Filter by artifact type (log, screenshot, video)
    #[arg(long, value_name = "TYPE")]
    pub r#type: Option<String>,
}

pub async fn execute_list(
    _args: &ListArgs,
    _config: &crate::config::Config,
) -> anyhow::Result<()> {
    anyhow::bail!("Not yet implemented")
}

pub async fn execute_download(
    _args: &DownloadArgs,
    _config: &crate::config::Config,
) -> anyhow::Result<()> {
    anyhow::bail!("Not yet implemented")
}
