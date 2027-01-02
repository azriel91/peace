use peace::cfg::state::Nothing;

#[test]
fn display() {
    assert_eq!("", format!("{Nothing}"));
}

#[test]
fn clone() {
    let nothing = &Nothing;

    assert_eq!(Nothing, nothing.clone());
}

#[test]
fn debug() {
    assert_eq!("Nothing", format!("{Nothing:?}"));
}

#[test]
fn serialize() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!("null\n", serde_saphyr::to_string(&Nothing)?);
    Ok(())
}

#[test]
fn deserialize() -> Result<(), Box<dyn std::error::Error>> {
    let external = serde_saphyr::from_str::<Nothing>("null\n")?;
    assert_eq!(Nothing, external);

    Ok(())
}
