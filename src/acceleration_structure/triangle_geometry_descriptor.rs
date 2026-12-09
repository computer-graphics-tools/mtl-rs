use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use crate::{MTLAccelerationStructureGeometryDescriptor, MTLAttributeFormat, MTLBuffer, MTLIndexType, MTLMatrixLayout};

extern_class!(
    /// Descriptor for triangle geometry.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlaccelerationstructuretrianglegeometrydescriptor?language=objc)
    #[unsafe(super(MTLAccelerationStructureGeometryDescriptor, NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLAccelerationStructureTriangleGeometryDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLAccelerationStructureTriangleGeometryDescriptor {}
);

unsafe impl CopyingHelper for MTLAccelerationStructureTriangleGeometryDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLAccelerationStructureTriangleGeometryDescriptor {}
);

impl MTLAccelerationStructureTriangleGeometryDescriptor {
    extern_methods!(
        /// Vertex buffer containing triangle vertices.
        ///
        /// Each vertex position must be formatted according to the vertex format. Must not be `None`.
        #[unsafe(method(vertexBuffer))]
        #[unsafe(method_family = none)]
        pub fn vertex_buffer(&self) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>>;

        /// Sets [`vertex_buffer`][Self::vertex_buffer].
        #[unsafe(method(setVertexBuffer:))]
        #[unsafe(method_family = none)]
        pub fn set_vertex_buffer(
            &self,
            vertex_buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
        );

        /// Vertex buffer offset.
        ///
        /// Must be a multiple of the vertex stride and must be aligned to the platform's buffer offset
        /// alignment.
        #[unsafe(method(vertexBufferOffset))]
        #[unsafe(method_family = none)]
        pub fn vertex_buffer_offset(&self) -> usize;

        /// Sets [`vertex_buffer_offset`][Self::vertex_buffer_offset].
        #[unsafe(method(setVertexBufferOffset:))]
        #[unsafe(method_family = none)]
        pub fn set_vertex_buffer_offset(
            &self,
            vertex_buffer_offset: usize,
        );

        /// Format type of the vertex buffer.
        ///
        /// Defaults to [`MTLAttributeFormat::FLOAT3`](crate::MTLAttributeFormat::FLOAT3) (packed).
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(vertexFormat))]
        #[unsafe(method_family = none)]
        pub fn vertex_format(&self) -> MTLAttributeFormat;

        /// Sets [`vertex_format`][Self::vertex_format].
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(setVertexFormat:))]
        #[unsafe(method_family = none)]
        pub fn set_vertex_format(
            &self,
            vertex_format: MTLAttributeFormat,
        );

        /// Stride, in bytes, between vertices in the vertex buffer.
        ///
        /// Must be a multiple of the vertex format data type size and must be aligned to the vertex format
        /// data type's alignment. Defaults to 0, which will result in a stride of the vertex format data
        /// size.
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

        /// Optional index buffer containing references to vertices in the vertex buffer.
        ///
        /// May be `None`.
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

        /// Number of triangles.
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

        /// Buffer containing packed float4x3 transformation matrix.
        ///
        /// Transform is applied to the vertex data when building the acceleration structure. Input vertex
        /// buffers are not modified. When set to `None`, transformation matrix is not applied to vertex data.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(transformationMatrixBuffer))]
        #[unsafe(method_family = none)]
        pub fn transformation_matrix_buffer(&self) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>>;

        /// Sets [`transformation_matrix_buffer`][Self::transformation_matrix_buffer].
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(setTransformationMatrixBuffer:))]
        #[unsafe(method_family = none)]
        pub fn set_transformation_matrix_buffer(
            &self,
            transformation_matrix_buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
        );

        /// Transformation matrix buffer offset.
        ///
        /// Must be a multiple of 4 bytes. Defaults to 0.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(transformationMatrixBufferOffset))]
        #[unsafe(method_family = none)]
        pub fn transformation_matrix_buffer_offset(&self) -> usize;

        /// Sets [`transformation_matrix_buffer_offset`][Self::transformation_matrix_buffer_offset].
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(setTransformationMatrixBufferOffset:))]
        #[unsafe(method_family = none)]
        pub fn set_transformation_matrix_buffer_offset(
            &self,
            transformation_matrix_buffer_offset: usize,
        );

        /// Matrix layout for the transformation matrix in the transformation matrix buffer.
        ///
        /// Defaults to [`MTLMatrixLayout::ColumnMajor`](crate::MTLMatrixLayout::ColumnMajor).
        ///
        /// Availability: macOS 15.0+, iOS 18.0+, tvOS 18.1+, visionOS 2.1+
        #[unsafe(method(transformationMatrixLayout))]
        #[unsafe(method_family = none)]
        pub fn transformation_matrix_layout(&self) -> MTLMatrixLayout;

        /// Sets [`transformation_matrix_layout`][Self::transformation_matrix_layout].
        ///
        /// Availability: macOS 15.0+, iOS 18.0+, tvOS 18.1+, visionOS 2.1+
        #[unsafe(method(setTransformationMatrixLayout:))]
        #[unsafe(method_family = none)]
        pub fn set_transformation_matrix_layout(
            &self,
            transformation_matrix_layout: MTLMatrixLayout,
        );

        /// Creates a descriptor with default property values.
        #[unsafe(method(descriptor))]
        #[unsafe(method_family = none)]
        pub fn descriptor() -> Retained<Self>;
    );
}

/// Methods declared on superclass `NSObject`.
impl MTLAccelerationStructureTriangleGeometryDescriptor {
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
