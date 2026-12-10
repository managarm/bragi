#![no_std]

extern crate alloc;

mod error;

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

pub use error::{Error, Result};

/// Items that the generated code names but that are not in the `core` prelude.
#[doc(hidden)]
pub mod __private {
    pub use alloc::string::String;
    pub use alloc::vec::Vec;
}

#[doc(hidden)]
pub use array_init::array_init;

#[doc(hidden)]
pub trait Primitive: Sized {
    fn write(self, writer: &mut Writer<'_>) -> Result<()>;
    fn read(reader: &mut Reader<'_>) -> Result<Self>;
}

macro_rules! impl_primitive {
    ($($ty:ty),*) => {
        $(impl Primitive for $ty {
            fn write(self, writer: &mut Writer<'_>) -> Result<()> {
                let bytes = self.to_le_bytes();
                writer.write_all(&bytes)
            }

            fn read(reader: &mut Reader<'_>) -> Result<Self> {
                let mut bytes = [0; core::mem::size_of::<$ty>()];
                reader.read_exact(&mut bytes)?;
                Ok(Self::from_le_bytes(bytes))
            }
        })*
    };
}

impl_primitive!(u8, u16, u32, u64, usize, i8, i16, i32, i64, isize);

#[doc(hidden)]
pub struct Writer<'a> {
    data: &'a mut [u8],
    offset: usize,
}

#[doc(hidden)]
pub struct Reader<'a> {
    data: &'a [u8],
    offset: usize,
}

impl<'a> Writer<'a> {
    pub fn new(data: &'a mut [u8]) -> Self {
        Self { data, offset: 0 }
    }

    pub fn offset(&self) -> usize {
        self.offset
    }

    pub fn write_all(&mut self, buf: &[u8]) -> Result<()> {
        let end = self
            .offset
            .checked_add(buf.len())
            .filter(|&end| end <= self.data.len())
            .ok_or(Error::BufferTooSmall)?;

        self.data[self.offset..end].copy_from_slice(buf);
        self.offset = end;

        Ok(())
    }

    pub fn write_integer<T: Primitive>(&mut self, value: T) -> Result<()> {
        value.write(self)
    }

    pub fn write_string(&mut self, value: &str) -> Result<()> {
        let bytes = value.as_bytes();
        self.write_varint(bytes.len() as u64)?;
        self.write_all(bytes)
    }

    pub fn write_varint(&mut self, mut value: u64) -> Result<()> {
        let mut buffer = [0u8; 9];
        let mut length = 0;

        let data_bits = 64 - (value | 1).leading_zeros();
        let mut bytes = 1 + (data_bits.saturating_sub(1) / 7) as usize;

        if data_bits > 56 {
            buffer[length] = 0;
            length += 1;
            bytes = 8;
        } else {
            value = (2 * value + 1) << (bytes - 1);
        }

        for i in 0..bytes {
            buffer[length] = ((value >> (i * 8)) & 0xFF) as u8;
            length += 1;
        }

        self.write_all(&buffer[..length])
    }

