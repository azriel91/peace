use peace::progress_model::ProgressDelta;

#[test]
fn debug() {
    assert_eq!("Tick", format!("{:?}", ProgressDelta::Tick))
}

#[test]
fn clone() {
    assert_eq!(ProgressDelta::Tick, ProgressDelta::Tick.clone())
}

#[test]
fn deserialize() {
    assert_eq!(
        ProgressDelta::Inc(3),
        serde_saphyr::from_str("!inc 3\n").unwrap()
    )
}

#[test]
fn serialize() {
    assert_eq!(
        "inc: 3\n",
        serde_saphyr::to_string(&ProgressDelta::Inc(3)).unwrap()
    )
}
