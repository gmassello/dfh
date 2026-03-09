use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "dfh", version, about = "AWS Device Farm Helper CLI")]
pub struct Cli {
    /// AWS profile to use (overrides config)
    #[arg(long, global = true)]
    pub profile: Option<String>,

    /// AWS region (overrides config)
    #[arg(long, global = true)]
    pub region: Option<String>,

    /// Device Farm project name or ARN (overrides default)
    #[arg(long, global = true)]
    pub project: Option<String>,

    /// Output format: table or json
    #[arg(long, global = true, value_name = "FORMAT")]
    pub output_format: Option<String>,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Upload app and tests, then run on Device Farm
    Run(crate::commands::run::RunArgs),

    /// Manage test runs
    Runs {
        #[command(subcommand)]
        command: RunsCommands,
    },

    /// Manage Device Farm projects
    Projects {
        #[command(subcommand)]
        command: ProjectsCommands,
    },

    /// List available devices
    Devices(crate::commands::devices::DevicesArgs),

    /// Manage device pools
    #[command(name = "device-pools")]
    DevicePools {
        #[command(subcommand)]
        command: DevicePoolsCommands,
    },

    /// Manage uploads
    Uploads {
        #[command(subcommand)]
        command: UploadsCommands,
    },

    /// Manage test artifacts
    Artifacts {
        #[command(subcommand)]
        command: ArtifactsCommands,
    },

    /// Manage dfh configuration
    Config {
        #[command(subcommand)]
        command: ConfigCommands,
    },
}

#[derive(Subcommand)]
pub enum RunsCommands {
    /// List test runs
    List(crate::commands::runs::ListArgs),
    /// Get details of a specific run
    Get(crate::commands::runs::GetArgs),
    /// Watch a run until completion
    Watch(crate::commands::runs::WatchArgs),
}

#[derive(Subcommand)]
pub enum ProjectsCommands {
    /// List all projects
    List,
    /// Create a new project
    Create(crate::commands::projects::CreateArgs),
    /// Set default project
    SetDefault(crate::commands::projects::SetDefaultArgs),
}

#[derive(Subcommand)]
pub enum DevicePoolsCommands {
    /// List device pools
    List,
    /// Create a device pool
    Create(crate::commands::device_pools::CreateArgs),
    /// Delete a device pool
    Delete(crate::commands::device_pools::DeleteArgs),
}

#[derive(Subcommand)]
pub enum UploadsCommands {
    /// Upload an artifact
    Create(crate::commands::uploads::CreateArgs),
    /// List uploads
    List(crate::commands::uploads::ListArgs),
}

#[derive(Subcommand)]
pub enum ArtifactsCommands {
    /// List artifacts for a run
    List(crate::commands::artifacts::ListArgs),
    /// Download artifacts from a run
    Download(crate::commands::artifacts::DownloadArgs),
}

#[derive(Subcommand)]
pub enum ConfigCommands {
    /// Set configuration values
    Set(crate::commands::config_cmd::SetArgs),
    /// Show current configuration
    Get,
}
