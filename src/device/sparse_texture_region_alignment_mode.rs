use objc2::{Encode, Encoding, RefEncode};

/// The alignment used when converting a pixel region to a sparse tile region.
///
/// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlsparsetextureregionalignmentmode?language=objc)
#[repr(u64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLSparseTextureRegionAlignmentMode {
    /// Aligns the region outward to tile boundaries.
    Outward = 0,
    /// Aligns the region inward to tile boundaries.
    Inward = 1,
}

unsafe impl Encode for MTLSparseTextureRegionAlignmentMode {
    const ENCODING: Encoding = u64::ENCODING;
}

unsafe impl RefEncode for MTLSparseTextureRegionAlignmentMode {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
