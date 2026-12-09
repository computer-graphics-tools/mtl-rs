use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObject, NSObjectProtocol};

use crate::{MTL4AccelerationStructureGeometryDescriptor, MTL4BufferRange};

extern_class!(
    /// Describes bounding-box geometry suitable for ray tracing.
    ///
    /// You use bounding boxes to implement procedural geometry for ray tracing, such as spheres or any other
    /// shape you define by using intersection functions.
    ///
    /// Use a [`MTLResidencySet`](crate::MTLResidencySet) to mark residency of all buffers this descriptor
    /// references when you build this acceleration structure.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4accelerationstructureboundingboxgeometrydescriptor?language=objc)
    #[unsafe(super(MTL4AccelerationStructureGeometryDescriptor, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTL4AccelerationStructureBoundingBoxGeometryDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTL4AccelerationStructureBoundingBoxGeometryDescriptor {}
);

unsafe impl CopyingHelper for MTL4AccelerationStructureBoundingBoxGeometryDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTL4AccelerationStructureBoundingBoxGeometryDescriptor {}
);

impl MTL4AccelerationStructureBoundingBoxGeometryDescriptor {
    extern_methods!(
        /// References a buffer containing bounding box data in
        /// [`MTLAxisAlignedBoundingBox`](crate::MTLAxisAlignedBoundingBox) values format.
        ///
        /// You are responsible for ensuring the buffer address of the range is not zero.
        #[unsafe(method(boundingBoxBuffer))]
        #[unsafe(method_family = none)]
        pub fn bounding_box_buffer(&self) -> MTL4BufferRange;

        /// Sets [`bounding_box_buffer`][Self::bounding_box_buffer].
        #[unsafe(method(setBoundingBoxBuffer:))]
        #[unsafe(method_family = none)]
        pub fn set_bounding_box_buffer(
            &self,
            bounding_box_buffer: MTL4BufferRange,
        );

        /// Assigns the stride, in bytes, between bounding boxes in the bounding box buffer
        /// [`bounding_box_buffer`][Self::bounding_box_buffer] references.
        ///
        /// You are responsible for ensuring this stride is at least 24 bytes and a multiple of 4 bytes.
        ///
        /// This property defaults to `24` bytes.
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

        /// Describes the number of bounding boxes the [`bounding_box_buffer`][Self::bounding_box_buffer]
        /// contains.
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
    );
}

/// Methods declared on superclass `NSObject`.
impl MTL4AccelerationStructureBoundingBoxGeometryDescriptor {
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
impl MTL4AccelerationStructureBoundingBoxGeometryDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        intersection_function_table_offset: Option<usize>,
        opaque: Option<bool>,
        allow_duplicate_intersection_function_invocation: Option<bool>,
        primitive_data_buffer: Option<MTL4BufferRange>,
        primitive_data_stride: Option<usize>,
        primitive_data_element_size: Option<usize>,
        label: Option<&str>,
        bounding_box_buffer: Option<MTL4BufferRange>,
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
            descriptor.set_primitive_data_buffer(primitive_data_buffer);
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
            descriptor.set_bounding_box_buffer(bounding_box_buffer);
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
