use objc2::{Encode, Encoding, RefEncode};

/// An enumeration of the different data types in Metal.
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtldatatype?language=objc)
///
/// Availability: macOS 10.11+, iOS 8.0+
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLDataType(pub u64);

impl MTLDataType {
    /// Represents no data type.
    pub const NONE: Self = Self(0);

    /// Represents a struct data type.
    pub const STRUCT: Self = Self(1);
    /// Represents an array data type.
    pub const ARRAY: Self = Self(2);

    /// A single floating-point value.
    pub const FLOAT: Self = Self(3);
    /// A vector of two floating-point values.
    pub const FLOAT2: Self = Self(4);
    /// A vector of three floating-point values.
    pub const FLOAT3: Self = Self(5);
    /// A vector of four floating-point values.
    pub const FLOAT4: Self = Self(6);

    /// A 2x2 floating-point matrix.
    pub const FLOAT2X2: Self = Self(7);
    /// A 2x3 floating-point matrix.
    pub const FLOAT2X3: Self = Self(8);
    /// A 2x4 floating-point matrix.
    pub const FLOAT2X4: Self = Self(9);

    /// A 3x2 floating-point matrix.
    pub const FLOAT3X2: Self = Self(10);
    /// A 3x3 floating-point matrix.
    pub const FLOAT3X3: Self = Self(11);
    /// A 3x4 floating-point matrix.
    pub const FLOAT3X4: Self = Self(12);

    /// A 4x2 floating-point matrix.
    pub const FLOAT4X2: Self = Self(13);
    /// A 4x3 floating-point matrix.
    pub const FLOAT4X3: Self = Self(14);
    /// A 4x4 floating-point matrix.
    pub const FLOAT4X4: Self = Self(15);

    /// A single half-precision floating-point value.
    pub const HALF: Self = Self(16);
    /// A vector of two half-precision floating-point values.
    pub const HALF2: Self = Self(17);
    /// A vector of three half-precision floating-point values.
    pub const HALF3: Self = Self(18);
    /// A vector of four half-precision floating-point values.
    pub const HALF4: Self = Self(19);

    /// A 2x2 half-precision floating-point matrix.
    pub const HALF2X2: Self = Self(20);
    /// A 2x3 half-precision floating-point matrix.
    pub const HALF2X3: Self = Self(21);
    /// A 2x4 half-precision floating-point matrix.
    pub const HALF2X4: Self = Self(22);

    /// A 3x2 half-precision floating-point matrix.
    pub const HALF3X2: Self = Self(23);
    /// A 3x3 half-precision floating-point matrix.
    pub const HALF3X3: Self = Self(24);
    /// A 3x4 half-precision floating-point matrix.
    pub const HALF3X4: Self = Self(25);

    /// A 4x2 half-precision floating-point matrix.
    pub const HALF4X2: Self = Self(26);
    /// A 4x3 half-precision floating-point matrix.
    pub const HALF4X3: Self = Self(27);
    /// A 4x4 half-precision floating-point matrix.
    pub const HALF4X4: Self = Self(28);

    /// A single signed integer value.
    pub const INT: Self = Self(29);
    /// A vector of two signed integer values.
    pub const INT2: Self = Self(30);
    /// A vector of three signed integer values.
    pub const INT3: Self = Self(31);
    /// A vector of four signed integer values.
    pub const INT4: Self = Self(32);

    /// A single unsigned integer value.
    pub const UINT: Self = Self(33);
    /// A vector of two unsigned integer values.
    pub const UINT2: Self = Self(34);
    /// A vector of three unsigned integer values.
    pub const UINT3: Self = Self(35);
    /// A vector of four unsigned integer values.
    pub const UINT4: Self = Self(36);

    /// A single 16-bit signed integer value.
    pub const SHORT: Self = Self(37);
    /// A vector of two 16-bit signed integer values.
    pub const SHORT2: Self = Self(38);
    /// A vector of three 16-bit signed integer values.
    pub const SHORT3: Self = Self(39);
    /// A vector of four 16-bit signed integer values.
    pub const SHORT4: Self = Self(40);

    /// A single 16-bit unsigned integer value.
    pub const USHORT: Self = Self(41);
    /// A vector of two 16-bit unsigned integer values.
    pub const USHORT2: Self = Self(42);
    /// A vector of three 16-bit unsigned integer values.
    pub const USHORT3: Self = Self(43);
    /// A vector of four 16-bit unsigned integer values.
    pub const USHORT4: Self = Self(44);

    /// A single signed character value.
    pub const CHAR: Self = Self(45);
    /// A vector of two signed character values.
    pub const CHAR2: Self = Self(46);
    /// A vector of three signed character values.
    pub const CHAR3: Self = Self(47);
    /// A vector of four signed character values.
    pub const CHAR4: Self = Self(48);

    /// A single unsigned character value.
    pub const UCHAR: Self = Self(49);
    /// A vector of two unsigned character values.
    pub const UCHAR2: Self = Self(50);
    /// A vector of three unsigned character values.
    pub const UCHAR3: Self = Self(51);
    /// A vector of four unsigned character values.
    pub const UCHAR4: Self = Self(52);

    /// A single boolean value.
    pub const BOOL: Self = Self(53);
    /// A vector of two boolean values.
    pub const BOOL2: Self = Self(54);
    /// A vector of three boolean values.
    pub const BOOL3: Self = Self(55);
    /// A vector of four boolean values.
    pub const BOOL4: Self = Self(56);

