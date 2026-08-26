use core::fmt;

/// Error returned by [`Format::try_format`](crate::Format::try_format).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FormatError {
    /// A placeholder index is beyond the number of supplied arguments.
    InsufficientParameters,
    /// A named placeholder `{name}` does not match any supplied named argument.
    NamedParameterNotFound,
    /// The template is syntactically invalid (unbalanced braces, an illegal
    /// spec, ...).
    InvalidFormatString,
    /// The argument does not support the requested format type (e.g. `{:x}`
    /// on a string, or `{:x?}` on a `bool`).
    UnsupportedFormatType,
    /// The argument referenced by `{:1$}` / `{:.1$}` as a width/precision is
    /// not an unsigned integer.
    ExpectedUsize,
    /// The output sink rejected a write (`fmt::Write::write_str` returned
    /// `Err`). Writing into a `String` never fails.
    WriteFailed,
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FormatError::InsufficientParameters => write!(f, "Insufficient parameters"),
            FormatError::NamedParameterNotFound => write!(f, "Named parameter not found"),
            FormatError::InvalidFormatString => write!(f, "Invalid format string"),
            FormatError::UnsupportedFormatType => {
                write!(f, "Argument does not support the requested format type")
            }
            FormatError::ExpectedUsize => {
                write!(f, "Width/precision argument must be an unsigned integer")
            }
            FormatError::WriteFailed => write!(f, "Failed to write to the output sink"),
        }
    }
}

impl core::error::Error for FormatError {}
