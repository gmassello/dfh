use dfh::error::DfhError;

#[test]
fn aws_auth_error_includes_hint() {
    let err = DfhError::AwsAuth {
        message: "no credentials found".to_string(),
    };
    let msg = err.to_string();
    assert!(msg.contains("no credentials found"));
    assert!(msg.contains("Hint:"));
    assert!(msg.contains("AWS_ACCESS_KEY_ID"));
}

#[test]
fn aws_api_error_displays_message() {
    let err = DfhError::AwsApi {
        message: "throttling".to_string(),
    };
    assert!(err.to_string().contains("throttling"));
}

#[test]
fn not_found_error_displays_message() {
    let err = DfhError::NotFound {
        message: "project 'foo' not found".to_string(),
    };
    assert!(err.to_string().contains("project 'foo' not found"));
}

#[test]
fn invalid_input_error_displays_message() {
    let err = DfhError::InvalidInput {
        message: "missing --app flag".to_string(),
    };
    assert!(err.to_string().contains("missing --app flag"));
}

#[test]
fn config_error_displays_message() {
    let err = DfhError::Config {
        message: "invalid toml".to_string(),
    };
    assert!(err.to_string().contains("invalid toml"));
}

#[test]
fn upload_error_displays_message() {
    let err = DfhError::Upload {
        message: "connection reset".to_string(),
    };
    assert!(err.to_string().contains("connection reset"));
}

#[test]
fn download_error_displays_message() {
    let err = DfhError::Download {
        message: "timeout".to_string(),
    };
    assert!(err.to_string().contains("timeout"));
}
