use anyhow::{Context, Result};
use aws_sdk_devicefarm::Client;

use crate::config::Config;

pub async fn build_client(config: &Config) -> Result<Client> {
    let mut aws_config_loader = aws_config::defaults(aws_config::BehaviorVersion::latest());

    if let Some(ref region) = config.region {
        aws_config_loader =
            aws_config_loader.region(aws_config::Region::new(region.clone()));
    }

    if let Some(ref profile) = config.profile {
        aws_config_loader = aws_config_loader.profile_name(profile);
    }

    let aws_config = aws_config_loader
        .load()
        .await;

    let client = Client::new(&aws_config);

    // Verify credentials are available by checking identity
    aws_config
        .credentials_provider()
        .context(
            "AWS authentication failed: no credentials found.\n\
             Hint: Configure credentials via ~/.aws/credentials, \
             environment variables (AWS_ACCESS_KEY_ID, AWS_SECRET_ACCESS_KEY), \
             or run `aws configure`",
        )?;

    Ok(client)
}
