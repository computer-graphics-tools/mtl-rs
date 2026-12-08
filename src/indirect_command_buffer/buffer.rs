use core::ops::Range;

use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::NSRange;

use crate::{MTLIndirectComputeCommand, MTLIndirectRenderCommand, MTLResource, types::MTLResourceID};

extern_protocol!(
    /// A buffer of render or compute commands that the CPU or GPU encodes for later execution.
    ///
    /// Availability: macOS 10.14+, iOS 12.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlindirectcommandbuffer?language=objc)
    pub unsafe trait MTLIndirectCommandBuffer: MTLResource {
        /// The number of commands the buffer can hold.
        #[unsafe(method(size))]
        #[unsafe(method_family = none)]
        fn size(&self) -> usize;

        /// The handle of the GPU resource, suitable for storing in an argument buffer.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(gpuResourceID))]
        #[unsafe(method_family = none)]
        fn gpu_resource_id(&self) -> MTLResourceID;
    }
);

/// Bounds-checked command access and reset for [`MTLIndirectCommandBuffer`].
pub trait MTLIndirectCommandBufferExt: MTLIndirectCommandBuffer + Message {
    /// Returns the render command at `command_index` for encoding on the CPU.
    ///
    /// # Panics
    ///
    /// Panics if `command_index` is not less than [`size`](MTLIndirectCommandBuffer::size).
    fn indirect_render_command(
        &self,
        command_index: usize,
    ) -> Retained<ProtocolObject<dyn MTLIndirectRenderCommand>>
    where
        Self: Sized,
    {
        assert!(command_index < self.size(), "command index out of bounds");
        unsafe { msg_send![self, indirectRenderCommandAtIndex: command_index] }
    }

    /// Returns the compute command at `command_index` for encoding on the CPU.
    ///
    /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 13.0+
    ///
    /// # Panics
    ///
    /// Panics if `command_index` is not less than [`size`](MTLIndirectCommandBuffer::size).
    fn indirect_compute_command(
        &self,
        command_index: usize,
    ) -> Retained<ProtocolObject<dyn MTLIndirectComputeCommand>>
    where
        Self: Sized,
    {
        assert!(command_index < self.size(), "command index out of bounds");
        unsafe { msg_send![self, indirectComputeCommandAtIndex: command_index] }
    }

    /// Resets the commands in `range`.
    ///
    /// # Panics
    ///
    /// Panics if `range.start` exceeds `range.end`, or if `range.end` exceeds
    /// [`size`](MTLIndirectCommandBuffer::size).
    fn reset(
        &self,
        range: Range<usize>,
    ) where
        Self: Sized,
    {
        assert!(range.end <= self.size(), "range out of bounds");
        let range = NSRange::from(range);
        unsafe {
            let _: () = msg_send![self, resetWithRange: range];
        }
    }
}

impl<T: MTLIndirectCommandBuffer + Message> MTLIndirectCommandBufferExt for T {}
