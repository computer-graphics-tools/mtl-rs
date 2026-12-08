use objc2::{Encode, Encoding, RefEncode};

/// A handle to a GPU resource, used to bind resources to argument tables, navigate resource view
/// pools, and store resources in an argument buffer.
///
/// It represents a specific GPU resource. Modifying the texture or sampler ID it holds selects
/// individual resource views in a resource view pool.
///
/// Availability: macOS 13.0+, iOS 16.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlresourceid?language=objc)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MTLResourceID {
    /// The opaque 64-bit resource handle.
    pub _impl: u64,
}

unsafe impl Encode for MTLResourceID {
    const ENCODING: Encoding = Encoding::Struct("MTLResourceID", &[u64::ENCODING]);
}

unsafe impl RefEncode for MTLResourceID {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
