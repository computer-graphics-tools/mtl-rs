use objc2::{Encode, Encoding, RefEncode};

/// The data formats that describe the organization and characteristics of individual pixels in a texture
/// (from `MTLPixelFormat`).
///
/// Availability: macOS 10.11+, iOS 8.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlpixelformat?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLPixelFormat(pub usize);

impl MTLPixelFormat {
    /// The default value of the pixel format; no valid format.
    pub const INVALID: Self = Self(0);

    // Normal 8 bit formats
    /// Ordinary format with one 8-bit normalized unsigned integer component, used as alpha.
    pub const A8_UNORM: Self = Self(1);

    /// Ordinary format with one 8-bit normalized unsigned integer component.
    pub const R8_UNORM: Self = Self(10);
    /// Ordinary format with one 8-bit normalized unsigned integer component with conversion between sRGB and
    /// linear space.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const R8_UNORM_SRGB: Self = Self(11);
    /// Ordinary format with one 8-bit normalized signed integer component.
    pub const R8_SNORM: Self = Self(12);
    /// Ordinary format with one 8-bit unsigned integer component.
    pub const R8_UINT: Self = Self(13);
    /// Ordinary format with one 8-bit signed integer component.
    pub const R8_SINT: Self = Self(14);

    // Normal 16 bit formats
    /// Ordinary format with one 16-bit normalized unsigned integer component.
    pub const R16_UNORM: Self = Self(20);
    /// Ordinary format with one 16-bit normalized signed integer component.
    pub const R16_SNORM: Self = Self(22);
    /// Ordinary format with one 16-bit unsigned integer component.
    pub const R16_UINT: Self = Self(23);
    /// Ordinary format with one 16-bit signed integer component.
    pub const R16_SINT: Self = Self(24);
    /// Ordinary format with one 16-bit floating-point component.
    pub const R16_FLOAT: Self = Self(25);

    /// Ordinary format with two 8-bit normalized unsigned integer components.
    pub const RG8_UNORM: Self = Self(30);
    /// Ordinary format with two 8-bit normalized unsigned integer components with conversion between sRGB and
    /// linear space.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const RG8_UNORM_SRGB: Self = Self(31);
    /// Ordinary format with two 8-bit normalized signed integer components.
    pub const RG8_SNORM: Self = Self(32);
    /// Ordinary format with two 8-bit unsigned integer components.
    pub const RG8_UINT: Self = Self(33);
    /// Ordinary format with two 8-bit signed integer components.
    pub const RG8_SINT: Self = Self(34);

    // Packed 16 bit formats
    /// Packed 16-bit format with normalized unsigned integer color components: 5 bits for blue, 6 bits for green,
    /// 5 bits for red.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const B5G6R5_UNORM: Self = Self(40);
    /// Packed 16-bit format with normalized unsigned integer color components: 5 bits each for BGR and 1 for alpha.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const A1BGR5_UNORM: Self = Self(41);
    /// Packed 16-bit format with normalized unsigned integer color components: 4 bits each for ABGR.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ABGR4_UNORM: Self = Self(42);
    /// Packed 16-bit format with normalized unsigned integer color components: 5 bits each for BGR and 1 for alpha.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const BGR5A1_UNORM: Self = Self(43);

    // Normal 24 bit formats
    /// An ordinary format with three components of 8-bit normalized, unsigned integer values in RGB order.
    ///
    /// You can apply this format only to a texture whose [`MTLTextureDescriptor::usage`](crate::MTLTextureDescriptor::usage)
    /// excludes [`MTLTextureUsage::SHADER_WRITE`](crate::MTLTextureUsage::SHADER_WRITE) and whose
    /// [`MTLTextureDescriptor::texture_type`](crate::MTLTextureDescriptor::texture_type) is
    /// [`MTLTextureType::TEXTURE_BUFFER`](crate::MTLTextureType::TEXTURE_BUFFER).
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    pub const RGB8_UNORM: Self = Self(45);
    /// An ordinary format with three components of 8-bit normalized, signed integer values in RGB order.
    ///
    /// Same texture restrictions as [`MTLPixelFormat::RGB8_UNORM`].
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    pub const RGB8_SNORM: Self = Self(46);
    /// An ordinary format with three components of 8-bit unsigned integer values in RGB order.
    ///
    /// Same texture restrictions as [`MTLPixelFormat::RGB8_UNORM`].
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    pub const RGB8_UINT: Self = Self(47);
    /// An ordinary format with three components of 8-bit signed integer values in RGB order.
    ///
    /// Same texture restrictions as [`MTLPixelFormat::RGB8_UNORM`].
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    pub const RGB8_SINT: Self = Self(48);

