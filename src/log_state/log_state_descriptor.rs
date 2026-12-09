use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use crate::MTLLogLevel;

extern_class!(
    /// Configures a new [`MTLLogState`](crate::MTLLogState).
    ///
    /// Availability: macOS 15.0+, iOS 18.0+
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLLogStateDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLLogStateDescriptor {}
);

unsafe impl CopyingHelper for MTLLogStateDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLLogStateDescriptor {}
);

impl MTLLogStateDescriptor {
    extern_methods!(
        /// The minimum level of the logs that will be printed.
        ///
        /// The GPU skips all logs with a lower level.
        #[unsafe(method(level))]
        #[unsafe(method_family = none)]
        pub fn level(&self) -> MTLLogLevel;

        /// Sets the minimum level of the logs that will be printed.
        #[unsafe(method(setLevel:))]
        #[unsafe(method_family = none)]
        pub fn set_level(
            &self,
            level: MTLLogLevel,
        );

        /// The size of the buffer where the GPU stores the logging content from shaders.
        ///
        /// The minimum value is 1 KB.
        #[unsafe(method(bufferSize))]
        #[unsafe(method_family = none)]
        pub fn buffer_size(&self) -> isize;

        /// Sets the size of the buffer where the GPU stores the logging content from shaders.
        #[unsafe(method(setBufferSize:))]
        #[unsafe(method_family = none)]
        pub fn set_buffer_size(
            &self,
            buffer_size: isize,
        );
    );
}

impl MTLLogStateDescriptor {
    extern_methods!(
        /// Initializes an allocated descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLLogStateDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        level: Option<MTLLogLevel>,
        buffer_size: Option<isize>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(level) = level {
            descriptor.set_level(level);
        }
        if let Some(buffer_size) = buffer_size {
            descriptor.set_buffer_size(buffer_size);
        }
        descriptor
    }
}
