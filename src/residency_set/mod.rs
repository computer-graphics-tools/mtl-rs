mod residency_set;
mod residency_set_descriptor;

pub use residency_set::{MTLResidencySet, MTLResidencySetExt};
pub use residency_set_descriptor::MTLResidencySetDescriptor;
#[cfg(feature = "bon")]
pub use residency_set_descriptor::MTLResidencySetDescriptorBuilder;
