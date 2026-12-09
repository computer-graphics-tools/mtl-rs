mod vertex_buffer_layout_descriptor;
mod vertex_buffer_layout_descriptor_array;
mod vertex_descriptor;
mod vertex_format;
mod vertex_step_function;

#[cfg(feature = "bon")]
pub use vertex_buffer_layout_descriptor::MTLVertexBufferLayoutDescriptorBuilder;
pub use vertex_buffer_layout_descriptor::{MTL_BUFFER_LAYOUT_STRIDE_DYNAMIC, MTLVertexBufferLayoutDescriptor};
pub use vertex_buffer_layout_descriptor_array::MTLVertexBufferLayoutDescriptorArray;
pub use vertex_descriptor::{MTLVertexAttributeDescriptor, MTLVertexAttributeDescriptorArray, MTLVertexDescriptor};
#[cfg(feature = "bon")]
pub use vertex_descriptor::{MTLVertexAttributeDescriptorBuilder, MTLVertexDescriptorBuilder};
pub use vertex_format::MTLVertexFormat;
pub use vertex_step_function::MTLVertexStepFunction;
