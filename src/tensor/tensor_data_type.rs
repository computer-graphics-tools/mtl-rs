use objc2::{Encode, Encoding, RefEncode};

use crate::MTLDataType;

/// The possible data types for the elements of a tensor.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltensordatatype?language=objc)
///
/// Availability: macOS 26.0+, iOS 26.0+
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLTensorDataType(pub i64);

impl MTLTensorDataType {
    /// An invalid data type.
    pub const NONE: Self = Self(MTLDataType::NONE.0 as i64);
    /// A single-precision floating point data type.
    pub const FLOAT32: Self = Self(MTLDataType::FLOAT.0 as i64);
    /// A half-precision floating point data type.
    pub const FLOAT16: Self = Self(MTLDataType::HALF.0 as i64);
    /// A 16-bit floating point data type with 8 exponent bits, 7 mantissa bits, and 1 sign bit.
    pub const BFLOAT16: Self = Self(MTLDataType::BFLOAT.0 as i64);
    /// An 8-bit signed integer data type.
    pub const INT8: Self = Self(MTLDataType::CHAR.0 as i64);
    /// An 8-bit unsigned integer data type.
    pub const UINT8: Self = Self(MTLDataType::UCHAR.0 as i64);
    /// A 16-bit signed integer data type.
    pub const INT16: Self = Self(MTLDataType::SHORT.0 as i64);
    /// A 16-bit unsigned integer data type.
    pub const UINT16: Self = Self(MTLDataType::USHORT.0 as i64);
    /// A 32-bit signed integer data type.
    pub const INT32: Self = Self(MTLDataType::INT.0 as i64);
    /// A 32-bit unsigned integer data type.
    pub const UINT32: Self = Self(MTLDataType::UINT.0 as i64);
    /// A 4-bit signed integer data type.
    ///
    /// Availability: macOS 26.4+, iOS 26.4+
    pub const INT4: Self = Self(143);
    /// A 4-bit unsigned integer data type.
    ///
    /// Availability: macOS 26.4+, iOS 26.4+
    pub const UINT4: Self = Self(144);
    /// An 8-bit floating point data type with 8 exponent bits, 0 mantissa bits, and no sign bit.
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    pub const METAL_FLOAT8_UE8M0: Self = Self(145);
    /// A 2-bit unsigned integer data type.
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    pub const UINT2: Self = Self(149);
    /// A 2-bit signed integer data type.
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    pub const INT2: Self = Self(150);
    /// An 8-bit floating point data type with 5 exponent bits, 2 mantissa bits, and 1 sign bit.
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    pub const METAL_FLOAT8_E5M2: Self = Self(141);
    /// An 8-bit floating point data type with 4 exponent bits, 3 mantissa bits, and 1 sign bit.
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    pub const METAL_FLOAT8_E4M3: Self = Self(142);
    /// A 4-bit floating point data type with 2 exponent bits, 1 mantissa bit, and 1 sign bit.
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    pub const METAL_FLOAT4_E2M1: Self = Self(148);

    /// The size of one element in bits, or `None` for [`NONE`](Self::NONE) and unknown types.
    pub fn bits(self) -> Option<usize> {
        match self {
            Self::FLOAT32 | Self::INT32 | Self::UINT32 => Some(32),
            Self::FLOAT16 | Self::BFLOAT16 | Self::INT16 | Self::UINT16 => Some(16),
            Self::INT8 | Self::UINT8 | Self::METAL_FLOAT8_UE8M0 | Self::METAL_FLOAT8_E5M2 | Self::METAL_FLOAT8_E4M3 => {
                Some(8)
            },
            Self::INT4 | Self::UINT4 | Self::METAL_FLOAT4_E2M1 => Some(4),
            Self::INT2 | Self::UINT2 => Some(2),
            _ => None,
        }
    }
}

unsafe impl Encode for MTLTensorDataType {
    const ENCODING: Encoding = i64::ENCODING;
}

unsafe impl RefEncode for MTLTensorDataType {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
