use peace::cfg::ApplyCheck;

#[test]
fn serialize() -> Result<(), serde_saphyr::SerializeError> {
    assert_eq!(
        "exec_not_required\n",
        serde_saphyr::to_string(&ApplyCheck::ExecNotRequired)?
    );
    Ok(())
}

#[test]
fn deserialize() -> Result<(), serde_saphyr::Error> {
    assert_eq!(
        ApplyCheck::ExecNotRequired,
        serde_saphyr::from_str("exec_not_required")?
    );
    Ok(())
}
