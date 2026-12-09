use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

#[cfg(feature = "bon")]
use crate::MTLVertexBufferLayoutDescriptor;
use crate::{MTLVertexBufferLayoutDescriptorArray, MTLVertexFormat};

extern_class!(
    /// Describes how vertex data in buffers maps to the attributes of a vertex function.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlvertexdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLVertexDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLVertexDescriptor {}
);

unsafe impl CopyingHelper for MTLVertexDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLVertexDescriptor {}
);

impl MTLVertexDescriptor {
    extern_methods!(
        /// The layouts of the vertex buffers, indexed by buffer argument index.
        #[unsafe(method(layouts))]
        #[unsafe(method_family = none)]
        pub fn layouts(&self) -> Retained<MTLVertexBufferLayoutDescriptorArray>;

        /// The vertex attributes, indexed by attribute index.
        #[unsafe(method(attributes))]
        #[unsafe(method_family = none)]
        pub fn attributes(&self) -> Retained<MTLVertexAttributeDescriptorArray>;

        /// Restores all layouts and attributes to their default values.
        #[unsafe(method(reset))]
        #[unsafe(method_family = none)]
        pub fn reset(&self);
    );
}

/// Methods declared on superclass `NSObject`.
impl MTLVertexDescriptor {
    extern_methods!(
        /// Initializes a newly allocated, empty vertex descriptor.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates an empty vertex descriptor.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

extern_class!(
    /// The format and location of one vertex attribute.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlvertexattributedescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLVertexAttributeDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLVertexAttributeDescriptor {}
);

unsafe impl CopyingHelper for MTLVertexAttributeDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLVertexAttributeDescriptor {}
);

impl MTLVertexAttributeDescriptor {
    extern_methods!(
        /// The format of the attribute data.
        #[unsafe(method(format))]
        #[unsafe(method_family = none)]
        pub fn format(&self) -> MTLVertexFormat;

        /// Setter for [`format`][Self::format].
        #[unsafe(method(setFormat:))]
        #[unsafe(method_family = none)]
        pub fn set_format(
            &self,
            format: MTLVertexFormat,
        );

        /// The byte offset of the attribute from the start of the vertex data.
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

        /// The index of the vertex buffer the attribute reads from.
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
impl MTLVertexAttributeDescriptor {
    extern_methods!(
        /// Initializes a newly allocated vertex attribute descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a vertex attribute descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

extern_class!(
    /// The vertex attributes of a vertex descriptor, indexed by attribute index.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlvertexattributedescriptorarray?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLVertexAttributeDescriptorArray;
);

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLVertexAttributeDescriptorArray {}
);

impl MTLVertexAttributeDescriptorArray {
    /// Returns the vertex attribute descriptor at `index`.
    pub fn get(
        &self,
        index: usize,
    ) -> Retained<MTLVertexAttributeDescriptor> {
        unsafe { msg_send![self, objectAtIndexedSubscript: index] }
    }

    /// Sets the vertex attribute descriptor at `index`; `None` resets it to default values.
    pub fn set(
        &self,
        index: usize,
        attribute: Option<&MTLVertexAttributeDescriptor>,
    ) {
        unsafe {
            let _: () = msg_send![self, setObject: attribute, atIndexedSubscript: index];
        }
    }
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLVertexDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        layouts: Option<&[&MTLVertexBufferLayoutDescriptor]>,
        attributes: Option<&[&MTLVertexAttributeDescriptor]>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(layouts) = layouts {
            for (index, layout) in layouts.iter().enumerate() {
                descriptor.layouts().set(index, Some(layout));
            }
        }
        if let Some(attributes) = attributes {
            for (index, attribute) in attributes.iter().enumerate() {
                descriptor.attributes().set(index, Some(attribute));
            }
        }
        descriptor
    }
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLVertexAttributeDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        format: Option<MTLVertexFormat>,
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
