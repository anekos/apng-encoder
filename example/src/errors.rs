
use thiserror::Error;



pub type AppResult<T> = Result<T, AppError>;


#[derive(Error, Debug)]
pub enum AppError {
    #[error("APNG Error: {0}")]
    Apng(apng_encoder::ApngError),
    #[error("Image error: {0}")]
    Image(image::ImageError),
    #[error("Not a integer: {0}")]
    Int(std::num::ParseIntError),
    #[error("Intermingling color type")]
    InterminglingColorType,
    #[error("IO error: {0}")]
    Io(std::io::Error),
    #[error("Not enough argument")]
    NotEnoughArgument,
    #[error("Unsupport color type")]
    UnsupportedColor,
}

macro_rules! define_error {
    ($source:ty, $kind:ident) => {
        impl From<$source> for AppError {
            fn from(error: $source) -> AppError {
                AppError::$kind(error)
            }
        }
    }
}

define_error!(std::io::Error, Io);
define_error!(std::num::ParseIntError, Int);
define_error!(image::ImageError, Image);
define_error!(apng_encoder::ApngError, Apng);
