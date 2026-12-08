use objc2::{Encode, Encoding, RefEncode};

/// The type of mapping operation for a sparse texture.
///
/// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+, tvOS 16.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlsparsetexturemappingmode?language=objc)
#[repr(u64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLSparseTextureMappingMode {
    /// Maps memory pages to the region.
    Map = 0,
    /// Unmaps memory pages from the region.
    Unmap = 1,
}

unsafe impl Encode for MTLSparseTextureMappingMode {
    const ENCODING: Encoding = u64::ENCODING;
}

unsafe impl RefEncode for MTLSparseTextureMappingMode {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
