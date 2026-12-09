use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::{CopyingHelper, NSArray, NSCopying, NSObjectProtocol};

use crate::{
    MTLAccelerationStructureGeometryDescriptor, MTLAttributeFormat, MTLBuffer, MTLCurveBasis, MTLCurveEndCaps,
    MTLCurveType, MTLIndexType, MTLMotionKeyframeData,
};

extern_class!(
    /// Acceleration structure motion geometry descriptor describing geometry made of curve primitives.
    ///
    /// Availability: macOS 14.0+, iOS 17.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlaccelerationstructuremotioncurvegeometrydescriptor?language=objc)
    #[unsafe(super(MTLAccelerationStructureGeometryDescriptor, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLAccelerationStructureMotionCurveGeometryDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLAccelerationStructureMotionCurveGeometryDescriptor {}
);

unsafe impl CopyingHelper for MTLAccelerationStructureMotionCurveGeometryDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLAccelerationStructureMotionCurveGeometryDescriptor {}
);

impl MTLAccelerationStructureMotionCurveGeometryDescriptor {
    extern_methods!(
        /// Number of control points in the control point buffers.
        #[unsafe(method(controlPointCount))]
        #[unsafe(method_family = none)]
        pub fn control_point_count(&self) -> usize;

        /// Sets [`control_point_count`][Self::control_point_count].
        #[unsafe(method(setControlPointCount:))]
        #[unsafe(method_family = none)]
        pub fn set_control_point_count(
            &self,
            control_point_count: usize,
        );

        /// Stride, in bytes, between control points in the control point buffer.
        ///
        /// Must be a multiple of the control point format's element size and must be at least the control
        /// point format's size. Defaults to 0 bytes, indicating that the control points are tightly packed.
        #[unsafe(method(controlPointStride))]
        #[unsafe(method_family = none)]
        pub fn control_point_stride(&self) -> usize;

        /// Sets [`control_point_stride`][Self::control_point_stride].
        #[unsafe(method(setControlPointStride:))]
        #[unsafe(method_family = none)]
        pub fn set_control_point_stride(
            &self,
            control_point_stride: usize,
        );

        /// Format of the control points in the control point buffer.
        ///
        /// Defaults to [`MTLAttributeFormat::FLOAT3`](crate::MTLAttributeFormat::FLOAT3) (packed).
        #[unsafe(method(controlPointFormat))]
        #[unsafe(method_family = none)]
        pub fn control_point_format(&self) -> MTLAttributeFormat;

        /// Sets [`control_point_format`][Self::control_point_format].
        #[unsafe(method(setControlPointFormat:))]
        #[unsafe(method_family = none)]
        pub fn set_control_point_format(
            &self,
            control_point_format: MTLAttributeFormat,
        );

        /// Format of the radii in the radius buffer.
        ///
        /// Defaults to [`MTLAttributeFormat::FLOAT`](crate::MTLAttributeFormat::FLOAT).
        #[unsafe(method(radiusFormat))]
        #[unsafe(method_family = none)]
        pub fn radius_format(&self) -> MTLAttributeFormat;

        /// Sets [`radius_format`][Self::radius_format].
        #[unsafe(method(setRadiusFormat:))]
        #[unsafe(method_family = none)]
        pub fn set_radius_format(
            &self,
            radius_format: MTLAttributeFormat,
        );

        /// Stride, in bytes, between radii in the radius buffer.
        ///
        /// Must be a multiple of 4 bytes. Defaults to 4 bytes.
        #[unsafe(method(radiusStride))]
        #[unsafe(method_family = none)]
        pub fn radius_stride(&self) -> usize;

        /// Sets [`radius_stride`][Self::radius_stride].
        #[unsafe(method(setRadiusStride:))]
        #[unsafe(method_family = none)]
        pub fn set_radius_stride(
            &self,
            radius_stride: usize,
        );

        /// Index buffer containing references to control points in the control point buffer.
        ///
        /// Must not be `None`.
        #[unsafe(method(indexBuffer))]
        #[unsafe(method_family = none)]
        pub fn index_buffer(&self) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>>;

        /// Sets [`index_buffer`][Self::index_buffer].
        #[unsafe(method(setIndexBuffer:))]
        #[unsafe(method_family = none)]
        pub fn set_index_buffer(
            &self,
            index_buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
        );

        /// Index buffer offset.
        ///
        /// Must be a multiple of the index data type size and must be aligned to both the index data type's
        /// alignment and the platform's buffer offset alignment.
        #[unsafe(method(indexBufferOffset))]
        #[unsafe(method_family = none)]
        pub fn index_buffer_offset(&self) -> usize;

        /// Sets [`index_buffer_offset`][Self::index_buffer_offset].
        #[unsafe(method(setIndexBufferOffset:))]
        #[unsafe(method_family = none)]
        pub fn set_index_buffer_offset(
            &self,
            index_buffer_offset: usize,
        );

        /// Index type.
        #[unsafe(method(indexType))]
        #[unsafe(method_family = none)]
        pub fn index_type(&self) -> MTLIndexType;

        /// Sets [`index_type`][Self::index_type].
        #[unsafe(method(setIndexType:))]
        #[unsafe(method_family = none)]
        pub fn set_index_type(
            &self,
            index_type: MTLIndexType,
        );

        /// Number of curve segments.
        #[unsafe(method(segmentCount))]
        #[unsafe(method_family = none)]
        pub fn segment_count(&self) -> usize;

        /// Sets [`segment_count`][Self::segment_count].
        #[unsafe(method(setSegmentCount:))]
        #[unsafe(method_family = none)]
        pub fn set_segment_count(
            &self,
            segment_count: usize,
        );

        /// Number of control points per curve segment.
        ///
        /// Must be 2, 3, or 4.
        #[unsafe(method(segmentControlPointCount))]
        #[unsafe(method_family = none)]
        pub fn segment_control_point_count(&self) -> usize;

        /// Sets [`segment_control_point_count`][Self::segment_control_point_count].
        #[unsafe(method(setSegmentControlPointCount:))]
        #[unsafe(method_family = none)]
        pub fn set_segment_control_point_count(
            &self,
            segment_control_point_count: usize,
        );

        /// Curve type.
        ///
        /// Defaults to [`MTLCurveType::Round`](crate::MTLCurveType::Round).
        #[unsafe(method(curveType))]
        #[unsafe(method_family = none)]
        pub fn curve_type(&self) -> MTLCurveType;

        /// Sets [`curve_type`][Self::curve_type].
        #[unsafe(method(setCurveType:))]
        #[unsafe(method_family = none)]
        pub fn set_curve_type(
            &self,
            curve_type: MTLCurveType,
        );

        /// Curve basis.
        ///
        /// Defaults to [`MTLCurveBasis::BSpline`](crate::MTLCurveBasis::BSpline).
        #[unsafe(method(curveBasis))]
        #[unsafe(method_family = none)]
        pub fn curve_basis(&self) -> MTLCurveBasis;

        /// Sets [`curve_basis`][Self::curve_basis].
        #[unsafe(method(setCurveBasis:))]
        #[unsafe(method_family = none)]
        pub fn set_curve_basis(
            &self,
            curve_basis: MTLCurveBasis,
        );

        /// Type of curve end caps.
        ///
        /// Defaults to [`MTLCurveEndCaps::None`](crate::MTLCurveEndCaps::None).
        #[unsafe(method(curveEndCaps))]
        #[unsafe(method_family = none)]
        pub fn curve_end_caps(&self) -> MTLCurveEndCaps;

        /// Sets [`curve_end_caps`][Self::curve_end_caps].
        #[unsafe(method(setCurveEndCaps:))]
        #[unsafe(method_family = none)]
        pub fn set_curve_end_caps(
            &self,
            curve_end_caps: MTLCurveEndCaps,
        );

        /// Creates a descriptor with default property values.
        #[unsafe(method(descriptor))]
        #[unsafe(method_family = none)]
        pub fn descriptor() -> Retained<Self>;
    );

