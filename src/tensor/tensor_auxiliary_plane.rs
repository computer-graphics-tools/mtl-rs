use objc2::{extern_protocol, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::NSObjectProtocol;

use super::{MTLTensorDataType, MTLTensorExtents, MTLTensorPlaneType};
use crate::MTLBuffer;

extern_protocol!(
    /// A type that represents the configuration and storage of an auxiliary plane in a multi-plane tensor.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltensorauxiliaryplane?language=objc)
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    ///
    /// # Safety
    ///
    /// Implementors must be valid Objective-C objects that conform to the
    /// `MTLTensorAuxiliaryPlane` protocol.
    ///
    /// # Thread safety
    ///
    /// Apple does not declare this protocol `Sendable`, but its interface is read-only, so these
    /// bindings declare `Send + Sync`.
    pub unsafe trait MTLTensorAuxiliaryPlane: NSObjectProtocol + Send + Sync {
        /// The data format of all elements in the plane.
        #[unsafe(method(dataType))]
        #[unsafe(method_family = none)]
        fn data_type(&self) -> MTLTensorDataType;

        /// The number of data plane elements that correspond to one element in this auxiliary plane.
        #[unsafe(method(blockFactors))]
        #[unsafe(method_family = none)]
        fn block_factors(&self) -> Retained<MTLTensorExtents>;

        /// The buffer that provides the underlying storage for this plane.
        ///
        /// Returns `None` if no buffer was provided at initialization.
        #[unsafe(method(buffer))]
        #[unsafe(method_family = none)]
        fn buffer(&self) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>>;

        /// The byte offset into [`buffer`](Self::buffer) where this plane's data begins.
        ///
        /// Zero if no buffer was provided at initialization.
        #[unsafe(method(bufferOffset))]
        #[unsafe(method_family = none)]
        fn buffer_offset(&self) -> usize;

        /// The type of information this plane stores.
        #[unsafe(method(planeType))]
        #[unsafe(method_family = none)]
        fn plane_type(&self) -> MTLTensorPlaneType;
    }
);
