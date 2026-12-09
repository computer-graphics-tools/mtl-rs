#[cfg(feature = "bon")]
use objc2::runtime::ProtocolObject;
use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSArray, NSCopying, NSObjectProtocol};

#[cfg(feature = "bon")]
use crate::MTLBuffer;
use crate::{MTLAccelerationStructureGeometryDescriptor, MTLMotionKeyframeData};

extern_class!(
    /// Descriptor for motion bounding box geometry.
    ///
    /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlaccelerationstructuremotionboundingboxgeometrydescriptor?language=objc)
    #[unsafe(super(MTLAccelerationStructureGeometryDescriptor, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLAccelerationStructureMotionBoundingBoxGeometryDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLAccelerationStructureMotionBoundingBoxGeometryDescriptor {}
);

unsafe impl CopyingHelper for MTLAccelerationStructureMotionBoundingBoxGeometryDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLAccelerationStructureMotionBoundingBoxGeometryDescriptor {}
);

impl MTLAccelerationStructureMotionBoundingBoxGeometryDescriptor {
    extern_methods!(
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

    /// Bounding box buffers containing [`MTLAxisAlignedBoundingBox`](crate::MTLAxisAlignedBoundingBox)
    /// values, one per keyframe.
    ///
    /// Each entry is laid out like the bounding box buffer of
    /// [`MTLAccelerationStructureBoundingBoxGeometryDescriptor`](crate::MTLAccelerationStructureBoundingBoxGeometryDescriptor).
    pub fn bounding_box_buffers(&self) -> Box<[Retained<MTLMotionKeyframeData>]> {
        let bounding_box_buffers: Retained<NSArray<MTLMotionKeyframeData>> =
            unsafe { msg_send![self, boundingBoxBuffers] };
        bounding_box_buffers.to_vec().into_boxed_slice()
    }

    /// Sets [`bounding_box_buffers`][Self::bounding_box_buffers].
    pub fn set_bounding_box_buffers(
        &self,
        bounding_box_buffers: &[&MTLMotionKeyframeData],
    ) {
        let bounding_box_buffers = NSArray::from_slice(bounding_box_buffers);
        unsafe {
            let _: () = msg_send![self, setBoundingBoxBuffers: &*bounding_box_buffers];
        }
    }
}

/// Methods declared on superclass `NSObject`.
impl MTLAccelerationStructureMotionBoundingBoxGeometryDescriptor {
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
impl MTLAccelerationStructureMotionBoundingBoxGeometryDescriptor {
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
        bounding_box_stride: Option<usize>,
        bounding_box_count: Option<usize>,
        bounding_box_buffers: Option<&[&MTLMotionKeyframeData]>,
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
        if let Some(bounding_box_stride) = bounding_box_stride {
            descriptor.set_bounding_box_stride(bounding_box_stride);
        }
        if let Some(bounding_box_count) = bounding_box_count {
            descriptor.set_bounding_box_count(bounding_box_count);
        }
        if let Some(bounding_box_buffers) = bounding_box_buffers {
            descriptor.set_bounding_box_buffers(bounding_box_buffers);
        }
        descriptor
    }
}
