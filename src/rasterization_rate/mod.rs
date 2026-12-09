mod layer_array;
mod layer_descriptor;
mod map;
mod map_descriptor;
mod sample_array;

pub use layer_array::MTLRasterizationRateLayerArray;
pub use layer_descriptor::MTLRasterizationRateLayerDescriptor;
pub use map::{MTLRasterizationRateMap, MTLRasterizationRateMapExt};
pub use map_descriptor::MTLRasterizationRateMapDescriptor;
#[cfg(feature = "bon")]
pub use map_descriptor::MTLRasterizationRateMapDescriptorBuilder;
pub use sample_array::MTLRasterizationRateSampleArray;
