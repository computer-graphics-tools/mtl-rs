use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSObjectProtocol, NSString};

use crate::{MTLDevice, MTLResourceID};

extern_protocol!(
    /// An immutable collection of sampler state compiled for a single device.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlsamplerstate?language=objc)
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtlsamplerstate):
    ///
    /// > `protocol MTLSamplerState : NSObjectProtocol, Sendable`
    ///
    /// The `Send` and `Sync` bounds rely on this guarantee.
    pub unsafe trait MTLSamplerState: NSObjectProtocol + Send + Sync {
        /// The device this resource was created against. This resource can only be used with this device.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+
        #[unsafe(method(device))]
        #[unsafe(method_family = none)]
        fn device(&self) -> Retained<ProtocolObject<dyn MTLDevice>>;

        /// Handle of the GPU resource suitable for storing in an argument buffer.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(gpuResourceID))]
        #[unsafe(method_family = none)]
        fn gpu_resource_id(&self) -> MTLResourceID;
    }
);

/// Rust-native accessors for [`MTLSamplerState`] properties that use Foundation types.
///
/// Availability: macOS 10.11+, iOS 8.0+
pub trait MTLSamplerStateExt: MTLSamplerState + Message {
    /// A string to help identify this object.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    fn label(&self) -> Option<String>
    where
        Self: Sized,
    {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        label.map(|label| label.to_string())
    }
}

impl<T: MTLSamplerState + Message> MTLSamplerStateExt for T {}
