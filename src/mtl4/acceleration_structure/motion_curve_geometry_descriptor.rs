use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObject, NSObjectProtocol};

use crate::{
    MTL4AccelerationStructureGeometryDescriptor, MTL4BufferRange, MTLAttributeFormat, MTLCurveBasis, MTLCurveEndCaps,
    MTLCurveType, MTLIndexType,
};

extern_class!(
    /// Describes motion curve geometry, suitable for motion ray tracing.
    ///
    /// Use a [`MTLResidencySet`](crate::MTLResidencySet) to mark residency of all buffers this descriptor
    /// references when you build this acceleration structure.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4accelerationstructuremotioncurvegeometrydescriptor?language=objc)
    #[unsafe(super(MTL4AccelerationStructureGeometryDescriptor, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTL4AccelerationStructureMotionCurveGeometryDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTL4AccelerationStructureMotionCurveGeometryDescriptor {}
);

unsafe impl CopyingHelper for MTL4AccelerationStructureMotionCurveGeometryDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTL4AccelerationStructureMotionCurveGeometryDescriptor {}
);

impl MTL4AccelerationStructureMotionCurveGeometryDescriptor {
    extern_methods!(
        /// Assigns a reference to a buffer where each entry contains a reference to a buffer of control
        /// points.
        ///
        /// This property references a buffer that conceptually represents an array with one entry for each
        /// keyframe in the motion animation. Each one of these entries consists of a
        /// [`MTL4BufferRange`](crate::MTL4BufferRange) that, in turn, references a buffer containing the
        /// control points corresponding to the keyframe.
        ///
        /// You are responsible for ensuring the buffer address is not zero for the top-level buffer, as well
        /// as for all the vertex buffers it references.
        #[unsafe(method(controlPointBuffers))]
        #[unsafe(method_family = none)]
        pub fn control_point_buffers(&self) -> MTL4BufferRange;

        /// Sets [`control_point_buffers`][Self::control_point_buffers].
        #[unsafe(method(setControlPointBuffers:))]
        #[unsafe(method_family = none)]
        pub fn set_control_point_buffers(
            &self,
            control_point_buffers: MTL4BufferRange,
        );

        /// Specifies the number of control points in the buffers the control point buffers reference.
        ///
        /// All keyframes have the same number of control points.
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

        /// Sets the stride, in bytes, between control points in the control point buffer.
        ///
        /// All keyframes share the same control point stride.
        ///
        /// You are responsible for ensuring this stride is a multiple of the control point format's element
        /// size, and at a minimum exactly the control point format's size.
        ///
        /// This property defaults to `0`, indicating that the control points are tightly-packed.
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

        /// Declares the format of the control points in the buffers that the control point buffers reference.
        ///
        /// All keyframes share the same control point format. Defaults to
        /// [`MTLAttributeFormat::FLOAT3`](crate::MTLAttributeFormat::FLOAT3), representing 3 floating point
        /// values tightly packed.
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

        /// Assigns a reference to a buffer containing, in turn, references to curve radii buffers.
        ///
        /// This property references a buffer that conceptually represents an array with one entry for each
        /// keyframe in the motion animation. Each one of these entries consists of a
        /// [`MTL4BufferRange`](crate::MTL4BufferRange) that, in turn, references a buffer containing the
        /// radii corresponding to the keyframe.
        ///
        /// Metal interpolates curve radii according to the basis function you specify via
        /// [`curve_basis`][Self::curve_basis].
        ///
        /// You are responsible for ensuring the type of each radius matches the type property
        /// [`radius_format`][Self::radius_format] specifies, that each radius is at least zero, and that the
        /// buffer address of the top-level buffer, as well as of buffer it references, is not zero.
        #[unsafe(method(radiusBuffers))]
        #[unsafe(method_family = none)]
        pub fn radius_buffers(&self) -> MTL4BufferRange;

        /// Sets [`radius_buffers`][Self::radius_buffers].
        #[unsafe(method(setRadiusBuffers:))]
        #[unsafe(method_family = none)]
        pub fn set_radius_buffers(
            &self,
            radius_buffers: MTL4BufferRange,
        );

        /// Sets the format of the radii in the radius buffer.
        ///
        /// Defaults to [`MTLAttributeFormat::FLOAT`](crate::MTLAttributeFormat::FLOAT). All keyframes share
        /// the same radius format.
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

        /// Sets the stride, in bytes, between radii in the radius buffer.
        ///
        /// You are responsible for ensuring this property is set to a multiple of the size corresponding to
        /// the [`radius_format`][Self::radius_format]. All keyframes share the same radius stride.
        ///
        /// This property defaults to `0` bytes, indicating that the radii are tightly packed.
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

        /// Assigns an optional index buffer containing references to control points in the control point
        /// buffers.
        ///
        /// All keyframes share the same index buffer, with each index representing the first control point of
        /// a curve segment.
        ///
        /// You are responsible for ensuring the buffer address of the range is not zero.
        #[unsafe(method(indexBuffer))]
        #[unsafe(method_family = none)]
        pub fn index_buffer(&self) -> MTL4BufferRange;

        /// Sets [`index_buffer`][Self::index_buffer].
        #[unsafe(method(setIndexBuffer:))]
        #[unsafe(method_family = none)]
        pub fn set_index_buffer(
            &self,
            index_buffer: MTL4BufferRange,
        );

        /// Configures the size of the indices the [`index_buffer`][Self::index_buffer] contains, which is
        /// typically either 16 or 32-bits for each index.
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

        /// Declares the number of curve segments.
        ///
        /// All keyframes have the same number of curve segments.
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

        /// Controls the number of control points per curve segment.
        ///
        /// Valid values for this property are `2`, `3`, or `4`. All keyframes have the same number of control
        /// points per curve segment.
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

        /// Controls the curve type.
        ///
        /// Defaults to [`MTLCurveType::Round`](crate::MTLCurveType::Round). All keyframes share the same
        /// curve type.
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

        /// Sets the curve basis function, determining how Metal interpolates the control points.
        ///
        /// Defaults to [`MTLCurveBasis::BSpline`](crate::MTLCurveBasis::BSpline). All keyframes share the
        /// same curve basis function.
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

        /// Configures the type of curve end caps.
        ///
        /// Defaults to [`MTLCurveEndCaps::None`](crate::MTLCurveEndCaps::None). All keyframes share the same
        /// end cap type.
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
    );
}