    // Normal 32 bit formats
    /// Ordinary format with one 32-bit unsigned integer component.
    pub const R32_UINT: Self = Self(53);
    /// Ordinary format with one 32-bit signed integer component.
    pub const R32_SINT: Self = Self(54);
    /// Ordinary format with one 32-bit floating-point component.
    pub const R32_FLOAT: Self = Self(55);

    /// Ordinary format with two 16-bit normalized unsigned integer components.
    pub const RG16_UNORM: Self = Self(60);
    /// Ordinary format with two 16-bit normalized signed integer components.
    pub const RG16_SNORM: Self = Self(62);
    /// Ordinary format with two 16-bit unsigned integer components.
    pub const RG16_UINT: Self = Self(63);
    /// Ordinary format with two 16-bit signed integer components.
    pub const RG16_SINT: Self = Self(64);
    /// Ordinary format with two 16-bit floating-point components.
    pub const RG16_FLOAT: Self = Self(65);

    /// Ordinary format with four 8-bit normalized unsigned integer components in RGBA order.
    pub const RGBA8_UNORM: Self = Self(70);
    /// Ordinary format with four 8-bit normalized unsigned integer components in RGBA order with conversion between
    /// sRGB and linear space.
    pub const RGBA8_UNORM_SRGB: Self = Self(71);
    /// Ordinary format with four 8-bit normalized signed integer components in RGBA order.
    pub const RGBA8_SNORM: Self = Self(72);
    /// Ordinary format with four 8-bit unsigned integer components in RGBA order.
    pub const RGBA8_UINT: Self = Self(73);
    /// Ordinary format with four 8-bit signed integer components in RGBA order.
    pub const RGBA8_SINT: Self = Self(74);

    /// Ordinary format with four 8-bit normalized unsigned integer components in BGRA order.
    pub const BGRA8_UNORM: Self = Self(80);
    /// Ordinary format with four 8-bit normalized unsigned integer components in BGRA order with conversion between
    /// sRGB and linear space.
    pub const BGRA8_UNORM_SRGB: Self = Self(81);

    // Packed 32 bit formats
    /// A 32-bit packed format with normalized unsigned integer components: 10 bits each for RGB and 2 for alpha.
    pub const RGB10A2_UNORM: Self = Self(90);
    /// A 32-bit packed format with unsigned integer components: 10 bits each for RGB and 2 for alpha.
    pub const RGB10A2_UINT: Self = Self(91);
    /// A 32-bit packed format with floating-point components: 11 bits each for red and green, 10 for blue.
    pub const RG11B10_FLOAT: Self = Self(92);
    /// A 32-bit packed format with floating-point RGB components that share a 5-bit exponent, with 9 bits of
    /// mantissa each.
    pub const RGB9E5_FLOAT: Self = Self(93);
    /// A 32-bit packed format with normalized unsigned integer components: 10 bits each for BGR and 2 for alpha.
    ///
    /// Availability: macOS 10.13+, iOS 11.0+
    pub const BGR10A2_UNORM: Self = Self(94);

    // Normal 48 bit formats
    /// An ordinary format with three components of 16-bit normalized, unsigned integer values in RGB order.
    ///
    /// Same texture restrictions as [`MTLPixelFormat::RGB8_UNORM`].
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    pub const RGB16_UNORM: Self = Self(95);
    /// An ordinary format with three components of 16-bit normalized, signed integer values in RGB order.
    ///
    /// Same texture restrictions as [`MTLPixelFormat::RGB8_UNORM`].
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    pub const RGB16_SNORM: Self = Self(96);
    /// An ordinary format with three components of 16-bit unsigned integer values in RGB order.
    ///
    /// Same texture restrictions as [`MTLPixelFormat::RGB8_UNORM`].
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    pub const RGB16_UINT: Self = Self(97);
    /// An ordinary format with three components of 16-bit signed integer values in RGB order.
    ///
    /// Same texture restrictions as [`MTLPixelFormat::RGB8_UNORM`].
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    pub const RGB16_SINT: Self = Self(98);
    /// An ordinary format with three components of 16-bit floating-point values in RGB order.
    ///
    /// Same texture restrictions as [`MTLPixelFormat::RGB8_UNORM`].
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    pub const RGB16_FLOAT: Self = Self(99);

    // Normal 64 bit formats
    /// Ordinary format with two 32-bit unsigned integer components.
    pub const RG32_UINT: Self = Self(103);
    /// Ordinary format with two 32-bit signed integer components.
    pub const RG32_SINT: Self = Self(104);
    /// Ordinary format with two 32-bit floating-point components.
    pub const RG32_FLOAT: Self = Self(105);

