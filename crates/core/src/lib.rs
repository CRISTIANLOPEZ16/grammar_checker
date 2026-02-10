pub mod domain;
pub mod errors;
pub mod ports;
pub mod usecases;

pub type AppResult<T> = Result<T, errors::AppError>;