    pub fn write_struct<S: Struct>(&mut self, value: &S) -> Result<()> {
        value.encode_body(self)
    }
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, offset: 0 }
    }

    pub fn offset(&self) -> u64 {
        self.offset as u64
    }

    /// Returns the number of bytes between the current offset and the end.
    pub fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.offset)
    }

    /// Sets the offset of the next read. Seeking past the end is not an error
    /// by itself, but nothing can be read from there.
    pub fn seek(&mut self, offset: u64) {
        self.offset = usize::try_from(offset).unwrap_or(usize::MAX);
    }

    fn take(&mut self, length: usize) -> Result<&'a [u8]> {
        let end = self
            .offset
            .checked_add(length)
            .filter(|&end| end <= self.data.len())
            .ok_or(Error::UnexpectedEof)?;
        let bytes = &self.data[self.offset..end];

        self.offset = end;

        Ok(bytes)
    }

    pub fn read_exact(&mut self, buf: &mut [u8]) -> Result<()> {
        buf.copy_from_slice(self.take(buf.len())?);
        Ok(())
    }

    pub fn read_integer<T: Primitive>(&mut self) -> Result<T> {
        T::read(self)
    }

    pub fn read_string(&mut self) -> Result<String> {
        // Take the bytes before allocating, such that a bogus length is
        // rejected instead of being passed to the allocator.
        let length = usize::try_from(self.read_varint()?).map_err(|_| Error::UnexpectedEof)?;
        let bytes = self.take(length)?;

        match core::str::from_utf8(bytes) {
            Ok(string) => Ok(String::from(string)),
            Err(_) => Err(Error::InvalidUtf8),
        }
    }

    pub fn read_varint(&mut self) -> Result<u64> {
        let mut bytes = [0u8; 9];

        self.read_exact(&mut bytes[..1])?;

        let mut n_bytes = if bytes[0] != 0 {
            bytes[0].trailing_zeros() as usize + 1
        } else {
            9
        };

        if n_bytes > 8 {
            n_bytes = 9;
        }

        if n_bytes > 1 {
            self.read_exact(&mut bytes[1..n_bytes])?;
        }

        let mut value: u64 = 0;
        let shift = if n_bytes < 9 { (8 - n_bytes) % 8 } else { 0 };

        for (i, byte) in bytes.iter().enumerate().skip(1) {
            value |= (*byte as u64) << ((i - 1) * 8);
        }

        value <<= shift;
        value |= (bytes[0] as u64) >> n_bytes;

        Ok(value)
    }

    pub fn read_struct<S: Struct>(&mut self, value: &mut S) -> Result<()> {
        value.decode_body(self)
    }
}

#[doc(hidden)]
pub trait Struct {
    fn size_of_body(&self) -> usize;

