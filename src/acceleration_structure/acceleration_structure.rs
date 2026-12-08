use objc2::extern_protocol;
use objc2_foundation::NSObjectProtocol;

use crate::{MTLResource, MTLResourceID};

extern_protocol!(
    /// A resource that stores a spatial acceleration structure for ray tracing.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlaccelerationstructure?language=objc)
    pub unsafe trait MTLAccelerationStructure: MTLResource + NSObjectProtocol {
        /// Size of the acceleration structure in bytes.
        #[unsafe(method(size))]
        #[unsafe(method_family = none)]
        fn size(&self) -> usize;

        /// Handle of the GPU resource suitable for storing in an argument buffer.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(gpuResourceID))]
        #[unsafe(method_family = none)]
        fn gpu_resource_id(&self) -> MTLResourceID;
    }
);
