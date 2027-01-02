use peace::params::{AnySpecRt, AnySpecRtBoxed, ParamsSpec};

use crate::mock_item::MockSrc;

#[test]
fn is_usable_returns_true_for_deserialized_mapping_fn() -> Result<(), serde_saphyr::Error> {
    let params_spec: ParamsSpec<MockSrc> = serde_saphyr::from_str(
        r#"!mapping_fn
field_name: !some "field_name"
mapping_fn_id: "mapping_fn_id"
"#,
    )?;

    assert!(AnySpecRt::is_usable(&Box::new(params_spec)));
    Ok(())
}

#[test]
fn is_usable_returns_true_for_usable_params_spec() {
    let params_spec: ParamsSpec<MockSrc> = ParamsSpec::<MockSrc>::InMemory;

    assert!(AnySpecRt::is_usable(&params_spec));
}

#[test]
fn merge_delegates_to_underlying_type() {
    let mut params_spec_a = Box::new(ParamsSpec::<MockSrc>::Stored);
    let params_spec_b = AnySpecRtBoxed::new(ParamsSpec::<MockSrc>::InMemory);

    AnySpecRt::merge(&mut params_spec_a, &*params_spec_b);

    assert!(matches!(&*params_spec_a, ParamsSpec::<MockSrc>::InMemory));
}
