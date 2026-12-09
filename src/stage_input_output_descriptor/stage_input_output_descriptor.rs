use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

#[cfg(feature = "bon")]
use crate::{MTLAttributeDescriptor, MTLBufferLayoutDescriptor};
use crate::{MTLAttributeDescriptorArray, MTLBufferLayoutDescriptorArray, MTLIndexType};

extern_class!(
    /// Describes how buffer data maps to the `[[stage_in]]` attributes of a compute function.
    ///
    /// Availability: macOS 10.12+, iOS 10.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlstageinputoutputdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLStageInputOutputDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLStageInputOutputDescriptor {}
);

unsafe impl CopyingHelper for MTLStageInputOutputDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLStageInputOutputDescriptor {}
);

impl MTLStageInputOutputDescriptor {
    extern_methods!(
        /// The layouts of the input buffers, indexed by buffer index.
        #[unsafe(method(layouts))]
        #[unsafe(method_family = none)]
        pub fn layouts(&self) -> Retained<MTLBufferLayoutDescriptorArray>;

        /// The stage input attributes, indexed by attribute index.
        #[unsafe(method(attributes))]
        #[unsafe(method_family = none)]
        pub fn attributes(&self) -> Retained<MTLAttributeDescriptorArray>;

        /// The type of the indices in the index buffer.
        ///
        /// Only used by compute functions with an indexed step function, such as
        /// [`MTLStepFunction::THREAD_POSITION_IN_GRID_X_INDEXED`](crate::MTLStepFunction::THREAD_POSITION_IN_GRID_X_INDEXED).
        #[unsafe(method(indexType))]
        #[unsafe(method_family = none)]
        pub fn index_type(&self) -> MTLIndexType;

        /// Setter for [`index_type`][Self::index_type].
        #[unsafe(method(setIndexType:))]
        #[unsafe(method_family = none)]
        pub fn set_index_type(
            &self,
            index_type: MTLIndexType,
        );

        /// The buffer argument index of the index buffer.
        ///
        /// Only used by compute functions with an indexed step function.
        #[unsafe(method(indexBufferIndex))]
        #[unsafe(method_family = none)]
        pub fn index_buffer_index(&self) -> usize;

        /// Setter for [`index_buffer_index`][Self::index_buffer_index].
        #[unsafe(method(setIndexBufferIndex:))]
        #[unsafe(method_family = none)]
        pub fn set_index_buffer_index(
            &self,
            index_buffer_index: usize,
        );

        /// Restores all layouts, attributes and index settings to their default values.
        #[unsafe(method(reset))]
        #[unsafe(method_family = none)]
        pub fn reset(&self);
    );
}

/// Methods declared on superclass `NSObject`.
impl MTLStageInputOutputDescriptor {
    extern_methods!(
        /// Initializes a newly allocated, empty stage input/output descriptor.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates an empty stage input/output descriptor.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLStageInputOutputDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        index_type: Option<MTLIndexType>,
        index_buffer_index: Option<usize>,
        layouts: Option<&[&MTLBufferLayoutDescriptor]>,
        attributes: Option<&[&MTLAttributeDescriptor]>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(index_type) = index_type {
            descriptor.set_index_type(index_type);
        }
        if let Some(index_buffer_index) = index_buffer_index {
            descriptor.set_index_buffer_index(index_buffer_index);
        }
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