    /// Ordinary format with four 16-bit normalized unsigned integer components in RGBA order.
    pub const RGBA16_UNORM: Self = Self(110);
    /// Ordinary format with four 16-bit normalized signed integer components in RGBA order.
    pub const RGBA16_SNORM: Self = Self(112);
    /// Ordinary format with four 16-bit unsigned integer components in RGBA order.
    pub const RGBA16_UINT: Self = Self(113);
    /// Ordinary format with four 16-bit signed integer components in RGBA order.
    pub const RGBA16_SINT: Self = Self(114);
    /// Ordinary format with four 16-bit floating-point components in RGBA order.
    pub const RGBA16_FLOAT: Self = Self(115);

    // Normal 96 bit formats
    /// An ordinary format with three components of 32-bit unsigned integer values in RGB order.
    ///
    /// Same texture restrictions as [`MTLPixelFormat::RGB8_UNORM`].
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    pub const RGB32_UINT: Self = Self(120);
    /// An ordinary format with three components of 32-bit signed integer values in RGB order.
    ///
    /// Same texture restrictions as [`MTLPixelFormat::RGB8_UNORM`].
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    pub const RGB32_SINT: Self = Self(121);
    /// An ordinary format with three components of 32-bit floating-point values in RGB order.
    ///
    /// Same texture restrictions as [`MTLPixelFormat::RGB8_UNORM`].
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    pub const RGB32_FLOAT: Self = Self(122);

    // Normal 128 bit formats
    /// Ordinary format with four 32-bit unsigned integer components in RGBA order.
    pub const RGBA32_UINT: Self = Self(123);
    /// Ordinary format with four 32-bit signed integer components in RGBA order.
    pub const RGBA32_SINT: Self = Self(124);
    /// Ordinary format with four 32-bit floating-point components in RGBA order.
    pub const RGBA32_FLOAT: Self = Self(125);

    // Compressed formats: S3TC/DXT
    /// S3TC-compressed (BC1) format with RGBA components.
    ///
    /// Availability: macOS 10.11+, Mac Catalyst 13.0+, iOS 16.4+
    pub const BC1_RGBA: Self = Self(130);
    /// S3TC-compressed (BC1) format with RGBA components and conversion between sRGB and linear space.
    ///
    /// Availability: macOS 10.11+, Mac Catalyst 13.0+, iOS 16.4+
    pub const BC1_RGBA_SRGB: Self = Self(131);
    /// S3TC-compressed (BC2) format with RGBA components.
    ///
    /// Availability: macOS 10.11+, Mac Catalyst 13.0+, iOS 16.4+
    pub const BC2_RGBA: Self = Self(132);
    /// S3TC-compressed (BC2) format with RGBA components and conversion between sRGB and linear space.
    ///
    /// Availability: macOS 10.11+, Mac Catalyst 13.0+, iOS 16.4+
    pub const BC2_RGBA_SRGB: Self = Self(133);
    /// S3TC-compressed (BC3) format with RGBA components.
    ///
    /// Availability: macOS 10.11+, Mac Catalyst 13.0+, iOS 16.4+
    pub const BC3_RGBA: Self = Self(134);
    /// S3TC-compressed (BC3) format with RGBA components and conversion between sRGB and linear space.
    ///
    /// Availability: macOS 10.11+, Mac Catalyst 13.0+, iOS 16.4+
    pub const BC3_RGBA_SRGB: Self = Self(135);

    // RGTC
    /// RGTC-compressed (BC4) format with one normalized unsigned integer component.
    ///
    /// Availability: macOS 10.11+, Mac Catalyst 13.0+, iOS 16.4+
    pub const BC4_R_UNORM: Self = Self(140);
    /// RGTC-compressed (BC4) format with one normalized signed integer component.
    ///
    /// Availability: macOS 10.11+, Mac Catalyst 13.0+, iOS 16.4+
    pub const BC4_R_SNORM: Self = Self(141);
    /// RGTC-compressed (BC5) format with two normalized unsigned integer components.
    ///
    /// Availability: macOS 10.11+, Mac Catalyst 13.0+, iOS 16.4+
    pub const BC5_RG_UNORM: Self = Self(142);
    /// RGTC-compressed (BC5) format with two normalized signed integer components.
    ///
    /// Availability: macOS 10.11+, Mac Catalyst 13.0+, iOS 16.4+
    pub const BC5_RG_SNORM: Self = Self(143);

