/// The error returned by encoding and decoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Error {
    /// The input ended in the middle of the message.
    UnexpectedEof,
    /// The output buffer is too small for the message.
    BufferTooSmall,
    /// The head of the message is larger than its declared head size.
    HeadTooLarge,
    /// The message has a different ID than the type that it is decoded as.
    InvalidMessageId,
    /// The message contains a tag that its type does not have.
    UnknownTag,
    /// An array is longer than its declared size.
    ArrayTooLong,
    /// A value does not correspond to any variant of its enum.
    InvalidEnumValue,
    /// A string is not valid UTF-8.
    InvalidUtf8,
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::UnexpectedEof => "unexpected end of message",
            Self::BufferTooSmall => "buffer is too small for the message",
            Self::HeadTooLarge => "head is larger than the declared head size",
            Self::InvalidMessageId => "invalid message ID",
            Self::UnknownTag => "unknown tag",
            Self::ArrayTooLong => "array is longer than its declared size",
            Self::InvalidEnumValue => "invalid enum value",
            Self::InvalidUtf8 => "invalid UTF-8 string",
        })
    }
}

impl core::error::Error for Error {}

pub type Result<T> = core::result::Result<T, Error>;
