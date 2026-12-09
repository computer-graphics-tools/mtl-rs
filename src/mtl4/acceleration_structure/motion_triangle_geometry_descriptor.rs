use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObject, NSObjectProtocol};

use crate::{
    MTL4AccelerationStructureGeometryDescriptor, MTL4BufferRange, MTLAttributeFormat, MTLIndexType, MTLMatrixLayout,
};

extern_class!(
    /// Describes motion triangle geometry, suitable for motion ray tracing.
    ///
    /// Use a [`MTLResidencySet`](crate::MTLResidencySet) to mark residency of all buffers this descriptor
    /// references when you build this acceleration structure.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4accelerationstructuremotiontrianglegeometrydescriptor?language=objc)
    #[unsafe(super(MTL4AccelerationStructureGeometryDescriptor, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTL4AccelerationStructureMotionTriangleGeometryDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTL4AccelerationStructureMotionTriangleGeometryDescriptor {}
);

unsafe impl CopyingHelper for MTL4AccelerationStructureMotionTriangleGeometryDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTL4AccelerationStructureMotionTriangleGeometryDescriptor {}
);

impl MTL4AccelerationStructureMotionTriangleGeometryDescriptor {
    extern_methods!(
        /// Assigns a buffer where each entry contains a reference to a vertex buffer.
        ///
        /// This property references a buffer that conceptually represents an array with one entry for each
        /// keyframe in the motion animation. Each one of these entries consists of a
        /// [`MTL4BufferRange`](crate::MTL4BufferRange) that, in turn, references a vertex buffer containing
        /// the vertex data for the keyframe.
        ///
        /// You are responsible for ensuring the buffer address is not zero for the top-level buffer, as well
        /// as for all the vertex buffers it references.
        #[unsafe(method(vertexBuffers))]
        #[unsafe(method_family = none)]
        pub fn vertex_buffers(&self) -> MTL4BufferRange;

        /// Sets [`vertex_buffers`][Self::vertex_buffers].
        #[unsafe(method(setVertexBuffers:))]
        #[unsafe(method_family = none)]
        pub fn set_vertex_buffers(
            &self,
            vertex_buffers: MTL4BufferRange,
        );

        /// Defines the format of the vertices in the vertex buffers.
        ///
        /// All keyframes share the same vertex format. Defaults to
        /// [`MTLAttributeFormat::FLOAT3`](crate::MTLAttributeFormat::FLOAT3), corresponding to three packed
        /// floating point numbers.
        #[unsafe(method(vertexFormat))]
        #[unsafe(method_family = none)]
        pub fn vertex_format(&self) -> MTLAttributeFormat;

        /// Sets [`vertex_format`][Self::vertex_format].
        #[unsafe(method(setVertexFormat:))]
        #[unsafe(method_family = none)]
        pub fn set_vertex_format(
            &self,
            vertex_format: MTLAttributeFormat,
        );

        /// Sets the stride, in bytes, between vertices in all the vertex buffer.
        ///
        /// All keyframes share the same vertex stride. This stride needs to be a multiple of the size of the
        /// vertex format you provide in the [`vertex_format`][Self::vertex_format] property.
        ///
        /// Similarly, you are responsible for ensuring this stride matches the vertex format data type's
        /// alignment.
        ///
        /// Defaults to `0`, which signals the stride matches the size of the
        /// [`vertex_format`][Self::vertex_format] data.
        #[unsafe(method(vertexStride))]
        #[unsafe(method_family = none)]
        pub fn vertex_stride(&self) -> usize;

        /// Sets [`vertex_stride`][Self::vertex_stride].
        #[unsafe(method(setVertexStride:))]
        #[unsafe(method_family = none)]
        pub fn set_vertex_stride(
            &self,
            vertex_stride: usize,
        );

        /// Assigns an optional index buffer containing references to vertices in the vertex buffers you
        /// reference through the vertex buffers property.
        ///
        /// Set a buffer range whose buffer address is zero (the default) to avoid specifying an index
        /// buffer. All keyframes share the same index buffer.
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

        /// Specifies the size of the indices the [`index_buffer`][Self::index_buffer] contains, which is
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

        /// Declares the number of triangles in the vertex buffers that the buffer in the vertex buffers
        /// property references.
        ///
        /// All keyframes share the same triangle count.
        #[unsafe(method(triangleCount))]
        #[unsafe(method_family = none)]
        pub fn triangle_count(&self) -> usize;

        /// Sets [`triangle_count`][Self::triangle_count].
        #[unsafe(method(setTriangleCount:))]
        #[unsafe(method_family = none)]
        pub fn set_triangle_count(
            &self,
            triangle_count: usize,
        );

        /// Assigns an optional reference to a buffer containing a `float4x3` transformation matrix.
        ///
        /// When the buffer address is non-zero, Metal applies this transform to the vertex data positions
        /// when building the acceleration structure. All keyframes share the same transformation matrix.
        ///
        /// Building an acceleration structure with a descriptor that specifies this property doesn't modify
        /// the contents of the input [`vertex_buffers`][Self::vertex_buffers].
        #[unsafe(method(transformationMatrixBuffer))]
        #[unsafe(method_family = none)]
        pub fn transformation_matrix_buffer(&self) -> MTL4BufferRange;

        /// Sets [`transformation_matrix_buffer`][Self::transformation_matrix_buffer].
        #[unsafe(method(setTransformationMatrixBuffer:))]
        #[unsafe(method_family = none)]
        pub fn set_transformation_matrix_buffer(
            &self,
            transformation_matrix_buffer: MTL4BufferRange,
        );

        /// Configures the layout for the transformation matrix in the transformation matrix buffer.
        ///
        /// You can provide matrices in column-major or row-major form, and this property allows you to
        /// control how Metal interprets them.
        ///
        /// Defaults to [`MTLMatrixLayout::ColumnMajor`](crate::MTLMatrixLayout::ColumnMajor).
        #[unsafe(method(transformationMatrixLayout))]
        #[unsafe(method_family = none)]
        pub fn transformation_matrix_layout(&self) -> MTLMatrixLayout;

        /// Sets [`transformation_matrix_layout`][Self::transformation_matrix_layout].
        #[unsafe(method(setTransformationMatrixLayout:))]
        #[unsafe(method_family = none)]
        pub fn set_transformation_matrix_layout(
            &self,
            transformation_matrix_layout: MTLMatrixLayout,
        );
    );
}

