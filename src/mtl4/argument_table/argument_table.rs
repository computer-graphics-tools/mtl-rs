use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSObjectProtocol, NSString};

use crate::*;

extern_protocol!(
    /// Manages and provides resource bindings for buffers, textures, sampler states, and other Metal resources.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4argumenttable?language=objc)
    ///
    /// # Thread safety
    ///
    /// [Apple's declaration](https://developer.apple.com/documentation/metal/mtl4argumenttable) has no `Sendable` conformance:
    ///
    /// > `protocol MTL4ArgumentTable : NSObjectProtocol`
    ///
    /// These bindings declare `Send + Sync` so a table can be moved and shared
    /// between threads; callers must not bind into it from several threads at once.
    pub unsafe trait MTL4ArgumentTable: NSObjectProtocol + Send + Sync {
        /// Binds the GPU address of an [`MTLBuffer`] to a buffer binding slot.
        ///
        /// `binding_index` must be less than the [`MTL4ArgumentTableDescriptor::max_buffer_bind_count`] of the
        /// descriptor you created this table from.
        #[unsafe(method(setAddress:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_address(
            &self,
            gpu_address: MTLGPUAddress,
            binding_index: usize,
        );

        /// Binds the GPU address of an [`MTLBuffer`] to a buffer binding slot, with a dynamic attribute stride.
        ///
        /// Requires [`MTL4ArgumentTableDescriptor::support_attribute_strides`] to be `true` on the descriptor you
        /// created this table from. `binding_index` must be less than its
        /// [`max_buffer_bind_count`](MTL4ArgumentTableDescriptor::max_buffer_bind_count).
        #[unsafe(method(setAddress:attributeStride:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_address_with_attribute_stride(
            &self,
            gpu_address: MTLGPUAddress,
            stride: usize,
            binding_index: usize,
        );

        /// Binds a resource to a buffer binding slot.
        ///
        /// `binding_index` must be less than the [`MTL4ArgumentTableDescriptor::max_buffer_bind_count`] of the
        /// descriptor you created this table from.
        #[unsafe(method(setResource:atBufferIndex:))]
        #[unsafe(method_family = none)]
        fn set_resource(
            &self,
            resource_id: MTLResourceID,
            binding_index: usize,
        );

        /// Binds an [`MTLTexture`] to a texture binding slot.
        ///
        /// `binding_index` must be less than the [`MTL4ArgumentTableDescriptor::max_texture_bind_count`] of the
        /// descriptor you created this table from.
        #[unsafe(method(setTexture:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_texture(
            &self,
            resource_id: MTLResourceID,
            binding_index: usize,
        );

        /// Binds an [`MTLSamplerState`] to a sampler state binding slot.
        ///
        /// `binding_index` must be less than the [`MTL4ArgumentTableDescriptor::max_sampler_state_bind_count`] of
        /// the descriptor you created this table from.
        #[unsafe(method(setSamplerState:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_sampler_state(
            &self,
            resource_id: MTLResourceID,
            binding_index: usize,
        );

        /// The device from which you created this argument table.
        #[unsafe(method(device))]
        #[unsafe(method_family = none)]
        fn device(&self) -> Retained<ProtocolObject<dyn MTLDevice>>;
    }
);

/// String-returning [`MTL4ArgumentTable`] methods.
pub trait MTL4ArgumentTableExt: MTL4ArgumentTable + Message {
    /// The optional label of this argument table, for debugging purposes.
    ///
    /// Set it with [`MTL4ArgumentTableDescriptor::set_label`] before creating the table.
    fn label(&self) -> Option<String>;
}

impl<T: MTL4ArgumentTable + Message> MTL4ArgumentTableExt for T {
    fn label(&self) -> Option<String> {
        let s: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        s.map(|v| v.to_string())
    }
}