    fn encode_body(&self, writer: &mut Writer<'_>) -> Result<()>;
    fn decode_body(&mut self, reader: &mut Reader<'_>) -> Result<()>;
}

#[doc(hidden)]
pub trait Message {
    const MESSAGE_ID: u32;
    const HAS_TAIL: bool;
    const HEAD_SIZE: usize;

    fn size_of_head(&self) -> usize;
    fn size_of_tail(&self) -> usize;

    fn encode_head(&self, bytes: &mut [u8]) -> Result<()>;
    fn encode_tail(&self, bytes: &mut [u8]) -> Result<()>;

    fn decode_head(&mut self, bytes: &[u8]) -> Result<()>;
    fn decode_tail(&mut self, bytes: &[u8]) -> Result<()>;
}

/// The preamble of a message. It consists of the message ID
/// and the size of the encoded tail of the message.
#[derive(Debug, Clone, Copy)]
pub struct Preamble {
    id: u32,
    tail_size: u32,
}

impl Preamble {
    /// Creates a new [`Preamble`] with the given message ID and tail size.
    pub const fn new(id: u32, tail_size: u32) -> Self {
        Self { id, tail_size }
    }

    /// Returns the message ID of the message.
    pub const fn id(&self) -> u32 {
        self.id
    }

    /// Returns the size of the tail of the message.
    pub const fn tail_size(&self) -> u32 {
        self.tail_size
    }
}

#[doc(hidden)]
pub fn size_of_varint(value: u64) -> usize {
    let leading_zeroes = (value | 1).leading_zeros() as usize;
    let data_bits = u64::BITS as usize - leading_zeroes;
    let bytes = 1 + (data_bits - 1) / 7;

    if data_bits > 56 { 9 } else { bytes }
}

/// Reads the message preamble from the given buffer and returns the preamble.
pub fn preamble_from_bytes(bytes: &[u8]) -> Result<Preamble> {
    let mut reader = Reader::new(bytes);

    let id = reader.read_integer::<u32>()?;
    let tail_size = reader.read_integer::<u32>()?;

    Ok(Preamble::new(id, tail_size))
}

/// Reads the message head from the given buffer and returns the final message.
/// The message is default initialized before decoding the head.
pub fn head_from_bytes<M: Default + Message>(bytes: &[u8]) -> Result<M> {
    let mut message = M::default();

    message.decode_head(bytes)?;

    Ok(message)
}

/// Reads the message head and tail from the given buffers and returns the final message.
/// The message is default initialized before decoding the head and tail.
pub fn head_tail_from_bytes<M: Default + Message>(
    head_bytes: &[u8],
    tail_bytes: &[u8],
) -> Result<M> {
    let mut message = M::default();

    message.decode_head(head_bytes)?;
    message.decode_tail(tail_bytes)?;

    Ok(message)
}

/// Writes the preamble of a message to the start of the given buffer.
pub fn write_preamble(bytes: &mut [u8], preamble: Preamble) -> Result<()> {
    let mut writer = Writer::new(bytes);

    writer.write_integer(preamble.id())?;
    writer.write_integer(preamble.tail_size())?;

    Ok(())
}

/// Writes the message head to the start of the given buffer.
/// The buffer must hold at least [`Message::size_of_head`] bytes.
pub fn write_head<M: Message>(bytes: &mut [u8], message: &M) -> Result<()> {
    message.encode_head(bytes)
}

/// Writes the message head and tail to the start of the given buffers.
/// The buffers must hold at least [`Message::size_of_head`] and
/// [`Message::size_of_tail`] bytes, respectively.
pub fn write_head_tail<M: Message>(
    head_bytes: &mut [u8],
    tail_bytes: &mut [u8],
    message: &M,
) -> Result<()> {
    message.encode_head(head_bytes)?;
    message.encode_tail(tail_bytes)?;

    Ok(())
}

/// Write the message preamble to a temporary buffer and returns the written bytes.
pub fn preamble_to_bytes(preamble: &Preamble) -> Result<Vec<u8>> {
    let mut buffer = vec![0; 8];

    write_preamble(&mut buffer, *preamble).map(|_| buffer)
}

/// Writes the message head to a temporary buffer and returns the written bytes.
pub fn head_to_bytes<M: Message>(message: &M) -> Result<Vec<u8>> {
    let mut buffer = vec![0; message.size_of_head()];

    write_head(&mut buffer, message).map(|_| buffer)
}

/// Writes the message head and tail to temporary buffers and returns the written bytes
/// as a tuple of byte vectors.
pub fn head_tail_to_bytes<M: Message>(message: &M) -> Result<(Vec<u8>, Vec<u8>)> {
    let mut head_buffer = vec![0; message.size_of_head()];
    let mut tail_buffer = vec![0; message.size_of_tail()];

    write_head_tail(&mut head_buffer, &mut tail_buffer, message).map(|_| (head_buffer, tail_buffer))
}

#[macro_export]
#[doc(hidden)]
macro_rules! generate_enum {
    (
        $vis:vis enum $name:ident : $underlying:ty {
            $(
                $variant:ident = $value:expr
            ),*
            $(,)?
        }
    ) => {
        #[repr($underlying)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        $vis enum $name {
            $(
                $variant = $value,
            )*
        }

        impl ::core::convert::TryFrom<$underlying> for $name {
            type Error = $underlying;

            fn try_from(value: $underlying) -> ::core::result::Result<Self, Self::Error> {
                match value {
                    $(
                        $value => Ok($name::$variant),
                    )*
                    _ => Err(value),
                }
            }
        }
    }
}

#[macro_export]
#[doc(hidden)]
macro_rules! generate_consts {
    (
        $vis:vis enum $name:ident : $underlying:ty {
            $(
                $variant:ident = $value:expr
            ),*
            $(,)?
        }
    ) => {
        #[repr(transparent)]
        #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
        $vis struct $name($underlying);

        impl $name {
            $(
                pub const $variant: Self = Self($value);
            )*

            /// Returns the underlying value of the constant.
            pub const fn value(&self) -> $underlying {
                self.0
            }
        }

        impl ::core::convert::From<$underlying> for $name {
            fn from(value: $underlying) -> Self {
                Self(value)
            }
        }
    }
}

#[macro_export]
#[doc(hidden)]
macro_rules! generate_bitfield_enum {
    (
        $vis:vis enum $name:ident : $underlying:ty {
            $(
                $variant:ident = $value:expr
            ),*
            $(,)?
        }
    ) => {
        #[repr(transparent)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        $vis struct $name {
            bits: $underlying,
        }

        impl $name {
            $(
                pub const $variant: Self = Self { bits: $value };
            )*

            #[doc = concat!("Creates a new [`", stringify!($name), "`] with no bits set.")]
            pub const fn empty() -> Self {
                Self { bits: 0 }
            }

            #[doc = concat!("Creates a new [`", stringify!($name), "`] with the given bits set.")]
            #[doc = "# Safety"]
            #[doc = "This function is unsafe because it allows creating a bitfield with arbitrary bits set."]
            #[doc = "The caller must ensure that the bits are valid for the given bitfield."]
            pub const unsafe fn new(bits: $underlying) -> Self {
                Self { bits }
            }

            #[doc = concat!("Returns the bits of the [`", stringify!($name), "`].")]
            pub const fn bits(&self) -> $underlying {
                self.bits
            }

            #[doc = concat!("Checks if the given bits are set in the [`", stringify!($name), "`].")]
            pub const fn is_set(&self, other: Self) -> bool {
                (self.bits & other.bits) == other.bits
            }

            #[doc = concat!("Returns a new [`", stringify!($name), "`] with the given bits set.")]
            pub const fn set(&self, other: Self) -> Self {
                Self { bits: self.bits | other.bits }
            }

            #[doc = concat!("Returns a new [`", stringify!($name), "`] with the given bits cleared.")]
            pub const fn clear(&self, other: Self) -> Self {
                Self { bits: self.bits & !other.bits }
            }
        }

        impl ::core::ops::BitAnd for $name {
            type Output = Self;

            fn bitand(self, rhs: Self) -> Self::Output {
                Self { bits: self.bits & rhs.bits }
            }
        }

        impl ::core::ops::BitOr for $name {
            type Output = Self;

            fn bitor(self, rhs: Self) -> Self::Output {
                Self { bits: self.bits | rhs.bits }
            }
        }

        impl ::core::ops::BitXor for $name {
            type Output = Self;

            fn bitxor(self, rhs: Self) -> Self::Output {
                Self { bits: self.bits ^ rhs.bits }
            }
        }

        impl ::core::ops::Not for $name {
            type Output = Self;

            fn not(self) -> Self::Output {
                Self { bits: !self.bits }
            }
        }

        impl ::core::fmt::Display for $name {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                let mut first = true;
                for (bits, name) in [
                    $(
                        (Self::$variant, stringify!($variant))
                    ),*
                ] {
                    if self.is_set(bits) {
                        if !first {
                            write!(f, " | ")?;
                        }
                        write!(f, "{}", name)?;
                        first = false;
                    }
                }
                if first {
                    write!(f, "NONE")?;
                }
                Ok(())
            }
        }
    };
}

/// A macro to include generated bindings from the `OUT_DIR`.
///
/// The module declared by this macro will contain the generated bindings
/// and will be annotated with attributes to suppress warnings and lints.
#[macro_export]
macro_rules! include_binding {
    ($($vis:vis mod $mod_name:ident = $name:literal),* $(,)?) => {
        $(
            #[allow(clippy::all)]
            #[allow(dead_code)]
            #[allow(unused_imports)]
            #[allow(unused_mut)]
            #[allow(unused_variables)]
            $vis mod $mod_name {
                include!(concat!(env!("OUT_DIR"), "/", $name));
            }
        )*
    };
}
