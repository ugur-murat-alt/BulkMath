use core::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ArithmeticError {
    Overflow,
    DivisionByZero,
    NonFinite,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    LengthMismatch { expected: usize, actual: usize },
    Arithmetic { index: usize, kind: ArithmeticError },
    InvalidWindow { window: usize },
    EmptyInput,
    UnsupportedBackend,
    AllocationFailed,
}

pub type Result<T> = core::result::Result<T, Error>;

impl ArithmeticError {
    pub(crate) fn at(self, index: usize) -> Error {
        Error::Arithmetic { index, kind: self }
    }
}

impl fmt::Display for ArithmeticError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Overflow => f.write_str("arithmetic overflow"),
            Self::DivisionByZero => f.write_str("division by zero"),
            Self::NonFinite => f.write_str("non-finite floating-point value"),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch { expected, actual } => {
                write!(f, "length mismatch: expected {expected}, got {actual}")
            }
            Self::Arithmetic { index, kind } => write!(f, "element {index}: {kind}"),
            Self::InvalidWindow { window } => write!(f, "invalid window: {window}"),
            Self::EmptyInput => f.write_str("empty input"),
            Self::UnsupportedBackend => f.write_str("requested kernel backend unavailable"),
            Self::AllocationFailed => f.write_str("could not reserve output storage"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for ArithmeticError {}
#[cfg(feature = "std")]
impl std::error::Error for Error {}

pub(crate) fn check_len(expected: usize, actual: usize) -> Result<()> {
    if expected == actual {
        Ok(())
    } else {
        Err(Error::LengthMismatch { expected, actual })
    }
}

pub(crate) fn reserve_vec<T>(len: usize) -> Result<alloc::vec::Vec<T>> {
    let mut out = alloc::vec::Vec::new();
    out.try_reserve_exact(len)
        .map_err(|_| Error::AllocationFailed)?;
    Ok(out)
}
