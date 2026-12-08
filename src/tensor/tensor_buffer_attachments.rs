use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use super::MTLTensorPlaneType;
use crate::MTLBuffer;

extern_class!(
    /// An object that associates each plane of a tensor with a buffer and byte offset for buffer-backed tensor creation.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltensorbufferattachments?language=objc)
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLTensorBufferAttachments;
);

extern_conformance!(
    unsafe impl NSCopying for MTLTensorBufferAttachments {}
);

unsafe impl CopyingHelper for MTLTensorBufferAttachments {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLTensorBufferAttachments {}
);

impl MTLTensorBufferAttachments {
    extern_methods!(
        /// Sets the buffer and byte offset to use as backing storage for the given plane.
        ///
        /// `offset` needs to be aligned to 128 bytes if the plane uses
        /// [`MTLTensorDataType::INT2`](crate::MTLTensorDataType::INT2),
        /// [`MTLTensorDataType::UINT2`](crate::MTLTensorDataType::UINT2),
        /// [`MTLTensorDataType::INT4`](crate::MTLTensorDataType::INT4),
        /// [`MTLTensorDataType::UINT4`](crate::MTLTensorDataType::UINT4),
        /// [`MTLTensorDataType::METAL_FLOAT4_E2M1`](crate::MTLTensorDataType::METAL_FLOAT4_E2M1),
        /// [`MTLTensorDataType::METAL_FLOAT8_E4M3`](crate::MTLTensorDataType::METAL_FLOAT8_E4M3),
        /// [`MTLTensorDataType::METAL_FLOAT8_E5M2`](crate::MTLTensorDataType::METAL_FLOAT8_E5M2), or
        /// [`MTLTensorDataType::METAL_FLOAT8_UE8M0`](crate::MTLTensorDataType::METAL_FLOAT8_UE8M0);
        /// otherwise it needs to be aligned to the size of the plane's data type in bytes.
        #[unsafe(method(setBuffer:offset:forPlane:))]
        #[unsafe(method_family = none)]
        pub fn set_buffer(
            &self,
            buffer: &ProtocolObject<dyn MTLBuffer>,
            offset: usize,
            plane: MTLTensorPlaneType,
        );

        /// Returns the buffer backing the given plane, or `None` if none has been set.
        #[unsafe(method(bufferForPlane:))]
        #[unsafe(method_family = none)]
        pub fn buffer(
            &self,
            plane: MTLTensorPlaneType,
        ) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>>;

        /// Returns the byte offset into the buffer for the given plane.
        #[unsafe(method(offsetForPlane:))]
        #[unsafe(method_family = none)]
        pub fn offset(
            &self,
            plane: MTLTensorPlaneType,
        ) -> usize;

        /// Empties the container of all its elements.
        #[unsafe(method(reset))]
        #[unsafe(method_family = none)]
        pub fn reset(&self);
    );
}

/// Methods declared on superclass `NSObject`.
impl MTLTensorBufferAttachments {
    extern_methods!(
        /// Initializes an allocated, empty attachments object.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates an empty attachments object.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}