/// Methods declared on superclass `NSObject`.
impl MTL4AccelerationStructureMotionTriangleGeometryDescriptor {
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
impl MTL4AccelerationStructureMotionTriangleGeometryDescriptor {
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
        vertex_buffers: Option<MTL4BufferRange>,
        vertex_format: Option<MTLAttributeFormat>,
        vertex_stride: Option<usize>,
        index_buffer: Option<MTL4BufferRange>,
        index_type: Option<MTLIndexType>,
        triangle_count: Option<usize>,
        transformation_matrix_buffer: Option<MTL4BufferRange>,
        transformation_matrix_layout: Option<MTLMatrixLayout>,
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
        if let Some(vertex_buffers) = vertex_buffers {
            descriptor.set_vertex_buffers(vertex_buffers);
        }
        if let Some(vertex_format) = vertex_format {
            descriptor.set_vertex_format(vertex_format);
        }
        if let Some(vertex_stride) = vertex_stride {
            descriptor.set_vertex_stride(vertex_stride);
        }
        if let Some(index_buffer) = index_buffer {
            descriptor.set_index_buffer(index_buffer);
        }
        if let Some(index_type) = index_type {
            descriptor.set_index_type(index_type);
        }
        if let Some(triangle_count) = triangle_count {
            descriptor.set_triangle_count(triangle_count);
        }
        if let Some(transformation_matrix_buffer) = transformation_matrix_buffer {
            descriptor.set_transformation_matrix_buffer(transformation_matrix_buffer);
        }
        if let Some(transformation_matrix_layout) = transformation_matrix_layout {
            descriptor.set_transformation_matrix_layout(transformation_matrix_layout);
        }
        descriptor
    }
}