    /// A data type corresponding to a texture object.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    pub const TEXTURE: Self = Self(58);
    /// A data type corresponding to a sampler state object.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    pub const SAMPLER: Self = Self(59);
    /// A data type corresponding to a pointer.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    pub const POINTER: Self = Self(60);

    /// Image block: unsigned 8-bit red channel normalized to [0-1].
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    pub const R8_UNORM: Self = Self(62);
    /// Image block: signed 8-bit red channel normalized to [0-1].
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    pub const R8_SNORM: Self = Self(63);
    /// Image block: unsigned 16-bit red channel normalized to [0-1].
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    pub const R16_UNORM: Self = Self(64);
    /// Image block: signed 16-bit red channel normalized to [0-1].
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    pub const R16_SNORM: Self = Self(65);
    /// Image block: unsigned 8-bit RG channels normalized to [0-1].
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    pub const RG8_UNORM: Self = Self(66);
    /// Image block: signed 8-bit RG channels normalized to [0-1].
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    pub const RG8_SNORM: Self = Self(67);
    /// Image block: unsigned 16-bit RG channels normalized to [0-1].
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    pub const RG16_UNORM: Self = Self(68);
    /// Image block: signed 16-bit RG channels normalized to [0-1].
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    pub const RG16_SNORM: Self = Self(69);
    /// Image block: four unsigned 8-bit channels normalized to [0-1].
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    pub const RGBA8_UNORM: Self = Self(70);
    /// Image block: RGBA8Unorm with sRGB.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    pub const RGBA8_UNORM_SRGB: Self = Self(71);
    /// Image block: four signed 8-bit channels normalized to [0-1].
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    pub const RGBA8_SNORM: Self = Self(72);
    /// Image block: four unsigned 16-bit channels normalized to [0-1].
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    pub const RGBA16_UNORM: Self = Self(73);
    /// Image block: four signed 16-bit channels normalized to [0-1].
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    pub const RGBA16_SNORM: Self = Self(74);
    /// Image block: three 10-bit unsigned channels and one 2-bit unsigned alpha channel.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    pub const RGB10A2_UNORM: Self = Self(75);
    /// Image block: two 11-bit float channels, one 10-bit float blue channel.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    pub const RG11B10_FLOAT: Self = Self(76);
    /// Image block: three 9-bit float channels, one 5-bit float exponent.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 11.0+, tvOS 14.5+
    pub const RGB9E5_FLOAT: Self = Self(77);

    /// Render pipeline state object.
    ///
    /// Availability: macOS 10.14+, iOS 13.0+
    pub const RENDER_PIPELINE: Self = Self(78);
    /// Compute pipeline state object.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+
    pub const COMPUTE_PIPELINE: Self = Self(79);
    /// Indirect command buffer object.
    ///
    /// Availability: macOS 10.14+, iOS 12.0+
    pub const INDIRECT_COMMAND_BUFFER: Self = Self(80);

    /// A signed long integer value.
    ///
    /// Availability: macOS 12.0+, iOS 14.0+
    pub const LONG: Self = Self(81);
    /// A vector of two signed long integer values.
    ///
    /// Availability: macOS 12.0+, iOS 14.0+
    pub const LONG2: Self = Self(82);
    /// A vector of three signed long integer values.
    ///
    /// Availability: macOS 12.0+, iOS 14.0+
    pub const LONG3: Self = Self(83);
    /// A vector of four signed long integer values.
    ///
    /// Availability: macOS 12.0+, iOS 14.0+
    pub const LONG4: Self = Self(84);

    /// An unsigned long integer value.
    ///
    /// Availability: macOS 12.0+, iOS 14.0+
    pub const ULONG: Self = Self(85);
    /// A vector of two unsigned long integer values.
    ///
    /// Availability: macOS 12.0+, iOS 14.0+
    pub const ULONG2: Self = Self(86);
    /// A vector of three unsigned long integer values.
    ///
    /// Availability: macOS 12.0+, iOS 14.0+
    pub const ULONG3: Self = Self(87);
    /// A vector of four unsigned long integer values.
    ///
    /// Availability: macOS 12.0+, iOS 14.0+
    pub const ULONG4: Self = Self(88);

    /// A visible function table object.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    pub const VISIBLE_FUNCTION_TABLE: Self = Self(115);
    /// An intersection function table object.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    pub const INTERSECTION_FUNCTION_TABLE: Self = Self(116);
    /// A primitive acceleration structure.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    pub const PRIMITIVE_ACCELERATION_STRUCTURE: Self = Self(117);
    /// An instance acceleration structure.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    pub const INSTANCE_ACCELERATION_STRUCTURE: Self = Self(118);

    /// A single BFloat value.
    ///
    /// Availability: macOS 14.0+, iOS 17.0+
    pub const BFLOAT: Self = Self(121);
    /// A vector of two BFloat values.
    ///
    /// Availability: macOS 14.0+, iOS 17.0+
    pub const BFLOAT2: Self = Self(122);
    /// A vector of three BFloat values.
    ///
    /// Availability: macOS 14.0+, iOS 17.0+
    pub const BFLOAT3: Self = Self(123);
    /// A vector of four BFloat values.
    ///
    /// Availability: macOS 14.0+, iOS 17.0+
    pub const BFLOAT4: Self = Self(124);

    /// A depth-stencil state object.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    pub const DEPTH_STENCIL_STATE: Self = Self(139);

    /// A machine learning tensor.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    pub const TENSOR: Self = Self(140);
}

unsafe impl Encode for MTLDataType {
    const ENCODING: Encoding = u64::ENCODING;
}

unsafe impl RefEncode for MTLDataType {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
