
use thiserror::Error;
use std::io::Error as IOError;


pub type ApngResult<T> = Result<T, ApngError>;



#[derive(Error, Debug)]
pub enum ApngError {
    #[error("Write a default image at first")]
    DefaultImageNotAtFirst,
    #[error("Invalid argument")]
    InvalidArgument,
    #[error("Invalid color")]
    InvalidColor,
    #[error("Invalid default image size or offset")]
    InvalidDefaultImageRectangle,
    #[error("IO error: {0}")]
    Io(IOError),
    #[error("Default image already exists")]
    MulitiDefaultImage,
    #[error("Not enough frames: expected={0}, actual={1}")]
    NotEnoughFrames(usize, usize),
    #[error("Not enough argument")]
    NotEnoughArgument,
    #[error("Too large image")]
    TooLargeImage,
    #[error("Too many frames: expected={0}, actual={1}")]
    TooManyFrames(usize, usize),
    #[error("Too small image")]
    TooSmallImage,
}

macro_rules! define_error {
    ($source:ty, $kind:tt) => {
        impl From<$source> for ApngError {
            fn from(error: $source) -> ApngError {
                ApngError::$kind(error)
            }
        }
    }
}

define_error!(std::io::Error, Io);