    // BPTC
    /// BPTC-compressed (BC6H) format with RGB signed floating-point components.
    ///
    /// Availability: macOS 10.11+, Mac Catalyst 13.0+, iOS 16.4+
    pub const BC6H_RGB_FLOAT: Self = Self(150);
    /// BPTC-compressed (BC6H) format with RGB unsigned floating-point components.
    ///
    /// Availability: macOS 10.11+, Mac Catalyst 13.0+, iOS 16.4+
    pub const BC6H_RGB_UFLOAT: Self = Self(151);
    /// BPTC-compressed (BC7) format with RGBA normalized unsigned integer components.
    ///
    /// Availability: macOS 10.11+, Mac Catalyst 13.0+, iOS 16.4+
    pub const BC7_RGBA_UNORM: Self = Self(152);
    /// BPTC-compressed (BC7) format with RGBA normalized unsigned integer components and conversion between sRGB and
    /// linear space.
    ///
    /// Availability: macOS 10.11+, Mac Catalyst 13.0+, iOS 16.4+
    pub const BC7_RGBA_UNORM_SRGB: Self = Self(153);

    // PVRTC
    /// PVRTC-compressed format with RGB components at 2 bits per pixel.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+; deprecated in macOS 15.0, Mac Catalyst 18.0, iOS 18.0
    #[deprecated(note = "use ASTC/ETC2/BC formats instead")]
    pub const PVRTC_RGB_2BPP: Self = Self(160);
    /// PVRTC-compressed format with RGB components at 2 bits per pixel and conversion between sRGB and linear space.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+; deprecated in macOS 15.0, Mac Catalyst 18.0, iOS 18.0
    #[deprecated(note = "use ASTC/ETC2/BC formats instead")]
    pub const PVRTC_RGB_2BPP_SRGB: Self = Self(161);
    /// PVRTC-compressed format with RGB components at 4 bits per pixel.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+; deprecated in macOS 15.0, Mac Catalyst 18.0, iOS 18.0
    #[deprecated(note = "use ASTC/ETC2/BC formats instead")]
    pub const PVRTC_RGB_4BPP: Self = Self(162);
    /// PVRTC-compressed format with RGB components at 4 bits per pixel and conversion between sRGB and linear space.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+; deprecated in macOS 15.0, Mac Catalyst 18.0, iOS 18.0
    #[deprecated(note = "use ASTC/ETC2/BC formats instead")]
    pub const PVRTC_RGB_4BPP_SRGB: Self = Self(163);
    /// PVRTC-compressed format with RGBA components at 2 bits per pixel.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+; deprecated in macOS 15.0, Mac Catalyst 18.0, iOS 18.0
    #[deprecated(note = "use ASTC/ETC2/BC formats instead")]
    pub const PVRTC_RGBA_2BPP: Self = Self(164);
    /// PVRTC-compressed format with RGBA components at 2 bits per pixel and conversion between sRGB and linear space.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+; deprecated in macOS 15.0, Mac Catalyst 18.0, iOS 18.0
    #[deprecated(note = "use ASTC/ETC2/BC formats instead")]
    pub const PVRTC_RGBA_2BPP_SRGB: Self = Self(165);
    /// PVRTC-compressed format with RGBA components at 4 bits per pixel.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+; deprecated in macOS 15.0, Mac Catalyst 18.0, iOS 18.0
    #[deprecated(note = "use ASTC/ETC2/BC formats instead")]
    pub const PVRTC_RGBA_4BPP: Self = Self(166);
    /// PVRTC-compressed format with RGBA components at 4 bits per pixel and conversion between sRGB and linear space.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+; deprecated in macOS 15.0, Mac Catalyst 18.0, iOS 18.0
    #[deprecated(note = "use ASTC/ETC2/BC formats instead")]
    pub const PVRTC_RGBA_4BPP_SRGB: Self = Self(167);

    // ETC2
    /// EAC-compressed format with one normalized unsigned integer component.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const EAC_R11_UNORM: Self = Self(170);
    /// EAC-compressed format with one normalized signed integer component.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const EAC_R11_SNORM: Self = Self(172);
    /// EAC-compressed format with two normalized unsigned integer components.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const EAC_RG11_UNORM: Self = Self(174);
    /// EAC-compressed format with two normalized signed integer components.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const EAC_RG11_SNORM: Self = Self(176);
    /// EAC-compressed format with four normalized unsigned integer components in RGBA order.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const EAC_RGBA8: Self = Self(178);
    /// EAC-compressed format with four normalized unsigned integer components in RGBA order and conversion between
    /// sRGB and linear space.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const EAC_RGBA8_SRGB: Self = Self(179);

