use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use crate::{MTLAccelerationStructureGeometryDescriptor, MTLBuffer};

extern_class!(
    /// Descriptor for bounding box geometry.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlaccelerationstructureboundingboxgeometrydescriptor?language=objc)
    #[unsafe(super(MTLAccelerationStructureGeometryDescriptor, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLAccelerationStructureBoundingBoxGeometryDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLAccelerationStructureBoundingBoxGeometryDescriptor {}
);

unsafe impl CopyingHelper for MTLAccelerationStructureBoundingBoxGeometryDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLAccelerationStructureBoundingBoxGeometryDescriptor {}
);

impl MTLAccelerationStructureBoundingBoxGeometryDescriptor {
    extern_methods!(
        /// Bounding box buffer containing [`MTLAxisAlignedBoundingBox`](crate::MTLAxisAlignedBoundingBox)
        /// values.
        ///
        /// Must not be `None`.
        #[unsafe(method(boundingBoxBuffer))]
        #[unsafe(method_family = none)]
        pub fn bounding_box_buffer(&self) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>>;

        /// Sets [`bounding_box_buffer`][Self::bounding_box_buffer].
        #[unsafe(method(setBoundingBoxBuffer:))]
        #[unsafe(method_family = none)]
        pub fn set_bounding_box_buffer(
            &self,
            bounding_box_buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
        );

        /// Bounding box buffer offset.
        ///
        /// Must be a multiple of the bounding box stride and must be aligned to the platform's buffer offset
        /// alignment.
        #[unsafe(method(boundingBoxBufferOffset))]
        #[unsafe(method_family = none)]
        pub fn bounding_box_buffer_offset(&self) -> usize;

        /// Sets [`bounding_box_buffer_offset`][Self::bounding_box_buffer_offset].
        #[unsafe(method(setBoundingBoxBufferOffset:))]
        #[unsafe(method_family = none)]
        pub fn set_bounding_box_buffer_offset(
            &self,
            bounding_box_buffer_offset: usize,
        );

        /// Stride, in bytes, between bounding boxes in the bounding box buffer.
        ///
        /// Must be at least 24 bytes and must be a multiple of 4 bytes. Defaults to 24 bytes.
        #[unsafe(method(boundingBoxStride))]
        #[unsafe(method_family = none)]
        pub fn bounding_box_stride(&self) -> usize;

        /// Sets [`bounding_box_stride`][Self::bounding_box_stride].
        #[unsafe(method(setBoundingBoxStride:))]
        #[unsafe(method_family = none)]
        pub fn set_bounding_box_stride(
            &self,
            bounding_box_stride: usize,
        );

        /// Number of bounding boxes.
        #[unsafe(method(boundingBoxCount))]
        #[unsafe(method_family = none)]
        pub fn bounding_box_count(&self) -> usize;

        /// Sets [`bounding_box_count`][Self::bounding_box_count].
        #[unsafe(method(setBoundingBoxCount:))]
        #[unsafe(method_family = none)]
        pub fn set_bounding_box_count(
            &self,
            bounding_box_count: usize,
        );

        /// Creates a descriptor with default property values.
        #[unsafe(method(descriptor))]
        #[unsafe(method_family = none)]
        pub fn descriptor() -> Retained<Self>;
    );
}

/// Methods declared on superclass `NSObject`.
impl MTLAccelerationStructureBoundingBoxGeometryDescriptor {
    extern_methods!(
        /// Initializes an allocated instance with default property values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates an instance with default property values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLAccelerationStructureBoundingBoxGeometryDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        intersection_function_table_offset: Option<usize>,
        opaque: Option<bool>,
        allow_duplicate_intersection_function_invocation: Option<bool>,
        primitive_data_buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
        primitive_data_buffer_offset: Option<usize>,
        primitive_data_stride: Option<usize>,
        primitive_data_element_size: Option<usize>,
        label: Option<&str>,
        bounding_box_buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
        bounding_box_buffer_offset: Option<usize>,
        bounding_box_stride: Option<usize>,
        bounding_box_count: Option<usize>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(intersection_function_table_offset) = intersection_function_table_offset {
            descriptor.set_intersection_function_table_offset(intersection_function_table_offset);
        }
        if let Some(opaque) = opaque {
            descriptor.set_opaque(opaque);
        }
        if let Some(allow_duplicate_intersection_function_invocation) = allow_duplicate_intersection_function_invocation
        {
            descriptor
                .set_allow_duplicate_intersection_function_invocation(allow_duplicate_intersection_function_invocation);
        }
        if let Some(primitive_data_buffer) = primitive_data_buffer {
            descriptor.set_primitive_data_buffer(Some(primitive_data_buffer));
        }
        if let Some(primitive_data_buffer_offset) = primitive_data_buffer_offset {
            descriptor.set_primitive_data_buffer_offset(primitive_data_buffer_offset);
        }
        if let Some(primitive_data_stride) = primitive_data_stride {
            descriptor.set_primitive_data_stride(primitive_data_stride);
        }
        if let Some(primitive_data_element_size) = primitive_data_element_size {
            descriptor.set_primitive_data_element_size(primitive_data_element_size);
        }
        if let Some(label) = label {
            descriptor.set_label(Some(label));
        }
        if let Some(bounding_box_buffer) = bounding_box_buffer {
            descriptor.set_bounding_box_buffer(Some(bounding_box_buffer));
        }
        if let Some(bounding_box_buffer_offset) = bounding_box_buffer_offset {
            descriptor.set_bounding_box_buffer_offset(bounding_box_buffer_offset);
        }
        if let Some(bounding_box_stride) = bounding_box_stride {
            descriptor.set_bounding_box_stride(bounding_box_stride);
        }
        if let Some(bounding_box_count) = bounding_box_count {
            descriptor.set_bounding_box_count(bounding_box_count);
        }
        descriptor
    }
}
