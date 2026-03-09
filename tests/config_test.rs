use dfh::config::{Config, OutputFormat};

#[test]
fn default_config_has_table_output() {
    let config = Config::default();
    assert_eq!(config.output_format, OutputFormat::Table);
    assert!(config.profile.is_none());
    assert!(config.region.is_none());
    assert!(config.default_project.is_none());
}

#[test]
fn config_roundtrip_toml() {
    let config = Config {
        profile: Some("staging".to_string()),
        region: Some("us-west-2".to_string()),
        default_project: Some("arn:aws:devicefarm:us-west-2:123:project:abc".to_string()),
        output_format: OutputFormat::Json,
    };
    let toml_str = toml::to_string_pretty(&config).unwrap();
    let parsed: Config = toml::from_str(&toml_str).unwrap();
    assert_eq!(parsed.profile, config.profile);
    assert_eq!(parsed.region, config.region);
    assert_eq!(parsed.default_project, config.default_project);
    assert_eq!(parsed.output_format, OutputFormat::Json);
}

#[test]
fn config_deserializes_empty_toml_as_defaults() {
    let parsed: Config = toml::from_str("").unwrap();
    assert!(parsed.profile.is_none());
    assert!(parsed.region.is_none());
    assert_eq!(parsed.output_format, OutputFormat::Table);
}

#[test]
fn config_deserializes_partial_toml() {
    let toml_str = r#"
        profile = "prod"
    "#;
    let parsed: Config = toml::from_str(toml_str).unwrap();
    assert_eq!(parsed.profile, Some("prod".to_string()));
    assert!(parsed.region.is_none());
    assert_eq!(parsed.output_format, OutputFormat::Table);
}

#[test]
fn merge_flags_override_config() {
    let config = Config {
        profile: Some("default".to_string()),
        region: Some("us-east-1".to_string()),
        default_project: None,
        output_format: OutputFormat::Table,
    };
    let merged = config.merge_with_flags(
        Some("override".to_string()),
        None,
        Some("my-project".to_string()),
        Some(OutputFormat::Json),
    );
    assert_eq!(merged.profile, Some("override".to_string()));
    assert_eq!(merged.region, Some("us-east-1".to_string()));
    assert_eq!(merged.default_project, Some("my-project".to_string()));
    assert_eq!(merged.output_format, OutputFormat::Json);
}

#[test]
fn merge_flags_none_keeps_config_values() {
    let config = Config {
        profile: Some("keep-me".to_string()),
        region: Some("eu-west-1".to_string()),
        default_project: Some("proj-arn".to_string()),
        output_format: OutputFormat::Json,
    };
    let merged = config.merge_with_flags(None, None, None, None);
    assert_eq!(merged.profile, config.profile);
    assert_eq!(merged.region, config.region);
    assert_eq!(merged.default_project, config.default_project);
    assert_eq!(merged.output_format, OutputFormat::Json);
}

#[test]
fn save_and_load_config_via_toml() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");

    let config = Config {
        profile: Some("test-profile".to_string()),
        region: Some("ap-southeast-1".to_string()),
        default_project: None,
        output_format: OutputFormat::Table,
    };

    let content = toml::to_string_pretty(&config).unwrap();
    std::fs::write(&path, &content).unwrap();

    let loaded_content = std::fs::read_to_string(&path).unwrap();
    let loaded: Config = toml::from_str(&loaded_content).unwrap();
    assert_eq!(loaded.profile, Some("test-profile".to_string()));
    assert_eq!(loaded.region, Some("ap-southeast-1".to_string()));
}
