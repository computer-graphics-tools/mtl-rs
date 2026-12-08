use objc2::{
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol, NSString};

use crate::MTLBuffer;

extern_class!(
    /// Base class for all geometry descriptors.
    ///
    /// Do not use this class directly. Use one of the derived classes instead.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlaccelerationstructuregeometrydescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLAccelerationStructureGeometryDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLAccelerationStructureGeometryDescriptor {}
);

unsafe impl CopyingHelper for MTLAccelerationStructureGeometryDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLAccelerationStructureGeometryDescriptor {}
);

impl MTLAccelerationStructureGeometryDescriptor {
    extern_methods!(
        /// Offset this geometry adds when indexing into the intersection function table.
        #[unsafe(method(intersectionFunctionTableOffset))]
        #[unsafe(method_family = none)]
        pub fn intersection_function_table_offset(&self) -> usize;

        /// Sets [`intersection_function_table_offset`][Self::intersection_function_table_offset].
        #[unsafe(method(setIntersectionFunctionTableOffset:))]
        #[unsafe(method_family = none)]
        pub fn set_intersection_function_table_offset(
            &self,
            intersection_function_table_offset: usize,
        );

        /// Whether the geometry is opaque.
        #[unsafe(method(opaque))]
        #[unsafe(method_family = none)]
        pub fn opaque(&self) -> bool;

        /// Sets [`opaque`][Self::opaque].
        #[unsafe(method(setOpaque:))]
        #[unsafe(method_family = none)]
        pub fn set_opaque(
            &self,
            opaque: bool,
        );

        /// Whether intersection functions may be invoked more than once per ray/primitive intersection.
        /// Defaults to `true`.
        #[unsafe(method(allowDuplicateIntersectionFunctionInvocation))]
        #[unsafe(method_family = none)]
        pub fn allow_duplicate_intersection_function_invocation(&self) -> bool;

        /// Sets
        /// [`allow_duplicate_intersection_function_invocation`][Self::allow_duplicate_intersection_function_invocation].
        #[unsafe(method(setAllowDuplicateIntersectionFunctionInvocation:))]
        #[unsafe(method_family = none)]
        pub fn set_allow_duplicate_intersection_function_invocation(
            &self,
            allow_duplicate_intersection_function_invocation: bool,
        );

        /// Data buffer containing per-primitive data.
        ///
        /// May be `None`.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(primitiveDataBuffer))]
        #[unsafe(method_family = none)]
        pub fn primitive_data_buffer(&self) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>>;

        /// Sets [`primitive_data_buffer`][Self::primitive_data_buffer].
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(setPrimitiveDataBuffer:))]
        #[unsafe(method_family = none)]
        pub fn set_primitive_data_buffer(
            &self,
            primitive_data_buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
        );

        /// Primitive data buffer offset in bytes.
        ///
        /// Must be aligned to the platform's buffer offset alignment. Defaults to 0 bytes.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(primitiveDataBufferOffset))]
        #[unsafe(method_family = none)]
        pub fn primitive_data_buffer_offset(&self) -> usize;

        /// Sets [`primitive_data_buffer_offset`][Self::primitive_data_buffer_offset].
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(setPrimitiveDataBufferOffset:))]
        #[unsafe(method_family = none)]
        pub fn set_primitive_data_buffer_offset(
            &self,
            primitive_data_buffer_offset: usize,
        );

        /// Stride, in bytes, between per-primitive data in the primitive data buffer.
        ///
        /// Must be at least [`primitive_data_element_size`][Self::primitive_data_element_size] and must be a
        /// multiple of 4 bytes. Defaults to 0 bytes. Assumed to be equal to
        /// [`primitive_data_element_size`][Self::primitive_data_element_size] if zero.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(primitiveDataStride))]
        #[unsafe(method_family = none)]
        pub fn primitive_data_stride(&self) -> usize;

        /// Sets [`primitive_data_stride`][Self::primitive_data_stride].
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(setPrimitiveDataStride:))]
        #[unsafe(method_family = none)]
        pub fn set_primitive_data_stride(
            &self,
            primitive_data_stride: usize,
        );

        /// Size, in bytes, of the data for each primitive in the primitive data buffer.
        ///
        /// Must be at most [`primitive_data_stride`][Self::primitive_data_stride] and must be a multiple of 4
        /// bytes. Defaults to 0 bytes.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(primitiveDataElementSize))]
        #[unsafe(method_family = none)]
        pub fn primitive_data_element_size(&self) -> usize;

        /// Sets [`primitive_data_element_size`][Self::primitive_data_element_size].
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(setPrimitiveDataElementSize:))]
        #[unsafe(method_family = none)]
        pub fn set_primitive_data_element_size(
            &self,
            primitive_data_element_size: usize,
        );
    );
}

impl MTLAccelerationStructureGeometryDescriptor {
    /// Label of the geometry, for debugging.
    ///
    /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
    pub fn label(&self) -> Option<String> {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        label.map(|l| l.to_string())
    }

    /// Sets [`label`][Self::label].
    ///
    /// Availability: macOS 12.0+, iOS 15.0+, tvOS 16.0+
    pub fn set_label(
        &self,
        label: Option<&str>,
    ) {
        unsafe {
            let _: () = msg_send![self, setLabel: label.map(NSString::from_str).as_deref()];
        }
    }
}

/// Methods declared on superclass `NSObject`.
impl MTLAccelerationStructureGeometryDescriptor {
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
