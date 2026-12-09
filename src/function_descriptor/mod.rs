mod descriptor;
mod intersection_function_descriptor;
mod options;

pub use descriptor::MTLFunctionDescriptor;
#[cfg(feature = "bon")]
pub use descriptor::MTLFunctionDescriptorBuilder;
pub use intersection_function_descriptor::MTLIntersectionFunctionDescriptor;
#[cfg(feature = "bon")]
pub use intersection_function_descriptor::MTLIntersectionFunctionDescriptorBuilder;
pub use options::MTLFunctionOptions;
