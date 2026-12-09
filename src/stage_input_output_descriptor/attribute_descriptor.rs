use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use crate::MTLAttributeFormat;

extern_class!(
    /// The format and location of one stage input attribute.
    ///
    /// Availability: macOS 10.12+, iOS 10.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlattributedescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLAttributeDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLAttributeDescriptor {}
);

unsafe impl CopyingHelper for MTLAttributeDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLAttributeDescriptor {}
);

impl MTLAttributeDescriptor {
    extern_methods!(
        /// The format of the attribute data.
        #[unsafe(method(format))]
        #[unsafe(method_family = none)]
        pub fn format(&self) -> MTLAttributeFormat;

        /// Setter for [`format`][Self::format].
        #[unsafe(method(setFormat:))]
        #[unsafe(method_family = none)]
        pub fn set_format(
            &self,
            format: MTLAttributeFormat,
        );

        /// The byte offset of the attribute from the start of the element data.
        #[unsafe(method(offset))]
        #[unsafe(method_family = none)]
        pub fn offset(&self) -> usize;

        /// Setter for [`offset`][Self::offset].
        #[unsafe(method(setOffset:))]
        #[unsafe(method_family = none)]
        pub fn set_offset(
            &self,
            offset: usize,
        );

        /// The index of the buffer the attribute reads from.
        #[unsafe(method(bufferIndex))]
        #[unsafe(method_family = none)]
        pub fn buffer_index(&self) -> usize;

        /// Setter for [`buffer_index`][Self::buffer_index].
        #[unsafe(method(setBufferIndex:))]
        #[unsafe(method_family = none)]
        pub fn set_buffer_index(
            &self,
            buffer_index: usize,
        );
    );
}

/// Methods declared on superclass `NSObject`.
impl MTLAttributeDescriptor {
    extern_methods!(
        /// Initializes a newly allocated attribute descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates an attribute descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLAttributeDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        format: Option<MTLAttributeFormat>,
        offset: Option<usize>,
        buffer_index: Option<usize>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(format) = format {
            descriptor.set_format(format);
        }
        if let Some(offset) = offset {
            descriptor.set_offset(offset);
        }
        if let Some(buffer_index) = buffer_index {
            descriptor.set_buffer_index(buffer_index);
        }
        descriptor
    }
}
