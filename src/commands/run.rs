use clap::Args;

#[derive(Args)]
pub struct RunArgs {
    /// Path to APK/IPA file or existing upload ARN
    #[arg(long)]
    pub app: String,

    /// Path to test package or existing upload ARN
    #[arg(long)]
    pub tests: String,

    /// Device pool name or ARN
    #[arg(long)]
    pub device_pool: String,

    /// Test type (auto-detected if not specified)
    #[arg(long)]
    pub test_type: Option<String>,

    /// Name for the run
    #[arg(long)]
    pub name: Option<String>,

    /// Wait for the run to complete
    #[arg(long)]
    pub wait: bool,

    /// Timeout in minutes for --wait
    #[arg(long, default_value = "60")]
    pub timeout: u32,
}

pub async fn execute(
    _args: &RunArgs,
    _config: &crate::config::Config,
) -> anyhow::Result<()> {
    anyhow::bail!("Not yet implemented")
}
