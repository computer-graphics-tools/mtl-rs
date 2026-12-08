use objc2::{Encode, Encoding, RefEncode};

/// How stage input attribute data is laid out in memory.
///
/// Availability: macOS 10.12+, iOS 10.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlattributeformat?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLAttributeFormat(pub usize);

impl MTLAttributeFormat {
    /// An invalid format.
    pub const INVALID: Self = Self(0);
    /// Two unsigned 8-bit integer components.
    pub const UCHAR2: Self = Self(1);
    /// Three unsigned 8-bit integer components.
    pub const UCHAR3: Self = Self(2);
    /// Four unsigned 8-bit integer components.
    pub const UCHAR4: Self = Self(3);
    /// Two signed 8-bit integer components.
    pub const CHAR2: Self = Self(4);
    /// Three signed 8-bit integer components.
    pub const CHAR3: Self = Self(5);
    /// Four signed 8-bit integer components.
    pub const CHAR4: Self = Self(6);
    /// Two unsigned 8-bit normalized integer components.
    pub const UCHAR2_NORMALIZED: Self = Self(7);
    /// Three unsigned 8-bit normalized integer components.
    pub const UCHAR3_NORMALIZED: Self = Self(8);
    /// Four unsigned 8-bit normalized integer components.
    pub const UCHAR4_NORMALIZED: Self = Self(9);
    /// Two signed 8-bit normalized integer components.
    pub const CHAR2_NORMALIZED: Self = Self(10);
    /// Three signed 8-bit normalized integer components.
    pub const CHAR3_NORMALIZED: Self = Self(11);
    /// Four signed 8-bit normalized integer components.
    pub const CHAR4_NORMALIZED: Self = Self(12);
    /// Two unsigned 16-bit integer components.
    pub const USHORT2: Self = Self(13);
    /// Three unsigned 16-bit integer components.
    pub const USHORT3: Self = Self(14);
    /// Four unsigned 16-bit integer components.
    pub const USHORT4: Self = Self(15);
    /// Two signed 16-bit integer components.
    pub const SHORT2: Self = Self(16);
    /// Three signed 16-bit integer components.
    pub const SHORT3: Self = Self(17);
    /// Four signed 16-bit integer components.
    pub const SHORT4: Self = Self(18);
    /// Two unsigned 16-bit normalized integer components.
    pub const USHORT2_NORMALIZED: Self = Self(19);
    /// Three unsigned 16-bit normalized integer components.
    pub const USHORT3_NORMALIZED: Self = Self(20);
    /// Four unsigned 16-bit normalized integer components.
    pub const USHORT4_NORMALIZED: Self = Self(21);
    /// Two signed 16-bit normalized integer components.
    pub const SHORT2_NORMALIZED: Self = Self(22);
    /// Three signed 16-bit normalized integer components.
    pub const SHORT3_NORMALIZED: Self = Self(23);
    /// Four signed 16-bit normalized integer components.
    pub const SHORT4_NORMALIZED: Self = Self(24);
    /// Two 16-bit floating-point components.
    pub const HALF2: Self = Self(25);
    /// Three 16-bit floating-point components.
    pub const HALF3: Self = Self(26);
    /// Four 16-bit floating-point components.
    pub const HALF4: Self = Self(27);
    /// One 32-bit floating-point component.
    pub const FLOAT: Self = Self(28);
    /// Two 32-bit floating-point components.
    pub const FLOAT2: Self = Self(29);
    /// Three 32-bit floating-point components.
    pub const FLOAT3: Self = Self(30);
    /// Four 32-bit floating-point components.
    pub const FLOAT4: Self = Self(31);
    /// One signed 32-bit integer component.
    pub const INT: Self = Self(32);
    /// Two signed 32-bit integer components.
    pub const INT2: Self = Self(33);
    /// Three signed 32-bit integer components.
    pub const INT3: Self = Self(34);
    /// Four signed 32-bit integer components.
    pub const INT4: Self = Self(35);
    /// One unsigned 32-bit integer component.
    pub const UINT: Self = Self(36);
    /// Two unsigned 32-bit integer components.
    pub const UINT2: Self = Self(37);
    /// Three unsigned 32-bit integer components.
    pub const UINT3: Self = Self(38);
    /// Four unsigned 32-bit integer components.
    pub const UINT4: Self = Self(39);
    /// Four signed normalized integer components packed into 10, 10, 10 and 2 bits.
    pub const INT1010102_NORMALIZED: Self = Self(40);
    /// Four unsigned normalized integer components packed into 10, 10, 10 and 2 bits.
    pub const UINT1010102_NORMALIZED: Self = Self(41);
    /// Four unsigned 8-bit normalized integer components in BGRA order.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    pub const UCHAR4_NORMALIZED_BGRA: Self = Self(42);
    /// One unsigned 8-bit integer component.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    pub const UCHAR: Self = Self(45);
    /// One signed 8-bit integer component.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    pub const CHAR: Self = Self(46);
    /// One unsigned 8-bit normalized integer component.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    pub const UCHAR_NORMALIZED: Self = Self(47);
    /// One signed 8-bit normalized integer component.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    pub const CHAR_NORMALIZED: Self = Self(48);
    /// One unsigned 16-bit integer component.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    pub const USHORT: Self = Self(49);
    /// One signed 16-bit integer component.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    pub const SHORT: Self = Self(50);
    /// One unsigned 16-bit normalized integer component.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    pub const USHORT_NORMALIZED: Self = Self(51);
    /// One signed 16-bit normalized integer component.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    pub const SHORT_NORMALIZED: Self = Self(52);
    /// One 16-bit floating-point component.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    pub const HALF: Self = Self(53);
    /// Three packed floating-point components of 11, 11 and 10 bits.
    ///
    /// Availability: macOS 14.0+, iOS 17.0+
    pub const FLOAT_RG11B10: Self = Self(54);
    /// Three packed floating-point components with 9-bit mantissas and a shared 5-bit exponent.
    ///
    /// Availability: macOS 14.0+, iOS 17.0+
    pub const FLOAT_RGB9E5: Self = Self(55);
}

unsafe impl Encode for MTLAttributeFormat {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLAttributeFormat {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
