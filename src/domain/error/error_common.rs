use thiserror::Error;
use tonic::Status;

#[derive(Clone, Error, Debug)]
pub enum ErrorCommon {
    #[allow(dead_code)]
    #[error("Internal Server Error")]
    InternalServerError,
    #[allow(dead_code)]
    #[error("{message}")]
    CustomError { status: Status, message: String },
}