    /// Buffers containing curve control points for each keyframe.
    ///
    /// Each control point must be of the format specified by
    /// [`control_point_format`][Self::control_point_format]. Buffer offsets must be multiples of the control
    /// point format's element size and must be aligned to the platform's buffer offset alignment. Must be set
    /// before the acceleration structure is built.
    pub fn control_point_buffers(&self) -> Box<[Retained<MTLMotionKeyframeData>]> {
        let control_point_buffers: Retained<NSArray<MTLMotionKeyframeData>> =
            unsafe { msg_send![self, controlPointBuffers] };
        control_point_buffers.to_vec().into_boxed_slice()
    }

    /// Sets [`control_point_buffers`][Self::control_point_buffers].
    pub fn set_control_point_buffers(
        &self,
        control_point_buffers: &[&MTLMotionKeyframeData],
    ) {
        let control_point_buffers = NSArray::from_slice(control_point_buffers);
        unsafe {
            let _: () = msg_send![self, setControlPointBuffers: &*control_point_buffers];
        }
    }

    /// Buffers containing the curve radius for each control point for each keyframe.
    ///
    /// Each radius must be of the type specified by [`radius_format`][Self::radius_format]. Buffer offsets
    /// must be multiples of the radius format size and must be aligned to the platform's buffer offset
    /// alignment. Each radius must be at least zero. Must be set before the acceleration structure is built.
    pub fn radius_buffers(&self) -> Box<[Retained<MTLMotionKeyframeData>]> {
        let radius_buffers: Retained<NSArray<MTLMotionKeyframeData>> = unsafe { msg_send![self, radiusBuffers] };
        radius_buffers.to_vec().into_boxed_slice()
    }

