use core::ops::Range;

use objc2::{Message, extern_protocol, msg_send, runtime::ProtocolObject};

use crate::{
    MTLFunctionHandle, MTLResource, MTLResourceID,
    util::{checked_range, opt_ref_slice_as_ptr},
};

extern_protocol!(
    /// A table of visible functions that shaders can call through function pointers.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+, tvOS 16.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlvisiblefunctiontable?language=objc)
    ///
    /// # Thread safety
    ///
    /// `Send + Sync` through [`MTLAllocation`](crate::MTLAllocation). Writing distinct indices from different
    /// threads is fine; writing the same index from two threads at once is a race.
    pub unsafe trait MTLVisibleFunctionTable: MTLResource {
        /// Handle of the GPU resource suitable for storing in an argument buffer.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(gpuResourceID))]
        #[unsafe(method_family = none)]
        fn gpu_resource_id(&self) -> MTLResourceID;

        /// Sets the function at the given table index.
        #[unsafe(method(setFunction:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_function(
            &self,
            function: Option<&ProtocolObject<dyn MTLFunctionHandle>>,
            index: usize,
        );
    }
);

/// Slice-taking methods of [`MTLVisibleFunctionTable`].
pub trait MTLVisibleFunctionTableExt: MTLVisibleFunctionTable + Message {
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
}

impl<T: MTLVisibleFunctionTable + Message> MTLVisibleFunctionTableExt for T {}
