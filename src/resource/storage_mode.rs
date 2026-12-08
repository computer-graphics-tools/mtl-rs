use objc2::{Encode, Encoding, RefEncode};

/// Describes location and CPU mapping of a texture resource (from `MTLStorageMode`).
///
/// Availability: macOS 10.11+, iOS 9.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlstoragemode?language=objc)
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTLStorageMode(pub usize);

impl MTLStorageMode {
    /// In this mode, CPU and device will nominally both use the same underlying memory
    /// when accessing the contents of the resource. However, coherency is only guaranteed
    /// at command buffer boundaries to minimize the required flushing of CPU and GPU caches.
    /// This is the default storage mode for iOS textures.
    pub const SHARED: Self = Self(0);

    /// This mode relaxes the coherency requirements and requires that the developer make explicit
    /// requests to maintain coherency between a CPU and GPU version of the resource.
    /// In order for CPU to access up-to-date GPU results, a blit synchronization must be completed
    /// (see the synchronize methods of [`MTLBlitCommandEncoder`](crate::MTLBlitCommandEncoder)). Blit overhead is only incurred if GPU
    /// has modified the resource. This is the default storage mode for macOS textures.
    ///
    /// Availability: macOS 10.11+, Mac Catalyst 13.0+; deprecated in macOS 27.0, Mac Catalyst 27.0; unavailable on iOS
    #[cfg(any(target_os = "macos", target_abi = "macabi"))]
    #[deprecated(note = "managed storage has no effect on Apple Silicon; use SHARED")]
    pub const MANAGED: Self = Self(1);

    /// This mode allows the resource data to be kept entirely to GPU (or driver) private memory
    /// that will never be accessed by the CPU directly, so no coherency of any kind must be maintained.
    pub const PRIVATE: Self = Self(2);

    /// This mode allows creation of resources that do not have a GPU or CPU memory backing, but do have
    /// on-chip storage for TBDR devices. The contents of the on-chip storage is undefined and does not
    /// persist, but its configuration is controlled by the [`MTLTextureDescriptor`](crate::MTLTextureDescriptor). Resources created
    /// with Memoryless storage don't have an IOAccelResource at any point in their lifetime. The only way
    /// to populate such a resource is to perform rendering operations on it. Blit operations are disallowed.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 10.0+
    pub const MEMORYLESS: Self = Self(3);
}

unsafe impl Encode for MTLStorageMode {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTLStorageMode {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