    /// Sets [`radius_buffers`][Self::radius_buffers].
    pub fn set_radius_buffers(
        &self,
        radius_buffers: &[&MTLMotionKeyframeData],
    ) {
        let radius_buffers = NSArray::from_slice(radius_buffers);
        unsafe {
            let _: () = msg_send![self, setRadiusBuffers: &*radius_buffers];
        }
    }
}

/// Methods declared on superclass `NSObject`.
impl MTLAccelerationStructureMotionCurveGeometryDescriptor {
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
impl MTLAccelerationStructureMotionCurveGeometryDescriptor {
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
        control_point_count: Option<usize>,
        control_point_stride: Option<usize>,
        control_point_format: Option<MTLAttributeFormat>,
        radius_format: Option<MTLAttributeFormat>,
        radius_stride: Option<usize>,
        index_buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
        index_buffer_offset: Option<usize>,
        index_type: Option<MTLIndexType>,
        segment_count: Option<usize>,
        segment_control_point_count: Option<usize>,
        curve_type: Option<MTLCurveType>,
        curve_basis: Option<MTLCurveBasis>,
        curve_end_caps: Option<MTLCurveEndCaps>,
        control_point_buffers: Option<&[&MTLMotionKeyframeData]>,
        radius_buffers: Option<&[&MTLMotionKeyframeData]>,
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
        if let Some(control_point_count) = control_point_count {
            descriptor.set_control_point_count(control_point_count);
        }
        if let Some(control_point_stride) = control_point_stride {
            descriptor.set_control_point_stride(control_point_stride);
        }
        if let Some(control_point_format) = control_point_format {
            descriptor.set_control_point_format(control_point_format);
        }
        if let Some(radius_format) = radius_format {
            descriptor.set_radius_format(radius_format);
        }
        if let Some(radius_stride) = radius_stride {
            descriptor.set_radius_stride(radius_stride);
        }
        if let Some(index_buffer) = index_buffer {
            descriptor.set_index_buffer(Some(index_buffer));
        }
        if let Some(index_buffer_offset) = index_buffer_offset {
            descriptor.set_index_buffer_offset(index_buffer_offset);
        }
        if let Some(index_type) = index_type {
            descriptor.set_index_type(index_type);
        }
        if let Some(segment_count) = segment_count {
            descriptor.set_segment_count(segment_count);
        }
        if let Some(segment_control_point_count) = segment_control_point_count {
            descriptor.set_segment_control_point_count(segment_control_point_count);
        }
        if let Some(curve_type) = curve_type {
            descriptor.set_curve_type(curve_type);
        }
        if let Some(curve_basis) = curve_basis {
            descriptor.set_curve_basis(curve_basis);
        }
        if let Some(curve_end_caps) = curve_end_caps {
            descriptor.set_curve_end_caps(curve_end_caps);
        }
        if let Some(control_point_buffers) = control_point_buffers {
            descriptor.set_control_point_buffers(control_point_buffers);
        }
        if let Some(radius_buffers) = radius_buffers {
            descriptor.set_radius_buffers(radius_buffers);
        }
        descriptor
    }
}