    /// ETC2-compressed format with three normalized unsigned integer components in RGB order.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ETC2_RGB8: Self = Self(180);
    /// ETC2-compressed format with three normalized unsigned integer components in RGB order and conversion between
    /// sRGB and linear space.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ETC2_RGB8_SRGB: Self = Self(181);
    /// ETC2-compressed format with RGB components and a 1-bit alpha component.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ETC2_RGB8A1: Self = Self(182);
    /// ETC2-compressed format with RGB components, a 1-bit alpha component, and conversion between sRGB and linear
    /// space.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ETC2_RGB8A1_SRGB: Self = Self(183);

    // ASTC sRGB
    /// ASTC-compressed format with 4×4 block dimensions and conversion between sRGB and linear space.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_4X4_SRGB: Self = Self(186);
    /// ASTC-compressed format with 5×4 block dimensions and conversion between sRGB and linear space.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_5X4_SRGB: Self = Self(187);
    /// ASTC-compressed format with 5×5 block dimensions and conversion between sRGB and linear space.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_5X5_SRGB: Self = Self(188);
    /// ASTC-compressed format with 6×5 block dimensions and conversion between sRGB and linear space.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_6X5_SRGB: Self = Self(189);
    /// ASTC-compressed format with 6×6 block dimensions and conversion between sRGB and linear space.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_6X6_SRGB: Self = Self(190);
    /// ASTC-compressed format with 8×5 block dimensions and conversion between sRGB and linear space.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_8X5_SRGB: Self = Self(192);
    /// ASTC-compressed format with 8×6 block dimensions and conversion between sRGB and linear space.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_8X6_SRGB: Self = Self(193);
    /// ASTC-compressed format with 8×8 block dimensions and conversion between sRGB and linear space.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_8X8_SRGB: Self = Self(194);
    /// ASTC-compressed format with 10×5 block dimensions and conversion between sRGB and linear space.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_10X5_SRGB: Self = Self(195);
    /// ASTC-compressed format with 10×6 block dimensions and conversion between sRGB and linear space.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_10X6_SRGB: Self = Self(196);
    /// ASTC-compressed format with 10×8 block dimensions and conversion between sRGB and linear space.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_10X8_SRGB: Self = Self(197);
    /// ASTC-compressed format with 10×10 block dimensions and conversion between sRGB and linear space.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_10X10_SRGB: Self = Self(198);
    /// ASTC-compressed format with 12×10 block dimensions and conversion between sRGB and linear space.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_12X10_SRGB: Self = Self(199);
    /// ASTC-compressed format with 12×12 block dimensions and conversion between sRGB and linear space.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_12X12_SRGB: Self = Self(200);

    // ASTC LDR
    /// ASTC-compressed format with 4×4 block dimensions and low dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_4X4_LDR: Self = Self(204);
    /// ASTC-compressed format with 5×4 block dimensions and low dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_5X4_LDR: Self = Self(205);
    /// ASTC-compressed format with 5×5 block dimensions and low dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_5X5_LDR: Self = Self(206);
    /// ASTC-compressed format with 6×5 block dimensions and low dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_6X5_LDR: Self = Self(207);
    /// ASTC-compressed format with 6×6 block dimensions and low dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_6X6_LDR: Self = Self(208);
    /// ASTC-compressed format with 8×5 block dimensions and low dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_8X5_LDR: Self = Self(210);
    /// ASTC-compressed format with 8×6 block dimensions and low dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_8X6_LDR: Self = Self(211);
    /// ASTC-compressed format with 8×8 block dimensions and low dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_8X8_LDR: Self = Self(212);
    /// ASTC-compressed format with 10×5 block dimensions and low dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_10X5_LDR: Self = Self(213);
    /// ASTC-compressed format with 10×6 block dimensions and low dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_10X6_LDR: Self = Self(214);
    /// ASTC-compressed format with 10×8 block dimensions and low dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_10X8_LDR: Self = Self(215);
    /// ASTC-compressed format with 10×10 block dimensions and low dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_10X10_LDR: Self = Self(216);
    /// ASTC-compressed format with 12×10 block dimensions and low dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_12X10_LDR: Self = Self(217);
    /// ASTC-compressed format with 12×12 block dimensions and low dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 8.0+
    pub const ASTC_12X12_LDR: Self = Self(218);

