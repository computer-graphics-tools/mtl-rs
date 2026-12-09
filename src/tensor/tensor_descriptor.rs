use objc2::{
    extern_class, extern_conformance, extern_methods,
    rc::{Allocated, Retained},
    runtime::NSObject,
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol};

use super::{MTLTensorAuxiliaryPlaneDescriptorMap, MTLTensorDataType, MTLTensorExtents, MTLTensorUsage};
use crate::{MTLCPUCacheMode, MTLHazardTrackingMode, MTLResourceOptions, MTLStorageMode};

extern_class!(
    /// A configuration type for creating new tensor instances.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltensordescriptor?language=objc)
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLTensorDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLTensorDescriptor {}
);

unsafe impl CopyingHelper for MTLTensorDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLTensorDescriptor {}
);

impl MTLTensorDescriptor {
    extern_methods!(
        /// An array of sizes, in elements, one for each dimension of the tensors you create with this descriptor.
        ///
        /// Every element needs to be greater than `0`.
        ///
        /// When [`data_type`](Self::data_type) is [`MTLTensorDataType::INT2`], [`MTLTensorDataType::UINT2`],
        /// [`MTLTensorDataType::INT4`], [`MTLTensorDataType::UINT4`], [`MTLTensorDataType::METAL_FLOAT4_E2M1`],
        /// [`MTLTensorDataType::METAL_FLOAT8_E4M3`], [`MTLTensorDataType::METAL_FLOAT8_E5M2`], or
        /// [`MTLTensorDataType::METAL_FLOAT8_UE8M0`]:
        /// - The first dimension needs to be a multiple of 32 elements.
        /// - The extents need at least one dimension.
        ///
        /// If the tensor has auxiliary planes, each dimension needs to be evenly divisible by its
        /// corresponding block factor.
        ///
        /// The default value is a rank one extents with size one.
        #[unsafe(method(dimensions))]
        #[unsafe(method_family = none)]
        pub fn dimensions(&self) -> Retained<MTLTensorExtents>;

        /// Sets [`dimensions`](Self::dimensions); the descriptor copies the extents.
        #[unsafe(method(setDimensions:))]
        #[unsafe(method_family = none)]
        pub fn set_dimensions(
            &self,
            dimensions: &MTLTensorExtents,
        );

        /// An array of strides, in elements, one for each dimension of this tensor, if applicable.
        ///
        /// The first stride needs to be exactly `1`, because it is the innermost dimension.
        /// When [`usage`](Self::usage) includes [`MTLTensorUsage::MACHINE_LEARNING`]:
        /// - The second stride needs to be a multiple of 64 bytes.
        /// - The remaining strides need to equal the previous stride multiplied by the size of
        ///   the previous dimension: `strides[i] = strides[i - 1] * dimensions[i - 1]`.
        ///
        /// When [`data_type`](Self::data_type) is [`MTLTensorDataType::INT2`], [`MTLTensorDataType::UINT2`],
        /// [`MTLTensorDataType::INT4`], [`MTLTensorDataType::UINT4`], [`MTLTensorDataType::METAL_FLOAT4_E2M1`],
        /// [`MTLTensorDataType::METAL_FLOAT8_E4M3`], [`MTLTensorDataType::METAL_FLOAT8_E5M2`], or
        /// [`MTLTensorDataType::METAL_FLOAT8_UE8M0`], every stride except the first needs to be a
        /// multiple of 128 bytes.
        ///
        /// Strides that are multiples of 128 can improve runtime performance even when not required.
        ///
        /// Only set this property when creating tensors from a buffer; otherwise it is `None`.
        #[unsafe(method(strides))]
        #[unsafe(method_family = none)]
        pub fn strides(&self) -> Option<Retained<MTLTensorExtents>>;

        /// Sets [`strides`](Self::strides); the descriptor copies the extents.
        #[unsafe(method(setStrides:))]
        #[unsafe(method_family = none)]
        pub fn set_strides(
            &self,
            strides: Option<&MTLTensorExtents>,
        );

        /// The data format of all elements in the data plane.
        ///
        /// The default value is [`MTLTensorDataType::FLOAT32`].
        /// [`MTLTensorDataType::METAL_FLOAT8_UE8M0`] is not a valid data type for this property.
        #[unsafe(method(dataType))]
        #[unsafe(method_family = none)]
        pub fn data_type(&self) -> MTLTensorDataType;

        /// Sets [`data_type`](Self::data_type).
        #[unsafe(method(setDataType:))]
        #[unsafe(method_family = none)]
        pub fn set_data_type(
            &self,
            data_type: MTLTensorDataType,
        );

        /// A set of contexts in which you can use tensors you create with this descriptor.
        ///
        /// The default value is [`MTLTensorUsage::RENDER`] `|` [`MTLTensorUsage::COMPUTE`].
        #[unsafe(method(usage))]
        #[unsafe(method_family = none)]
        pub fn usage(&self) -> MTLTensorUsage;

        /// Sets [`usage`](Self::usage).
        #[unsafe(method(setUsage:))]
        #[unsafe(method_family = none)]
        pub fn set_usage(
            &self,
            usage: MTLTensorUsage,
        );

        /// The auxiliary plane configurations for this tensor.
        ///
        /// Set a populated [`MTLTensorAuxiliaryPlaneDescriptorMap`] to create a multi-plane tensor.
        /// When `None`, the tensor has only a data plane. The default value is `None`.
        ///
        /// Multi-plane tensors do not support [`MTLTensorUsage::MACHINE_LEARNING`] (use
        /// [`MTLTensorUsage::COMPUTE`] or [`MTLTensorUsage::RENDER`]), data plane types larger
        /// than one byte, or rank zero.
        ///
        /// Availability: macOS 27.0+, iOS 27.0+
        #[unsafe(method(auxiliaryPlanes))]
        #[unsafe(method_family = none)]
        pub fn auxiliary_planes(&self) -> Option<Retained<MTLTensorAuxiliaryPlaneDescriptorMap>>;

        /// Sets [`auxiliary_planes`](Self::auxiliary_planes); the descriptor retains the map.
        ///
        /// Availability: macOS 27.0+, iOS 27.0+
        #[unsafe(method(setAuxiliaryPlanes:))]
        #[unsafe(method_family = none)]
        pub fn set_auxiliary_planes(
            &self,
            auxiliary_planes: Option<&MTLTensorAuxiliaryPlaneDescriptorMap>,
        );

        /// A packed set of the [`storage_mode`](Self::storage_mode),
        /// [`cpu_cache_mode`](Self::cpu_cache_mode), and
        /// [`hazard_tracking_mode`](Self::hazard_tracking_mode) properties.
        #[unsafe(method(resourceOptions))]
        #[unsafe(method_family = none)]
        pub fn resource_options(&self) -> MTLResourceOptions;

        /// Sets [`resource_options`](Self::resource_options).
        #[unsafe(method(setResourceOptions:))]
        #[unsafe(method_family = none)]
        pub fn set_resource_options(
            &self,
            resource_options: MTLResourceOptions,
        );

        /// A value that configures the cache mode of CPU mapping of tensors you create with this descriptor.
        ///
        /// The default value is [`MTLCPUCacheMode::DEFAULT_CACHE`].
        #[unsafe(method(cpuCacheMode))]
        #[unsafe(method_family = none)]
        pub fn cpu_cache_mode(&self) -> MTLCPUCacheMode;

        /// Sets [`cpu_cache_mode`](Self::cpu_cache_mode).
        #[unsafe(method(setCpuCacheMode:))]
        #[unsafe(method_family = none)]
        pub fn set_cpu_cache_mode(
            &self,
            cpu_cache_mode: MTLCPUCacheMode,
        );

        /// A value that configures the memory location and access permissions of tensors you create with this descriptor.
        ///
        /// The default value is [`MTLStorageMode::SHARED`].
        #[unsafe(method(storageMode))]
        #[unsafe(method_family = none)]
        pub fn storage_mode(&self) -> MTLStorageMode;

        /// Sets [`storage_mode`](Self::storage_mode).
        #[unsafe(method(setStorageMode:))]
        #[unsafe(method_family = none)]
        pub fn set_storage_mode(
            &self,
            storage_mode: MTLStorageMode,
        );

        /// A value that configures the hazard tracking of tensors you create with this descriptor.
        ///
        /// The default value is [`MTLHazardTrackingMode::DEFAULT`].
        #[unsafe(method(hazardTrackingMode))]
        #[unsafe(method_family = none)]
        pub fn hazard_tracking_mode(&self) -> MTLHazardTrackingMode;

        /// Sets [`hazard_tracking_mode`](Self::hazard_tracking_mode).
        #[unsafe(method(setHazardTrackingMode:))]
        #[unsafe(method_family = none)]
        pub fn set_hazard_tracking_mode(
            &self,
            hazard_tracking_mode: MTLHazardTrackingMode,
        );
    );
}

