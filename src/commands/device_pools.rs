use clap::Args;

#[derive(Args)]
pub struct CreateArgs {
    /// Pool name
    #[arg(long)]
    pub name: String,

    /// Selection rules (e.g., "os=android,version>=12")
    #[arg(long)]
    pub rules: String,

    /// Pool description
    #[arg(long)]
    pub description: Option<String>,
}

#[derive(Args)]
pub struct DeleteArgs {
    /// Device pool ARN
    pub arn: String,
}

pub async fn execute_list(_config: &crate::config::Config) -> anyhow::Result<()> {
    anyhow::bail!("Not yet implemented")
}

pub async fn execute_create(
    _args: &CreateArgs,
    _config: &crate::config::Config,
) -> anyhow::Result<()> {
    anyhow::bail!("Not yet implemented")
}

pub async fn execute_delete(
    _args: &DeleteArgs,
    _config: &crate::config::Config,
) -> anyhow::Result<()> {
    anyhow::bail!("Not yet implemented")
}