    // ASTC HDR (High Dynamic Range)
    /// ASTC-compressed format with 4×4 block dimensions and high dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
    pub const ASTC_4X4_HDR: Self = Self(222);
    /// ASTC-compressed format with 5×4 block dimensions and high dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
    pub const ASTC_5X4_HDR: Self = Self(223);
    /// ASTC-compressed format with 5×5 block dimensions and high dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
    pub const ASTC_5X5_HDR: Self = Self(224);
    /// ASTC-compressed format with 6×5 block dimensions and high dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
    pub const ASTC_6X5_HDR: Self = Self(225);
    /// ASTC-compressed format with 6×6 block dimensions and high dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
    pub const ASTC_6X6_HDR: Self = Self(226);
    /// ASTC-compressed format with 8×5 block dimensions and high dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
    pub const ASTC_8X5_HDR: Self = Self(228);
    /// ASTC-compressed format with 8×6 block dimensions and high dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
    pub const ASTC_8X6_HDR: Self = Self(229);
    /// ASTC-compressed format with 8×8 block dimensions and high dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
    pub const ASTC_8X8_HDR: Self = Self(230);
    /// ASTC-compressed format with 10×5 block dimensions and high dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
    pub const ASTC_10X5_HDR: Self = Self(231);
    /// ASTC-compressed format with 10×6 block dimensions and high dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
    pub const ASTC_10X6_HDR: Self = Self(232);
    /// ASTC-compressed format with 10×8 block dimensions and high dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
    pub const ASTC_10X8_HDR: Self = Self(233);
    /// ASTC-compressed format with 10×10 block dimensions and high dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
    pub const ASTC_10X10_HDR: Self = Self(234);
    /// ASTC-compressed format with 12×10 block dimensions and high dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
    pub const ASTC_12X10_HDR: Self = Self(235);
    /// ASTC-compressed format with 12×12 block dimensions and high dynamic range.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
    pub const ASTC_12X12_HDR: Self = Self(236);

    // 422 YUV formats
    /// A pixel format where the red and green channels are subsampled horizontally.
    ///
    /// Two pixels are stored in 32 bits, with shared red and blue values, and unique green values. This format is
    /// equivalent to YUY2, YUYV, yuvs, or `GL_RGB_422_APPLE`/`GL_UNSIGNED_SHORT_8_8_REV_APPLE`. The component order,
    /// from lowest addressed byte to highest, is Y0, Cb, Y1, Cr. There is no implicit colorspace conversion from YUV
    /// to RGB, the shader will receive (Cr, Y, Cb, 1). 422 textures must have a width that is a multiple of 2, and can
    /// only be used for 2D non-mipmap textures. When sampling,
    /// [`MTLSamplerAddressMode::CLAMP_TO_EDGE`](crate::MTLSamplerAddressMode::CLAMP_TO_EDGE) is the only usable wrap mode.
    pub const GBGR422: Self = Self(240);
    /// A pixel format where the red and green channels are subsampled horizontally.
    ///
    /// Two pixels are stored in 32 bits, with shared red and blue values, and unique green values. This format is
    /// equivalent to UYVY, 2vuy, or `GL_RGB_422_APPLE`/`GL_UNSIGNED_SHORT_8_8_APPLE`. The component order, from
    /// lowest addressed byte to highest, is Cb, Y0, Cr, Y1. There is no implicit colorspace conversion from YUV to
    /// RGB, the shader will receive (Cr, Y, Cb, 1). 422 textures must have a width that is a multiple of 2, and can
    /// only be used for 2D non-mipmap textures. When sampling,
    /// [`MTLSamplerAddressMode::CLAMP_TO_EDGE`](crate::MTLSamplerAddressMode::CLAMP_TO_EDGE) is the only usable wrap mode.
    pub const BGRG422: Self = Self(241);

    // Depth
    /// A pixel format with one 16-bit normalized unsigned integer component, used for a depth render target.
    ///
    /// Availability: macOS 10.12+, iOS 13.0+
    pub const DEPTH16_UNORM: Self = Self(250);
    /// A pixel format with one 32-bit floating-point component, used for a depth render target.
    pub const DEPTH32_FLOAT: Self = Self(252);

    // Stencil
    /// A pixel format with an 8-bit unsigned integer component, used for a stencil render target.
    pub const STENCIL8: Self = Self(253);

