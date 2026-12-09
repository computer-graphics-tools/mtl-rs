use std::sync::MutexGuard;

use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSObjectProtocol, NSString};

use crate::{
    util::{argument_table_descriptor, lock_object},
    *,
};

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
    /// It is `Send + Sync` so tables can be shared between threads. Binders on the same table take a
    /// lock, so concurrent binds run one at a time. Encoders read the bound table on the CPU at every
    /// draw, dispatch and execute call without that lock: rebinding a table while another thread
    /// encodes with it is a documented gap that the type system does not prevent.
    pub unsafe trait MTL4ArgumentTable: NSObjectProtocol + Send + Sync {
        /// The device from which you created this argument table.
        #[unsafe(method(device))]
        #[unsafe(method_family = none)]
        fn device(&self) -> Retained<ProtocolObject<dyn MTLDevice>>;
    }
);

/// Bounds-checked binders and the label of an [`MTL4ArgumentTable`].
///
/// The binders accept only tables from
/// [`MTLDeviceExt::new_argument_table_with_descriptor`], which records the descriptor's slot counts.
pub trait MTL4ArgumentTableExt: MTL4ArgumentTable + Message {
    /// Binds the GPU address of an [`MTLBuffer`] to a buffer binding slot.
    ///
    /// # Panics
    ///
    /// Panics if `binding_index` is not less than the descriptor's
    /// [`max_buffer_bind_count`](MTL4ArgumentTableDescriptor::max_buffer_bind_count), or if the crate did not
    /// create this table.
    fn set_address(
        &self,
        gpu_address: MTLGPUAddress,
        binding_index: usize,
    ) {
        let _guard = lock_slot(self, MTL4ArgumentTableDescriptor::max_buffer_bind_count, binding_index);
        let _: () = unsafe { msg_send![self, setAddress: gpu_address, atIndex: binding_index] };
    }

    /// Binds the GPU address of an [`MTLBuffer`] to a buffer binding slot, with a dynamic attribute stride.
    ///
    /// # Panics
    ///
    /// Panics if the descriptor did not set
    /// [`support_attribute_strides`](MTL4ArgumentTableDescriptor::support_attribute_strides), if
    /// `binding_index` is not less than its
    /// [`max_buffer_bind_count`](MTL4ArgumentTableDescriptor::max_buffer_bind_count), or if the crate did not
    /// create this table.
    fn set_address_with_attribute_stride(
        &self,
        gpu_address: MTLGPUAddress,
        stride: usize,
        binding_index: usize,
    ) {
        let _guard = lock_slot(self, MTL4ArgumentTableDescriptor::max_buffer_bind_count, binding_index);
        assert!(
            argument_table_descriptor(self).support_attribute_strides(),
            "argument table descriptor does not support attribute strides"
        );
        let _: () =
            unsafe { msg_send![self, setAddress: gpu_address, attributeStride: stride, atIndex: binding_index] };
    }

    /// Binds a resource to a buffer binding slot.
    ///
    /// # Panics
    ///
    /// Panics if `binding_index` is not less than the descriptor's
    /// [`max_buffer_bind_count`](MTL4ArgumentTableDescriptor::max_buffer_bind_count), or if the crate did not
    /// create this table.
    fn set_resource(
        &self,
        resource_id: MTLResourceID,
        binding_index: usize,
    ) {
        let _guard = lock_slot(self, MTL4ArgumentTableDescriptor::max_buffer_bind_count, binding_index);
        let _: () = unsafe { msg_send![self, setResource: resource_id, atBufferIndex: binding_index] };
    }

    /// Binds an [`MTLTexture`] to a texture binding slot.
    ///
    /// # Panics
    ///
    /// Panics if `binding_index` is not less than the descriptor's
    /// [`max_texture_bind_count`](MTL4ArgumentTableDescriptor::max_texture_bind_count), or if the crate did not
    /// create this table.
    fn set_texture(
        &self,
        resource_id: MTLResourceID,
        binding_index: usize,
    ) {
        let _guard = lock_slot(self, MTL4ArgumentTableDescriptor::max_texture_bind_count, binding_index);
        let _: () = unsafe { msg_send![self, setTexture: resource_id, atIndex: binding_index] };
    }

    /// Binds an [`MTLSamplerState`] to a sampler state binding slot.
    ///
    /// # Panics
    ///
    /// Panics if `binding_index` is not less than the descriptor's
    /// [`max_sampler_state_bind_count`](MTL4ArgumentTableDescriptor::max_sampler_state_bind_count), or if the
    /// crate did not create this table.
    fn set_sampler_state(
        &self,
        resource_id: MTLResourceID,
        binding_index: usize,
    ) {
        let _guard = lock_slot(self, MTL4ArgumentTableDescriptor::max_sampler_state_bind_count, binding_index);
        let _: () = unsafe { msg_send![self, setSamplerState: resource_id, atIndex: binding_index] };
    }

    /// The optional label of this argument table, for debugging purposes.
    ///
    /// Set it with [`MTL4ArgumentTableDescriptor::set_label`] before creating the table.
    fn label(&self) -> Option<String> {
        let s: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        s.map(|v| v.to_string())
    }
}

impl<T: MTL4ArgumentTable + Message> MTL4ArgumentTableExt for T {}

/// Locks `table` and panics unless `binding_index` is below the slot count `limit` reads from its descriptor.
fn lock_slot<T: Message + ?Sized>(
    table: &T,
    limit: fn(&MTL4ArgumentTableDescriptor) -> usize,
    binding_index: usize,
) -> MutexGuard<'static, ()> {
    let guard = lock_object(table);
    let slot_count = limit(argument_table_descriptor(table));
    assert!(binding_index < slot_count, "binding index {binding_index} out of range for {slot_count} slots");
    guard
}

#[cfg(test)]
mod tests {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    use crate::{MTL4ArgumentTableDescriptor, MTL4ArgumentTableExt, MTLDevice, MTLDeviceExt};

    #[test]
    fn binders_reject_indices_past_the_descriptor_limits_and_stay_usable() {
        let device = <dyn MTLDevice>::system_default().expect("Metal device");
        let descriptor = MTL4ArgumentTableDescriptor::new();
        descriptor.set_max_buffer_bind_count(1);
        let table = device.new_argument_table_with_descriptor(&descriptor).expect("argument table");
        table.set_address(0, 0);
        assert!(catch_unwind(AssertUnwindSafe(|| table.set_address(0, 1))).is_err());
        assert!(catch_unwind(AssertUnwindSafe(|| table.set_address_with_attribute_stride(0, 4, 0))).is_err());
        table.set_address(0, 0);
    }
}
