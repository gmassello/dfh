use clap::Args;

#[derive(Args)]
pub struct DevicesArgs {
    /// Filter by OS (android, ios)
    #[arg(long)]
    pub os: Option<String>,

    /// Minimum OS version
    #[arg(long)]
    pub min_version: Option<String>,

    /// Filter by manufacturer
    #[arg(long)]
    pub manufacturer: Option<String>,

    /// Filter by form factor (phone, tablet)
    #[arg(long)]
    pub form_factor: Option<String>,
}

pub async fn execute(
    _args: &DevicesArgs,
    _config: &crate::config::Config,
) -> anyhow::Result<()> {
    anyhow::bail!("Not yet implemented")
}
