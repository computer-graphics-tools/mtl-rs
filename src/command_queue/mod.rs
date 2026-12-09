mod command_queue;
mod descriptor;

pub use command_queue::{MTLCommandQueue, MTLCommandQueueExt};
pub use descriptor::MTLCommandQueueDescriptor;
#[cfg(feature = "bon")]
pub use descriptor::MTLCommandQueueDescriptorBuilder;
