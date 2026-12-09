mod descriptor;
mod visible_function_table;

pub use descriptor::MTLVisibleFunctionTableDescriptor;
#[cfg(feature = "bon")]
pub use descriptor::MTLVisibleFunctionTableDescriptorBuilder;
pub use visible_function_table::{MTLVisibleFunctionTable, MTLVisibleFunctionTableExt};
