use anyhow::Result;
use clap::Parser;

use dfh::cli::{
    ArtifactsCommands, Cli, Commands, ConfigCommands, DevicePoolsCommands, ProjectsCommands,
    RunsCommands, UploadsCommands,
};
use dfh::commands::{artifacts, config_cmd, device_pools, devices, projects, run, runs, uploads};
use dfh::config::{Config, OutputFormat};

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    let stored_config = Config::load().unwrap_or_default();

    let output_format = cli.output_format.as_deref().and_then(|f| match f {
        "json" => Some(OutputFormat::Json),
        "table" => Some(OutputFormat::Table),
        _ => None,
    });

    let config = stored_config.merge_with_flags(
        cli.profile,
        cli.region,
        cli.project,
        output_format,
    );

    match &cli.command {
        Commands::Run(args) => run::execute(args, &config).await,
        Commands::Runs { command } => match command {
            RunsCommands::List(args) => runs::execute_list(args, &config).await,
            RunsCommands::Get(args) => runs::execute_get(args, &config).await,
            RunsCommands::Watch(args) => runs::execute_watch(args, &config).await,
        },
        Commands::Projects { command } => match command {
            ProjectsCommands::List => projects::execute_list(&config).await,
            ProjectsCommands::Create(args) => projects::execute_create(args, &config).await,
            ProjectsCommands::SetDefault(args) => {
                projects::execute_set_default(args, &config).await
            }
        },
        Commands::Devices(args) => devices::execute(args, &config).await,
        Commands::DevicePools { command } => match command {
            DevicePoolsCommands::List => device_pools::execute_list(&config).await,
            DevicePoolsCommands::Create(args) => {
                device_pools::execute_create(args, &config).await
            }
            DevicePoolsCommands::Delete(args) => {
                device_pools::execute_delete(args, &config).await
            }
        },
        Commands::Uploads { command } => match command {
            UploadsCommands::Create(args) => uploads::execute_create(args, &config).await,
            UploadsCommands::List(args) => uploads::execute_list(args, &config).await,
        },
        Commands::Artifacts { command } => match command {
            ArtifactsCommands::List(args) => artifacts::execute_list(args, &config).await,
            ArtifactsCommands::Download(args) => {
                artifacts::execute_download(args, &config).await
            }
        },
        Commands::Config { command } => match command {
            ConfigCommands::Set(args) => config_cmd::execute_set(args, &config).await,
            ConfigCommands::Get => config_cmd::execute_get(&config).await,
        },
    }
}
