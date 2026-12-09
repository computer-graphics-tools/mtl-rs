use objc2::{extern_class, extern_conformance, extern_methods, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{CopyingHelper, NSCopying, NSObject, NSObjectProtocol};

use crate::*;

extern_class!(
    /// Options to configure a command buffer before encoding work into it.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4commandbufferoptions?language=objc)
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTL4CommandBufferOptions;
);

extern_conformance!(
    unsafe impl NSCopying for MTL4CommandBufferOptions {}
);

unsafe impl CopyingHelper for MTL4CommandBufferOptions {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTL4CommandBufferOptions {}
);

impl MTL4CommandBufferOptions {
    extern_methods!(
        /// Creates command buffer options with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;

        /// Contains information related to shader logging.
        ///
        /// To enable shader logging, call [`MTL4CommandBuffer::begin_command_buffer_with_options`] with
        /// options whose log state is a [`MTLLogState`] rather than `None`.
        ///
        /// Shader functions log messages until the command buffer ends.
        #[unsafe(method(logState))]
        #[unsafe(method_family = none)]
        pub fn log_state(&self) -> Option<Retained<ProtocolObject<dyn MTLLogState>>>;

        /// Sets the [`log_state`][Self::log_state].
        #[unsafe(method(setLogState:))]
        #[unsafe(method_family = none)]
        pub fn set_log_state(
            &self,
            log_state: Option<&ProtocolObject<dyn MTLLogState>>,
        );
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTL4CommandBufferOptions {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(log_state: Option<&ProtocolObject<dyn MTLLogState>>) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(log_state) = log_state {
            descriptor.set_log_state(Some(log_state));
        }
        descriptor
    }
}
