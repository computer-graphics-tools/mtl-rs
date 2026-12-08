use objc2::{Message, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::NSString;

use crate::{util::ref_slice_as_ptr, *};

/// Rust-native wrappers for [`MTL4CommandQueue`] methods that take Foundation strings or C arrays.
pub trait MTL4CommandQueueExt: MTL4CommandQueue + Message {
    /// Obtains this queue's optional label for debugging purposes.
    fn label(&self) -> Option<String> {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        label.map(|label| label.to_string())
    }

    /// Enqueues command buffers for execution.
    ///
    /// The order of the command buffers in `command_buffers` is meaningful, especially when it contains
    /// suspending/resuming render passes. A suspending/resuming render pass is a render pass you create
    /// by calling [`MTL4CommandBuffer::render_command_encoder_with_options`] with
    /// [`MTL4RenderEncoderOptions::Suspending`] or [`MTL4RenderEncoderOptions::Resuming`].
    ///
    /// If your command buffers contain suspend/resume render passes, ensure that the first command
    /// buffer only suspends, and the last one only resumes. Additionally, make sure that all
    /// intermediate command buffers are both suspending and resuming.
    fn commit(
        &self,
        command_buffers: &[&ProtocolObject<dyn MTL4CommandBuffer>],
    ) {
        let ptr = ref_slice_as_ptr(command_buffers);
        unsafe { msg_send![self, commit: ptr, count: command_buffers.len()] }
    }

    /// Enqueues command buffers for execution with a set of options that configure the commit
    /// operation.
    ///
    /// The order of the command buffers in `command_buffers` is meaningful, especially when it contains
    /// suspending/resuming render passes. A suspending/resuming render pass is a render pass you create
    /// by calling [`MTL4CommandBuffer::render_command_encoder_with_options`] with
    /// [`MTL4RenderEncoderOptions::Suspending`] or [`MTL4RenderEncoderOptions::Resuming`].
    ///
    /// If your command buffers contain suspend/resume render passes, ensure that the first command
    /// buffer only suspends, and the last one only resumes. Additionally, make sure that all
    /// intermediate command buffers are both suspending and resuming.
    ///
    /// When you commit work from multiple threads, modifying and reusing the same `options` instance,
    /// you are responsible for externally synchronizing access to it.
    fn commit_with_options(
        &self,
        command_buffers: &[&ProtocolObject<dyn MTL4CommandBuffer>],
        options: &MTL4CommitOptions,
    ) {
        let ptr = ref_slice_as_ptr(command_buffers);
        unsafe { msg_send![self, commit: ptr, count: command_buffers.len(), options: options] }
    }

    /// Marks residency sets as part of this command queue.
    ///
    /// Ensures that Metal makes `residency_sets` resident during the execution of all command buffers
    /// you commit to this command queue.
    ///
    /// Each command queue supports up to 32 unique residency set instances.
    fn add_residency_sets(
        &self,
        residency_sets: &[&ProtocolObject<dyn MTLResidencySet>],
    ) {
        let ptr = ref_slice_as_ptr(residency_sets);
        unsafe { msg_send![self, addResidencySets: ptr, count: residency_sets.len()] }
    }

    /// Removes multiple residency sets from the command queue.
    ///
    /// After calling this method, only the remaining residency sets remain resident during the
    /// execution of the command buffers you commit to this command queue.
    fn remove_residency_sets(
        &self,
        residency_sets: &[&ProtocolObject<dyn MTLResidencySet>],
    ) {
        let ptr = ref_slice_as_ptr(residency_sets);
        unsafe { msg_send![self, removeResidencySets: ptr, count: residency_sets.len()] }
    }

    /// Updates multiple regions within a placement sparse texture to alias specific tiles of a Metal
    /// heap.
    ///
    /// `heap` can be `None` only when you perform unmap operations. Otherwise, you are responsible for
    /// passing a heap of type [`MTLHeapType::PLACEMENT`] whose
    /// [`max_compatible_placement_sparse_page_size`](MTLHeapDescriptor::max_compatible_placement_sparse_page_size)
    /// is at least the texture's
    /// [`placement_sparse_page_size`](MTLTextureDescriptor::placement_sparse_page_size).
    ///
    /// When performing a sparse mapping update, you are responsible for issuing a barrier against
    /// [`MTLStages::ResourceState`].
    ///
    /// You can determine the sparse texture tier with [`MTLTexture::sparse_texture_tier`].
    fn update_texture_mappings(
        &self,
        texture: &ProtocolObject<dyn MTLTexture>,
        heap: Option<&ProtocolObject<dyn MTLHeap>>,
        operations: &[MTL4UpdateSparseTextureMappingOperation],
    ) {
        unsafe {
            msg_send![
                self,
                updateTextureMappings: texture,
                heap: heap,
                operations: operations.as_ptr(),
                count: operations.len()
            ]
        }
    }

    /// Copies multiple regions within a source placement sparse texture to a destination placement
    /// sparse texture.
    ///
    /// You are responsible for ensuring `source` and `destination` have the same
    /// [`placement_sparse_page_size`](MTLTextureDescriptor::placement_sparse_page_size), and that they
    /// don't use the same aliased tiles at the same time.
    ///
    /// If a sparse texture and a sparse buffer share the same backing tiles, neither provides a
    /// meaningful view of the other resource's data.
    fn copy_texture_mappings(
        &self,
        source: &ProtocolObject<dyn MTLTexture>,
        destination: &ProtocolObject<dyn MTLTexture>,
        operations: &[MTL4CopySparseTextureMappingOperation],
    ) {
        unsafe {
            msg_send![
                self,
                copyTextureMappingsFromTexture: source,
                toTexture: destination,
                operations: operations.as_ptr(),
                count: operations.len()
            ]
        }
    }

    /// Updates multiple regions within a placement sparse buffer to alias specific tiles from a Metal
    /// heap.
    ///
    /// `heap` can be `None` only when you perform unmap operations. Otherwise, you are responsible for
    /// passing a heap of type [`MTLHeapType::PLACEMENT`] whose
    /// [`max_compatible_placement_sparse_page_size`](MTLHeapDescriptor::max_compatible_placement_sparse_page_size)
    /// is at least the placement sparse page size you chose when creating `buffer`.
    fn update_buffer_mappings(
        &self,
        buffer: &ProtocolObject<dyn MTLBuffer>,
        heap: Option<&ProtocolObject<dyn MTLHeap>>,
        operations: &[MTL4UpdateSparseBufferMappingOperation],
    ) {
        unsafe {
            msg_send![
                self,
                updateBufferMappings: buffer,
                heap: heap,
                operations: operations.as_ptr(),
                count: operations.len()
            ]
        }
    }

    /// Copies multiple offsets within a source placement sparse buffer to a destination placement
    /// sparse buffer.
    ///
    /// You are responsible for ensuring `source` and `destination` were created with the same placement
    /// sparse page size, and that they don't use the same aliased tiles at the same time.
    ///
    /// If a sparse texture and a sparse buffer share the same backing tiles, neither provides a
    /// meaningful view of the other resource's data.
    fn copy_buffer_mappings(
        &self,
        source: &ProtocolObject<dyn MTLBuffer>,
        destination: &ProtocolObject<dyn MTLBuffer>,
        operations: &[MTL4CopySparseBufferMappingOperation],
    ) {
        unsafe {
            msg_send![
                self,
                copyBufferMappingsFromBuffer: source,
                toBuffer: destination,
                operations: operations.as_ptr(),
                count: operations.len()
            ]
        }
    }
}

impl<T: MTL4CommandQueue + Message> MTL4CommandQueueExt for T {}
