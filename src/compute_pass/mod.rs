mod compute_pass_descriptor;
mod sample_buffer_attachment_descriptor;
mod sample_buffer_attachment_descriptor_array;

pub use compute_pass_descriptor::MTLComputePassDescriptor;
#[cfg(feature = "bon")]
pub use compute_pass_descriptor::MTLComputePassDescriptorBuilder;
pub use sample_buffer_attachment_descriptor::MTLComputePassSampleBufferAttachmentDescriptor;
#[cfg(feature = "bon")]
pub use sample_buffer_attachment_descriptor::MTLComputePassSampleBufferAttachmentDescriptorBuilder;
pub use sample_buffer_attachment_descriptor_array::MTLComputePassSampleBufferAttachmentDescriptorArray;
