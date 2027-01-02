use peace::{
    cli::output::{CliColorizeOpt, CliMdPresenter},
    fmt::{
        presentable::{Bold, CodeInline},
        Either, Presentable, PresentableExt,
    },
};

use crate::fmt::cli_output;

#[tokio::test]
async fn either_left_present() -> Result<(), Box<dyn std::error::Error>> {
    let mut cli_output = cli_output(CliColorizeOpt::Never);
    let mut presenter = CliMdPresenter::new(&mut cli_output);

    let presentable: Either<Bold<_>, CodeInline> = Bold::new("abc").left_presentable();
    presentable.present(&mut presenter).await?;

    let output = String::from_utf8(cli_output.writer().clone())?;

    assert!(matches!(&presentable, Either::Left(_)));
    assert_eq!("**abc**", output);

    Ok(())
}

#[tokio::test]
async fn either_right_present() -> Result<(), Box<dyn std::error::Error>> {
    let mut cli_output = cli_output(CliColorizeOpt::Never);
    let mut presenter = CliMdPresenter::new(&mut cli_output);

    let presentable: Either<CodeInline, Bold<_>> = Bold::new("abc").right_presentable();
    presentable.present(&mut presenter).await?;

    let output = String::from_utf8(cli_output.writer().clone())?;

    assert!(matches!(&presentable, Either::Right(_)));
    assert_eq!("**abc**", output);

    Ok(())
}

#[test]
fn clone() {
    let either: Either<Bold<_>, CodeInline> = Bold::new("abc").left_presentable();

    let clone = Clone::clone(&either);

    assert_eq!(either, clone);
}

#[test]
fn debug() {
    let either: Either<Bold<_>, CodeInline> = Bold::new("abc").left_presentable();

    assert_eq!("Left(Bold(\"abc\"))", format!("{either:?}"));
}

#[test]
fn serialize() -> Result<(), serde_saphyr::SerializeError> {
    let either: Either<Bold<_>, CodeInline> = Bold::new("abc").left_presentable();

    assert_eq!("left: abc\n", serde_saphyr::to_string(&either)?);

    Ok(())
}

#[test]
fn deserialize() -> Result<(), serde_saphyr::Error> {
    let either = CodeInline::new("abc".into()).right_presentable();

    assert_eq!(
        either,
        serde_saphyr::from_str::<Either<Bold<&'static str>, CodeInline>>("!right abc")?
    );

    Ok(())
}