/// Methods declared on superclass `NSObject`.
impl MTLTensorDescriptor {
    extern_methods!(
        /// Initializes an allocated tensor descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a tensor descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLTensorDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        dimensions: Option<&MTLTensorExtents>,
        strides: Option<&MTLTensorExtents>,
        data_type: Option<MTLTensorDataType>,
        usage: Option<MTLTensorUsage>,
        auxiliary_planes: Option<&MTLTensorAuxiliaryPlaneDescriptorMap>,
        resource_options: Option<MTLResourceOptions>,
        cpu_cache_mode: Option<MTLCPUCacheMode>,
        storage_mode: Option<MTLStorageMode>,
        hazard_tracking_mode: Option<MTLHazardTrackingMode>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(dimensions) = dimensions {
            descriptor.set_dimensions(dimensions);
        }
        if let Some(strides) = strides {
            descriptor.set_strides(Some(strides));
        }
        if let Some(data_type) = data_type {
            descriptor.set_data_type(data_type);
        }
        if let Some(usage) = usage {
            descriptor.set_usage(usage);
        }
        if let Some(auxiliary_planes) = auxiliary_planes {
            descriptor.set_auxiliary_planes(Some(auxiliary_planes));
        }
        if let Some(resource_options) = resource_options {
            descriptor.set_resource_options(resource_options);
        }
        if let Some(cpu_cache_mode) = cpu_cache_mode {
            descriptor.set_cpu_cache_mode(cpu_cache_mode);
        }
        if let Some(storage_mode) = storage_mode {
            descriptor.set_storage_mode(storage_mode);
        }
        if let Some(hazard_tracking_mode) = hazard_tracking_mode {
            descriptor.set_hazard_tracking_mode(hazard_tracking_mode);
        }
        descriptor
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tensor::MTLTensorExtents;

    fn make_extents(vals: &[isize]) -> Retained<MTLTensorExtents> {
        MTLTensorExtents::with_values(vals).expect("init extents")
    }

    #[test]
    fn tensor_descriptor_round_trip() {
        let desc = MTLTensorDescriptor::new();

        // dimensions
        let dims_in = make_extents(&[2, 3, 4]);
        desc.set_dimensions(&dims_in);
        let dims_out = desc.dimensions();
        assert_eq!(dims_out.rank(), 3);
        assert_eq!(dims_out.extent(0), 2);
        assert_eq!(dims_out.extent(1), 3);
        assert_eq!(dims_out.extent(2), 4);

        // strides
        let strides_in = make_extents(&[1, 2, 6]);
        desc.set_strides(Some(&strides_in));
        let strides_out = desc.strides().expect("strides set");
        assert_eq!(strides_out.rank(), 3);
        assert_eq!(strides_out.extent(0), 1);
        assert_eq!(strides_out.extent(1), 2);
        assert_eq!(strides_out.extent(2), 6);

        // data type
        desc.set_data_type(MTLTensorDataType::FLOAT16);
        assert_eq!(desc.data_type(), MTLTensorDataType::FLOAT16);

        // usage
        let usage = MTLTensorUsage::COMPUTE | MTLTensorUsage::RENDER;
        desc.set_usage(usage);
        let usage_out = desc.usage();
        assert!(usage_out.contains(MTLTensorUsage::COMPUTE));
        assert!(usage_out.contains(MTLTensorUsage::RENDER));

        // cpu cache mode
        desc.set_cpu_cache_mode(MTLCPUCacheMode::WRITE_COMBINED);
        assert_eq!(desc.cpu_cache_mode(), MTLCPUCacheMode::WRITE_COMBINED);

        // storage mode
        desc.set_storage_mode(MTLStorageMode::PRIVATE);
        assert_eq!(desc.storage_mode(), MTLStorageMode::PRIVATE);

        // hazard tracking
        desc.set_hazard_tracking_mode(MTLHazardTrackingMode::UNTRACKED);
        assert_eq!(desc.hazard_tracking_mode(), MTLHazardTrackingMode::UNTRACKED);

        // resource options should reflect the above modes
        let ro = desc.resource_options();
        let expected = MTLResourceOptions::CPU_CACHE_MODE_WRITE_COMBINED
            | MTLResourceOptions::STORAGE_MODE_PRIVATE
            | MTLResourceOptions::HAZARD_TRACKING_MODE_UNTRACKED;
        assert!(ro.contains(expected));
    }
}
