//! An explicit command-line file or a stream selected with a dash.
use std::{
    fmt,
    fs::File,
    io::{self, Read},
    path::Path,
};

/// The file name and the data are separate inputs. Report which needs attention.
#[derive(Debug)]
pub enum InputError {
    /// The named file could not be opened.
    Open(io::Error),
    /// Reading the open file or fallback stream failed.
    Read(io::Error),
    /// The source contains more than the permitted number of bytes.
    Limit,
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Open(error) => write!(f, "cannot open input file: {error}"),
            Self::Read(error) => write!(f, "cannot read input: {error}"),
            Self::Limit => f.write_str("input exceeds the byte limit"),
        }
    }
}

impl std::error::Error for InputError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Open(error) | Self::Read(error) => Some(error),
            Self::Limit => None,
        }
    }
}

/// Read a user-supplied filename or use `stream` for `-`.
///
/// # Errors
/// Returns the failed operation or a length violation. Reads at most one extra byte.
///
/// ```
/// use std::path::Path;
/// let bytes = io::read_input(Path::new("-"), &b"hello"[..], 5)?;
/// assert_eq!(bytes, b"hello");
/// # Ok::<(),io::InputError>(())
/// ```
pub fn read_input(path: &Path, stream: impl Read, limit: u64) -> Result<Vec<u8>, InputError> {
    if path == Path::new("-") {
        bounded(stream, limit)
    } else {
        bounded(File::open(path).map_err(InputError::Open)?, limit)
    }
}

pub(super) fn bounded(source: impl Read, limit: u64) -> Result<Vec<u8>, InputError> {
    let mut bytes = Vec::new();
    source.take(limit.saturating_add(1)).read_to_end(&mut bytes).map_err(InputError::Read)?;
    if bytes.len() as u64 > limit {
        return Err(InputError::Limit);
    }
    Ok(bytes)
}
