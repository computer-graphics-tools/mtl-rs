use core::ops::Range;

use objc2::{Message, extern_protocol, msg_send, runtime::ProtocolObject};
use objc2_foundation::NSRange;

use crate::{
    MTLBuffer, MTLFunctionHandle, MTLIntersectionFunctionSignature, MTLResource, MTLResourceID,
    MTLVisibleFunctionTable,
    util::{checked_range, opt_ref_slice_as_ptr},
};

extern_protocol!(
    /// A table of intersection functions that a ray intersector can call.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlintersectionfunctiontable?language=objc)
    ///
    /// # Thread safety
    ///
    /// `Send + Sync` through [`MTLAllocation`](crate::MTLAllocation). Writing distinct indices from different
    /// threads is fine; writing the same index from two threads at once is a race.
    ///
    /// # Safety
    ///
    /// Implementors must be Objective-C objects that conform to the `MTLIntersectionFunctionTable` protocol.
    pub unsafe trait MTLIntersectionFunctionTable: MTLResource {
        /// Binds a buffer to the intersection functions at the given buffer index.
        #[unsafe(method(setBuffer:offset:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_buffer(
            &self,
            buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
            offset: usize,
            index: usize,
        );

        /// Handle of the GPU resource suitable for storing in an argument buffer.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(gpuResourceID))]
        #[unsafe(method_family = none)]
        fn gpu_resource_id(&self) -> MTLResourceID;

        /// Sets the intersection function at the given table index.
        #[unsafe(method(setFunction:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_function(
            &self,
            function: Option<&ProtocolObject<dyn MTLFunctionHandle>>,
            index: usize,
        );

        /// Initializes the function at the given index with a triangle intersection function with the given
        /// signature which always accepts ray/triangle intersections.
        ///
        /// If this method is not called and an intersection function is not otherwise set at the given index,
        /// ray/triangle intersections will be ignored if a call to the function at the given index would be
        /// required. Ray/triangle intersections are always accepted if an intersection function table is not
        /// provided.
        #[unsafe(method(setOpaqueTriangleIntersectionFunctionWithSignature:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_opaque_triangle_intersection_function(
            &self,
            signature: MTLIntersectionFunctionSignature,
            index: usize,
        );

        /// Initializes the function at the given index with a curve intersection function with the given
        /// signature which always accepts ray/curve intersections.
        ///
        /// If this method is not called and an intersection function is not otherwise set at the given index,
        /// ray/curve intersections will be ignored if a call to the function at the given index would be
        /// required. Ray/curve intersections are always accepted if an intersection function table is not
        /// provided.
        #[unsafe(method(setOpaqueCurveIntersectionFunctionWithSignature:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_opaque_curve_intersection_function(
            &self,
            signature: MTLIntersectionFunctionSignature,
            index: usize,
        );

        /// Binds a visible function table to the intersection functions at the given buffer index.
        #[unsafe(method(setVisibleFunctionTable:atBufferIndex:))]
        #[unsafe(method_family = none)]
        fn set_visible_function_table(
            &self,
            function_table: Option<&ProtocolObject<dyn MTLVisibleFunctionTable>>,
            buffer_index: usize,
        );
    }
);

/// Slice- and range-taking methods of [`MTLIntersectionFunctionTable`].
pub trait MTLIntersectionFunctionTableExt: MTLIntersectionFunctionTable + Message {
    /// Binds `buffers` at `offsets` to the buffer indices in `range`.
    ///
    /// # Panics
    ///
    /// Panics if `buffers` and `offsets` differ in length, if `range.end < range.start`, or if `range` does
    /// not have the same length as `buffers`.
    fn set_buffers(
        &self,
        buffers: &[Option<&ProtocolObject<dyn MTLBuffer>>],
        offsets: &[usize],
        range: Range<usize>,
    ) where
        Self: Sized,
    {
        assert_eq!(buffers.len(), offsets.len(), "buffer and offset slices must have equal lengths");
        let range = checked_range(range, buffers.len());
        let ptr = opt_ref_slice_as_ptr(buffers);
        unsafe { msg_send![self, setBuffers: ptr, offsets: offsets.as_ptr(), withRange: range] }
    }

    /// Sets `functions` at the table indices in `range`.
    ///
    /// # Panics
    ///
    /// Panics if `range.end < range.start` or if `range` does not have the same length as `functions`.
    fn set_functions(
        &self,
        functions: &[Option<&ProtocolObject<dyn MTLFunctionHandle>>],
        range: Range<usize>,
    ) where
        Self: Sized,
    {
        let range = checked_range(range, functions.len());
        let ptr = opt_ref_slice_as_ptr(functions);
        unsafe { msg_send![self, setFunctions: ptr, withRange: range] }
    }

    /// Binds `function_tables` to the buffer indices in `buffer_range`.
    ///
    /// # Panics
    ///
    /// Panics if `buffer_range.end < buffer_range.start` or if `buffer_range` does not have the same length
    /// as `function_tables`.
    fn set_visible_function_tables(
        &self,
        function_tables: &[Option<&ProtocolObject<dyn MTLVisibleFunctionTable>>],
        buffer_range: Range<usize>,
    ) where
        Self: Sized,
    {
        let range = checked_range(buffer_range, function_tables.len());
        let ptr = opt_ref_slice_as_ptr(function_tables);
        unsafe { msg_send![self, setVisibleFunctionTables: ptr, withBufferRange: range] }
    }

    /// Initializes the functions in `range` with a triangle intersection function with the given signature
    /// which always accepts ray/triangle intersections.
    ///
    /// If this method is not called and an intersection function is not otherwise set at an index in the given
    /// range, ray/triangle intersections will be ignored if a call to the function at that index would be
    /// required. Ray/triangle intersections are always accepted if an intersection function table is not
    /// provided.
    ///
    /// # Panics
    ///
    /// Panics if `range.end < range.start`.
    fn set_opaque_triangle_intersection_functions(
        &self,
        signature: MTLIntersectionFunctionSignature,
        range: Range<usize>,
    ) where
        Self: Sized,
    {
        let range = NSRange::from(range);
        unsafe { msg_send![self, setOpaqueTriangleIntersectionFunctionWithSignature: signature, withRange: range] }
    }

    /// Initializes the functions in `range` with a curve intersection function with the given signature which
    /// always accepts ray/curve intersections.
    ///
    /// If this method is not called and an intersection function is not otherwise set at an index in the given
    /// range, ray/curve intersections will be ignored if a call to the function at that index would be
    /// required. Ray/curve intersections are always accepted if an intersection function table is not provided.
    ///
    /// # Panics
    ///
    /// Panics if `range.end < range.start`.
    fn set_opaque_curve_intersection_functions(
        &self,
        signature: MTLIntersectionFunctionSignature,
        range: Range<usize>,
    ) where
        Self: Sized,
    {
        let range = NSRange::from(range);
        unsafe { msg_send![self, setOpaqueCurveIntersectionFunctionWithSignature: signature, withRange: range] }
    }
}

impl<T: MTLIntersectionFunctionTable + Message> MTLIntersectionFunctionTableExt for T {}
