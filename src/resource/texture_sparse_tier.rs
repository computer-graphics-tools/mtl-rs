use objc2::{Encode, Encoding, RefEncode};

/// Enumerates the different support levels for sparse textures (from `MTLTextureSparseTier`).
///
/// Availability: macOS 26.0+, iOS 26.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltexturesparsetier?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLTextureSparseTier(pub isize);

impl MTLTextureSparseTier {
    /// Indicates that the texture is not sparse.
    pub const NONE: Self = Self(0);
    /// Indicates support for sparse textures tier 1.
    ///
    /// Tier 1 sparse textures allow the following:
    /// - Partial memory backing at sparse tile granularity.
    /// - Defined behavior for accessing an unbacked texture region.
    /// - Shader feedback on texture access to determine memory backing.
    ///
    /// An unbacked texture region indicates a region within the texture that doesn't
    /// have memory backing at a given point in time. Accessing an unbacked texture
    /// region produces the following results:
    /// - Reading returns zero (transparent black) for pixel formats with an alpha (A) channel.
    /// - Reading returns zero in RGB and one in alpha (A) channels (opaque black) otherwise.
    /// - Writing produces no result.
    pub const TIER1: Self = Self(1);
    /// Indicates support for sparse textures tier 2.
    ///
    /// In addition to the guarantees tier 1 sparse textures provide,
    /// tier 2 sparse textures allow the following:
    /// - Obtain per-tile activity counters.
    pub const TIER2: Self = Self(2);
}

unsafe impl Encode for MTLTextureSparseTier {
    const ENCODING: Encoding = isize::ENCODING;
}

unsafe impl RefEncode for MTLTextureSparseTier {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