    // Depth Stencil
    /// A 32-bit combined depth and stencil pixel format with a 24-bit normalized unsigned integer for depth and an
    /// 8-bit unsigned integer for stencil.
    ///
    /// Availability: macOS 10.11+, Mac Catalyst 13.0+; deprecated in macOS 27.0, Mac Catalyst 27.0; unavailable on iOS
    #[cfg(any(target_os = "macos", target_abi = "macabi"))]
    #[deprecated(note = "use DEPTH32_FLOAT_STENCIL8 instead")]
    pub const DEPTH24_UNORM_STENCIL8: Self = Self(255);
    /// A 40-bit combined depth and stencil pixel format with a 32-bit floating-point value for depth and an 8-bit
    /// unsigned integer for stencil.
    ///
    /// Availability: macOS 10.11+, iOS 9.0+
    pub const DEPTH32_FLOAT_STENCIL8: Self = Self(260);
    /// A stencil pixel format used to read the stencil value from a texture with a combined 32-bit depth and 8-bit
    /// stencil value.
    ///
    /// Availability: macOS 10.12+, iOS 10.0+
    pub const X32_STENCIL8: Self = Self(261);
    /// A stencil pixel format used to read the stencil value from a texture with a combined 24-bit depth and 8-bit
    /// stencil value.
    ///
    /// Availability: macOS 10.12+, Mac Catalyst 13.0+; deprecated in macOS 27.0, Mac Catalyst 27.0; unavailable on iOS
    #[cfg(any(target_os = "macos", target_abi = "macabi"))]
    #[deprecated(note = "use X32_STENCIL8 instead")]
    pub const X24_STENCIL8: Self = Self(262);

    // Special
    /// A placeholder for a pixel format that you specify later, when specializing a Metal 4 pipeline.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    pub const UNSPECIALIZED: Self = Self(263);

    // Extended XR formats
    /// A 64-bit extended-range pixel format with four fixed-point components in BGRA order: 10 bits each, stored
    /// in 16-bit containers.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 10.0+
    pub const BGRA10_XR: Self = Self(552);
    /// A 64-bit extended-range pixel format with four fixed-point components in BGRA order and conversion between
    /// sRGB and linear space.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 10.0+
    pub const BGRA10_XR_SRGB: Self = Self(553);
    /// A 32-bit extended-range pixel format with three fixed-point components of 10-bit blue, green, and red.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 10.0+
    pub const BGR10_XR: Self = Self(554);
    /// A 32-bit extended-range pixel format with three fixed-point components of 10-bit blue, green, and red, with
    /// conversion between sRGB and linear space.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 10.0+
    pub const BGR10_XR_SRGB: Self = Self(555);

