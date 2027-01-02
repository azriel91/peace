/// Extracts the parts of a YAML deserialization error that `miette` reports.
#[derive(Debug)]
pub struct YamlErrorReport;

impl YamlErrorReport {
    /// Returns the error message without the location suffix, e.g.
    /// `"expected string scalar"`.
    ///
    /// The location is reported by [`Self::source_offset`].
    pub fn error_message(error: &serde_saphyr::Error) -> String {
        let mut error_message = error.to_string();
        if let Some(location_start) = error_message.find(" at line ") {
            error_message.truncate(location_start);
        }

        error_message
    }

    /// Returns the byte offset of the error within the YAML source.
    ///
    /// Returns `None` when the error does not have a location.
    pub fn source_offset(error: &serde_saphyr::Error) -> Option<miette::SourceOffset> {
        let location = error.location()?;
        let span = location.span();
        let byte_offset = span.byte_offset()?;
        let byte_offset = usize::try_from(byte_offset).ok()?;
        let source_offset = miette::SourceOffset::from(byte_offset);

        Some(source_offset)
    }
}
