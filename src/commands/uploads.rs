use clap::Args;

#[derive(Args)]
pub struct CreateArgs {
    /// Upload type (android-app, ios-app, instrumentation-test, etc.)
    #[arg(long, value_name = "TYPE")]
    pub r#type: String,

    /// Path to file
    #[arg(long)]
    pub file: String,

    /// Upload name (defaults to filename)
    #[arg(long)]
    pub name: Option<String>,
}

#[derive(Args)]
pub struct ListArgs {
    /// Filter by upload type
    #[arg(long, value_name = "TYPE")]
    pub r#type: Option<String>,
}

pub async fn execute_create(
    _args: &CreateArgs,
    _config: &crate::config::Config,
) -> anyhow::Result<()> {
    anyhow::bail!("Not yet implemented")
}

pub async fn execute_list(
    _args: &ListArgs,
    _config: &crate::config::Config,
) -> anyhow::Result<()> {
    anyhow::bail!("Not yet implemented")
}
