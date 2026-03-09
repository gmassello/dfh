use clap::Args;

#[derive(Args)]
pub struct SetArgs {
    /// Default AWS profile
    #[arg(long)]
    pub profile: Option<String>,

    /// Default AWS region
    #[arg(long)]
    pub region: Option<String>,

    /// Default project name or ARN
    #[arg(long)]
    pub default_project: Option<String>,

    /// Default output format (table, json)
    #[arg(long)]
    pub output_format: Option<String>,
}

pub async fn execute_set(
    _args: &SetArgs,
    _config: &crate::config::Config,
) -> anyhow::Result<()> {
    anyhow::bail!("Not yet implemented")
}

pub async fn execute_get(_config: &crate::config::Config) -> anyhow::Result<()> {
    anyhow::bail!("Not yet implemented")
}
