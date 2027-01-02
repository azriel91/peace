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
    /// This is read from the first `at line N, column M` in the error message,
    /// because [`serde_saphyr::Error::location`] returns the location of an
    /// enclosing value for an error in a nested value.
    ///
    /// Returns `None` when the error does not have a location.
    pub fn source_offset(
        error: &serde_saphyr::Error,
        file_contents: &str,
    ) -> Option<miette::SourceOffset> {
        let error_string = error.to_string();

        Self::source_offset_from_message(&error_string, file_contents)
            .or_else(|| Self::source_offset_from_location(error))
    }

    /// Returns the offset of the first `at line N, column M` in the message.
    fn source_offset_from_message(
        error_string: &str,
        file_contents: &str,
    ) -> Option<miette::SourceOffset> {
        let (_message, line_onwards) = error_string.split_once(" at line ")?;
        let (line, column_onwards) = line_onwards.split_once(", column ")?;
        let column = column_onwards.split(|c: char| !c.is_ascii_digit()).next()?;
        let line = line.parse::<usize>().ok()?;
        let column = column.parse::<usize>().ok()?;
        let source_offset = miette::SourceOffset::from_location(file_contents, line, column);

        Some(source_offset)
    }

    /// Returns the offset of [`serde_saphyr::Error::location`].
    fn source_offset_from_location(error: &serde_saphyr::Error) -> Option<miette::SourceOffset> {
        let location = error.location()?;
        let span = location.span();
        let byte_offset = span.byte_offset()?;
        let byte_offset = usize::try_from(byte_offset).ok()?;
        let source_offset = miette::SourceOffset::from(byte_offset);

        Some(source_offset)
    }
}
