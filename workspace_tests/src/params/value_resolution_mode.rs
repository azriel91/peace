use peace::params::ValueResolutionMode;

#[test]
fn serialize() -> Result<(), serde_saphyr::SerializeError> {
    assert_eq!(
        "current\n",
        serde_saphyr::to_string(&ValueResolutionMode::Current)?
    );
    Ok(())
}

#[test]
fn deserialize() -> Result<(), serde_saphyr::Error> {
    assert_eq!(
        ValueResolutionMode::Current,
        serde_saphyr::from_str("current")?
    );
    Ok(())
}