/// Methods declared on superclass `NSObject`.
impl MTL4AccelerationStructureMotionCurveGeometryDescriptor {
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
impl MTL4AccelerationStructureMotionCurveGeometryDescriptor {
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
        control_point_buffers: Option<MTL4BufferRange>,
        control_point_count: Option<usize>,
        control_point_stride: Option<usize>,
        control_point_format: Option<MTLAttributeFormat>,
        radius_buffers: Option<MTL4BufferRange>,
        radius_format: Option<MTLAttributeFormat>,
        radius_stride: Option<usize>,
        index_buffer: Option<MTL4BufferRange>,
        index_type: Option<MTLIndexType>,
        segment_count: Option<usize>,
        segment_control_point_count: Option<usize>,
        curve_type: Option<MTLCurveType>,
        curve_basis: Option<MTLCurveBasis>,
        curve_end_caps: Option<MTLCurveEndCaps>,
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
        if let Some(control_point_buffers) = control_point_buffers {
            descriptor.set_control_point_buffers(control_point_buffers);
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
        if let Some(radius_buffers) = radius_buffers {
            descriptor.set_radius_buffers(radius_buffers);
        }
        if let Some(radius_format) = radius_format {
            descriptor.set_radius_format(radius_format);
        }
        if let Some(radius_stride) = radius_stride {
            descriptor.set_radius_stride(radius_stride);
        }
        if let Some(index_buffer) = index_buffer {
            descriptor.set_index_buffer(index_buffer);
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
        descriptor
    }
}