    /// The row-linear CPU layout of this format as `(bytes_per_block, block_width, block_height)`.
    ///
    /// Uncompressed formats use 1×1 blocks. Returns `None` for formats without such a layout:
    /// [`INVALID`](Self::INVALID), [`UNSPECIALIZED`](Self::UNSPECIALIZED), PVRTC (whole-image block
    /// order), and combined depth-stencil formats and their stencil views (no single-plane CPU layout).
    pub fn bytes_per_block_and_block_size(self) -> Option<(usize, usize, usize)> {
        let layout = match self {
            Self::A8_UNORM
            | Self::R8_UNORM
            | Self::R8_UNORM_SRGB
            | Self::R8_SNORM
            | Self::R8_UINT
            | Self::R8_SINT
            | Self::STENCIL8 => (1, 1, 1),
            Self::R16_UNORM
            | Self::R16_SNORM
            | Self::R16_UINT
            | Self::R16_SINT
            | Self::R16_FLOAT
            | Self::RG8_UNORM
            | Self::RG8_UNORM_SRGB
            | Self::RG8_SNORM
            | Self::RG8_UINT
            | Self::RG8_SINT
            | Self::B5G6R5_UNORM
            | Self::A1BGR5_UNORM
            | Self::ABGR4_UNORM
            | Self::BGR5A1_UNORM
            | Self::DEPTH16_UNORM => (2, 1, 1),
            Self::RGB8_UNORM | Self::RGB8_SNORM | Self::RGB8_UINT | Self::RGB8_SINT => (3, 1, 1),
            Self::R32_UINT
            | Self::R32_SINT
            | Self::R32_FLOAT
            | Self::RG16_UNORM
            | Self::RG16_SNORM
            | Self::RG16_UINT
            | Self::RG16_SINT
            | Self::RG16_FLOAT
            | Self::RGBA8_UNORM
            | Self::RGBA8_UNORM_SRGB
            | Self::RGBA8_SNORM
            | Self::RGBA8_UINT
            | Self::RGBA8_SINT
            | Self::BGRA8_UNORM
            | Self::BGRA8_UNORM_SRGB
            | Self::RGB10A2_UNORM
            | Self::RGB10A2_UINT
            | Self::RG11B10_FLOAT
            | Self::RGB9E5_FLOAT
            | Self::BGR10A2_UNORM
            | Self::BGR10_XR
            | Self::BGR10_XR_SRGB
            | Self::DEPTH32_FLOAT => (4, 1, 1),
            Self::RGB16_UNORM | Self::RGB16_SNORM | Self::RGB16_UINT | Self::RGB16_SINT | Self::RGB16_FLOAT => {
                (6, 1, 1)
            },
            Self::RG32_UINT
            | Self::RG32_SINT
            | Self::RG32_FLOAT
            | Self::RGBA16_UNORM
            | Self::RGBA16_SNORM
            | Self::RGBA16_UINT
            | Self::RGBA16_SINT
            | Self::RGBA16_FLOAT
            | Self::BGRA10_XR
            | Self::BGRA10_XR_SRGB => (8, 1, 1),
            Self::RGB32_UINT | Self::RGB32_SINT | Self::RGB32_FLOAT => (12, 1, 1),
            Self::RGBA32_UINT | Self::RGBA32_SINT | Self::RGBA32_FLOAT => (16, 1, 1),
            Self::GBGR422 | Self::BGRG422 => (4, 2, 1),
            Self::BC1_RGBA
            | Self::BC1_RGBA_SRGB
            | Self::BC4_R_UNORM
            | Self::BC4_R_SNORM
            | Self::EAC_R11_UNORM
            | Self::EAC_R11_SNORM
            | Self::ETC2_RGB8
            | Self::ETC2_RGB8_SRGB
            | Self::ETC2_RGB8A1
            | Self::ETC2_RGB8A1_SRGB => (8, 4, 4),
            Self::BC2_RGBA
            | Self::BC2_RGBA_SRGB
            | Self::BC3_RGBA
            | Self::BC3_RGBA_SRGB
            | Self::BC5_RG_UNORM
            | Self::BC5_RG_SNORM
            | Self::BC6H_RGB_FLOAT
            | Self::BC6H_RGB_UFLOAT
            | Self::BC7_RGBA_UNORM
            | Self::BC7_RGBA_UNORM_SRGB
            | Self::EAC_RG11_UNORM
            | Self::EAC_RG11_SNORM
            | Self::EAC_RGBA8
            | Self::EAC_RGBA8_SRGB
            | Self::ASTC_4X4_SRGB
            | Self::ASTC_4X4_LDR
            | Self::ASTC_4X4_HDR => (16, 4, 4),
            Self::ASTC_5X4_SRGB | Self::ASTC_5X4_LDR | Self::ASTC_5X4_HDR => (16, 5, 4),
            Self::ASTC_5X5_SRGB | Self::ASTC_5X5_LDR | Self::ASTC_5X5_HDR => (16, 5, 5),
            Self::ASTC_6X5_SRGB | Self::ASTC_6X5_LDR | Self::ASTC_6X5_HDR => (16, 6, 5),
            Self::ASTC_6X6_SRGB | Self::ASTC_6X6_LDR | Self::ASTC_6X6_HDR => (16, 6, 6),
            Self::ASTC_8X5_SRGB | Self::ASTC_8X5_LDR | Self::ASTC_8X5_HDR => (16, 8, 5),
            Self::ASTC_8X6_SRGB | Self::ASTC_8X6_LDR | Self::ASTC_8X6_HDR => (16, 8, 6),
            Self::ASTC_8X8_SRGB | Self::ASTC_8X8_LDR | Self::ASTC_8X8_HDR => (16, 8, 8),
            Self::ASTC_10X5_SRGB | Self::ASTC_10X5_LDR | Self::ASTC_10X5_HDR => (16, 10, 5),
            Self::ASTC_10X6_SRGB | Self::ASTC_10X6_LDR | Self::ASTC_10X6_HDR => (16, 10, 6),
            Self::ASTC_10X8_SRGB | Self::ASTC_10X8_LDR | Self::ASTC_10X8_HDR => (16, 10, 8),
            Self::ASTC_10X10_SRGB | Self::ASTC_10X10_LDR | Self::ASTC_10X10_HDR => (16, 10, 10),
            Self::ASTC_12X10_SRGB | Self::ASTC_12X10_LDR | Self::ASTC_12X10_HDR => (16, 12, 10),
            Self::ASTC_12X12_SRGB | Self::ASTC_12X12_LDR | Self::ASTC_12X12_HDR => (16, 12, 12),
            // INVALID, UNSPECIALIZED, PVRTC_*, DEPTH32_FLOAT_STENCIL8, X32_STENCIL8, and the deprecated
            // DEPTH24_UNORM_STENCIL8 and X24_STENCIL8 (not named here to avoid the deprecation lint).
            _ => return None,
        };
        Some(layout)
    }
}

unsafe impl Encode for MTLPixelFormat {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLPixelFormat {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
