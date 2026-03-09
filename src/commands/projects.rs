use clap::Args;

#[derive(Args)]
pub struct CreateArgs {
    /// Project name
    #[arg(long)]
    pub name: String,
}

#[derive(Args)]
pub struct SetDefaultArgs {
    /// Project name or ARN
    #[arg(long)]
    pub name: String,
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

pub async fn execute_set_default(
    _args: &SetDefaultArgs,
    _config: &crate::config::Config,
) -> anyhow::Result<()> {
    anyhow::bail!("Not yet implemented")
}
