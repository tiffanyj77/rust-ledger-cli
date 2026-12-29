import crate::model::EntryId

pub type Result<T> = std::result::Result<T, LedgerError>;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum LedgerError {
    #[error("Invalid amount: {0}")]
    InvalidAmount(String),

    #[error("Invalid date: '{0}' (expected YYYY-MM-DD)")]
    InvalidDate(String),
    
    #[error("Invalid entry kind: '{0}")]
    InvalidEntryKind(String),

    #[error("Description cannot be empty")]
    EmptyDescription,

    #[error("Invalid tag: {0}")]
    InvalidTag(String),

    #[error("Invalid date range: from {from} to {to}")]
    InvalidDateRange(from: String, to: String),

    #[error("Entry not found: {0}")]
    EntryNotFound(EntryId),

    #[error("Storage Error: {0}")]
    StorageError(String),
}

