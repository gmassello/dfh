use thiserror::Error;

#[derive(Debug, Error)]
pub enum DfhError {
    #[error(
        "AWS authentication failed: {message}\nHint: Check your credentials in ~/.aws/credentials or set AWS_ACCESS_KEY_ID and AWS_SECRET_ACCESS_KEY environment variables"
    )]
    AwsAuth { message: String },

    #[error("AWS API error: {message}")]
    AwsApi { message: String },

    #[error("Configuration error: {message}")]
    Config { message: String },

    #[error("Upload failed: {message}")]
    Upload { message: String },

    #[error("Download failed: {message}")]
    Download { message: String },

    #[error("Not found: {message}")]
    NotFound { message: String },

    #[error("Invalid input: {message}")]
    InvalidInput { message: String },
}
