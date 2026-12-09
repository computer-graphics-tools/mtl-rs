use core::{ffi::c_void, ptr::NonNull};

use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::NSArray;

use super::{MTLTensorAuxiliaryPlane, MTLTensorDataType, MTLTensorExtents, MTLTensorPlaneType, MTLTensorUsage};
use crate::{MTLBuffer, MTLResource, MTLResourceID, MTLStorageMode};

extern_protocol!(
    /// A resource representing a multi-dimensional array that you can use with machine learning workloads.
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltensor?language=objc)
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// # Safety
    ///
    /// Implementors must be valid Objective-C objects that conform to the `MTLTensor` protocol.
    pub unsafe trait MTLTensor: MTLResource {
        /// A handle that represents the GPU resource, which you can store in an argument buffer.
        #[unsafe(method(gpuResourceID))]
        #[unsafe(method_family = none)]
        fn gpu_resource_id(&self) -> MTLResourceID;

        /// The buffer this tensor shares its storage with.
        ///
        /// Returns `None` if this tensor does not wrap an underlying buffer.
        #[unsafe(method(buffer))]
        #[unsafe(method_family = none)]
        fn buffer(&self) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>>;

        /// An offset, in bytes, into the buffer this tensor shares its storage with.
        ///
        /// Zero if this tensor does not wrap an underlying buffer.
        #[unsafe(method(bufferOffset))]
        #[unsafe(method_family = none)]
        fn buffer_offset(&self) -> usize;

        /// An array of strides, in elements, one for each dimension of this tensor, if applicable.
        ///
        /// Returns `None` unless the tensor was created from a buffer.
        #[unsafe(method(strides))]
        #[unsafe(method_family = none)]
        fn strides(&self) -> Option<Retained<MTLTensorExtents>>;

        /// An array of sizes, in elements, one for each dimension of this tensor.
        #[unsafe(method(dimensions))]
        #[unsafe(method_family = none)]
        fn dimensions(&self) -> Retained<MTLTensorExtents>;

        /// The underlying data format of the data plane.
        #[unsafe(method(dataType))]
        #[unsafe(method_family = none)]
        fn data_type(&self) -> MTLTensorDataType;

        /// A set of contexts in which you can use this tensor.
        #[unsafe(method(usage))]
        #[unsafe(method_family = none)]
        fn usage(&self) -> MTLTensorUsage;
    }
);

/// Rust-native collection accessors and CPU copies for [`MTLTensor`].
///
/// The copy methods need a tensor with CPU-accessible storage, such as one created with
/// [`MTLResourceOptions::STORAGE_MODE_SHARED`](crate::MTLResourceOptions::STORAGE_MODE_SHARED). They copy
/// immediately and don't wait for GPU work that uses the tensor.
///
/// In the copy methods, `slice_origin` and `slice_dimensions` give, per dimension and in elements, the first
/// element and the size of the tensor slice, and `strides` gives the element strides of the CPU-side layout.
/// The first entry of each is the innermost dimension.
pub trait MTLTensorExt: MTLTensor + Message {
    /// The auxiliary planes of this tensor.
    ///
    /// The slice is empty for a single-plane tensor.
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    fn auxiliary_planes(&self) -> Box<[Retained<ProtocolObject<dyn MTLTensorAuxiliaryPlane>>]>
    where
        Self: Sized,
    {
        let planes: Retained<NSArray<ProtocolObject<dyn MTLTensorAuxiliaryPlane>>> =
            unsafe { msg_send![self, auxiliaryPlanes] };
        planes.to_vec().into_boxed_slice()
    }

    /// Copies `bytes` into a slice of the data plane of this tensor.
    ///
    /// # Panics
    ///
    /// Panics if the tensor's storage is private or memoryless, its data type has no
    /// [element size](MTLTensorDataType::bits), the ranks of the arguments differ from the tensor's, an extent is
    /// negative, the slice is empty or outside the tensor, the innermost stride isn't 1, a stride is smaller than
    /// the previous stride times the previous slice dimension, the innermost slice origin or size or an outer
    /// stride isn't a whole number of bytes, or `bytes` is shorter than the strided layout.
    fn replace(
        &self,
        slice_origin: &MTLTensorExtents,
        slice_dimensions: &MTLTensorExtents,
        bytes: &[u8],
        strides: &MTLTensorExtents,
    ) where
        Self: Sized,
    {
        let required = copy_len(self, slice_origin, slice_dimensions, strides, MTLTensorPlaneType::DATA);
        assert!(bytes.len() >= required, "bytes holds {} bytes but the copy reads {required}", bytes.len());
        let bytes = NonNull::from(bytes).cast::<c_void>();
        unsafe {
            msg_send![
                self,
                replaceSliceOrigin: slice_origin,
                sliceDimensions: slice_dimensions,
                withBytes: bytes,
                strides: strides,
            ]
        }
    }

    /// Copies a slice of the data plane of this tensor into `bytes`.
    ///
    /// # Panics
    ///
    /// Panics for any reason listed on [`replace`](Self::replace).
    fn get_bytes(
        &self,
        bytes: &mut [u8],
        strides: &MTLTensorExtents,
        slice_origin: &MTLTensorExtents,
        slice_dimensions: &MTLTensorExtents,
    ) where
        Self: Sized,
    {
        let required = copy_len(self, slice_origin, slice_dimensions, strides, MTLTensorPlaneType::DATA);
        assert!(bytes.len() >= required, "bytes holds {} bytes but the copy writes {required}", bytes.len());
        let bytes = NonNull::from(bytes).cast::<c_void>();
        unsafe {
            msg_send![
                self,
                getBytes: bytes,
                strides: strides,
                fromSliceOrigin: slice_origin,
                sliceDimensions: slice_dimensions,
            ]
        }
    }

    /// Copies a slice of `plane` of this tensor into `bytes`.
    ///
    /// For an auxiliary plane, `slice_origin` and `slice_dimensions` are in plane coordinates: the tensor's
    /// dimensions divided by the plane's block factors.
    ///
    /// # Panics
    ///
    /// Panics if the tensor has no such plane, or for any reason listed on [`replace`](Self::replace).
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    fn get_bytes_from_plane(
        &self,
        bytes: &mut [u8],
        strides: &MTLTensorExtents,
        slice_origin: &MTLTensorExtents,
        slice_dimensions: &MTLTensorExtents,
        plane: MTLTensorPlaneType,
    ) where
        Self: Sized,
    {
        let required = copy_len(self, slice_origin, slice_dimensions, strides, plane);
        assert!(bytes.len() >= required, "bytes holds {} bytes but the copy writes {required}", bytes.len());
        let bytes = NonNull::from(bytes).cast::<c_void>();
        unsafe {
            msg_send![
                self,
                getBytes: bytes,
                strides: strides,
                fromSliceOrigin: slice_origin,
                sliceDimensions: slice_dimensions,
                plane: plane,
            ]
        }
    }

    /// Copies `bytes` into a slice of `plane` of this tensor.
    ///
    /// Slice coordinates are as described on [`get_bytes_from_plane`](Self::get_bytes_from_plane).
    ///
    /// # Panics
    ///
    /// Panics if the tensor has no such plane, or for any reason listed on [`replace`](Self::replace).
    ///
    /// Availability: macOS 27.0+, iOS 27.0+
    fn replace_in_plane(
        &self,
        slice_origin: &MTLTensorExtents,
        slice_dimensions: &MTLTensorExtents,
        plane: MTLTensorPlaneType,
        bytes: &[u8],
        strides: &MTLTensorExtents,
    ) where
        Self: Sized,
    {
        let required = copy_len(self, slice_origin, slice_dimensions, strides, plane);
        assert!(bytes.len() >= required, "bytes holds {} bytes but the copy reads {required}", bytes.len());
        let bytes = NonNull::from(bytes).cast::<c_void>();
        unsafe {
            msg_send![
                self,
                replaceSliceOrigin: slice_origin,
                sliceDimensions: slice_dimensions,
                plane: plane,
                withBytes: bytes,
                strides: strides,
            ]
        }
    }
}

impl<T: MTLTensor + Message> MTLTensorExt for T {}

fn extent_values(extents: &MTLTensorExtents) -> Vec<usize> {
    (0..extents.rank())
        .map(|dim_idx| usize::try_from(extents.extent(dim_idx)).expect("tensor extents must be non-negative"))
        .collect()
}

/// Checks a CPU copy of a tensor slice and returns the number of bytes Metal reads or writes.
fn copy_len(
    tensor: &impl MTLTensorExt,
    slice_origin: &MTLTensorExtents,
    slice_dimensions: &MTLTensorExtents,
    strides: &MTLTensorExtents,
    plane: MTLTensorPlaneType,
) -> usize {
    let storage_mode = tensor.storage_mode();
    assert!(
        storage_mode != MTLStorageMode::PRIVATE && storage_mode != MTLStorageMode::MEMORYLESS,
        "CPU copies need a tensor with CPU-accessible storage, not {storage_mode:?}"
    );
    let mut plane_dimensions = extent_values(&tensor.dimensions());
    let data_type = if plane == MTLTensorPlaneType::DATA {
        tensor.data_type()
    } else {
        let auxiliary_plane = tensor
            .auxiliary_planes()
            .into_iter()
            .find(|auxiliary_plane| auxiliary_plane.plane_type() == plane)
            .unwrap_or_else(|| panic!("the tensor has no {plane:?} plane"));
        let block_factors = extent_values(&auxiliary_plane.block_factors());
        assert_eq!(block_factors.len(), plane_dimensions.len(), "block factor rank differs from tensor rank");
        for (dimension, block_factor) in plane_dimensions.iter_mut().zip(block_factors) {
            *dimension /= block_factor;
        }
        auxiliary_plane.data_type()
    };
    let bits = data_type.bits().unwrap_or_else(|| panic!("{data_type:?} has no element size"));

    let origin = extent_values(slice_origin);
    let dimensions = extent_values(slice_dimensions);
    let strides = extent_values(strides);
    let rank = plane_dimensions.len();
    assert!(
        origin.len() == rank && dimensions.len() == rank && strides.len() == rank,
        "slice origin, slice dimensions and strides must all have the tensor's rank {rank}"
    );
    let mut last_element = 0usize;
    for dim_idx in 0..rank {
        let (start, length, extent, stride) =
            (origin[dim_idx], dimensions[dim_idx], plane_dimensions[dim_idx], strides[dim_idx]);
        assert!(length > 0, "slice dimension {dim_idx} is empty");
        assert!(
            length <= extent && start <= extent - length,
            "slice of {length} elements at {start} exceeds dimension {dim_idx} of {extent} elements"
        );
        if dim_idx == 0 {
            assert_eq!(stride, 1, "the innermost stride must be 1");
            assert!(
                (start * bits).is_multiple_of(8) && (length * bits).is_multiple_of(8),
                "the innermost slice origin and size must be whole bytes"
            );
        } else {
            let packed_stride =
                strides[dim_idx - 1].checked_mul(dimensions[dim_idx - 1]).expect("stride overflows usize");
            assert!(stride >= packed_stride, "stride {dim_idx} overlaps the previous dimension");
            assert!(
                stride.checked_mul(bits).expect("stride overflows usize").is_multiple_of(8),
                "stride {dim_idx} must be a whole number of bytes"
            );
        }
        last_element = (length - 1)
            .checked_mul(stride)
            .and_then(|offset| offset.checked_add(last_element))
            .expect("slice size overflows usize");
    }
    last_element
        .checked_add(1)
        .and_then(|elements| elements.checked_mul(bits))
        .expect("slice size overflows usize")
        .div_ceil(8)
}

#[cfg(test)]
mod tests {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    use crate::{
        MTLDevice, MTLDeviceExt, MTLStorageMode, MTLTensorDataType, MTLTensorDescriptor, MTLTensorExt,
        MTLTensorExtents, MTLTensorUsage,
    };

    #[test]
    fn copies_check_the_strided_layout_length() {
        let device = <dyn MTLDevice>::system_default().expect("Metal device");
        let descriptor = MTLTensorDescriptor::new();
        descriptor.set_dimensions(&MTLTensorExtents::with_values(&[32, 3]).unwrap());
        descriptor.set_data_type(MTLTensorDataType::INT4);
        descriptor.set_usage(MTLTensorUsage::COMPUTE);
        descriptor.set_storage_mode(MTLStorageMode::SHARED);
        let tensor = device.new_tensor_with_descriptor(&descriptor).expect("tensor");
        let origin = MTLTensorExtents::with_values(&[0, 0]).unwrap();
        let dimensions = MTLTensorExtents::with_values(&[32, 3]).unwrap();
        // Rows of 32 elements (16 bytes) padded to 34 elements (17 bytes): 17 + 17 + 16 bytes.
        let strides = MTLTensorExtents::with_values(&[1, 34]).unwrap();
        let source: Vec<u8> = (0..50).collect();
        tensor.replace(&origin, &dimensions, &source, &strides);
        let mut copy = vec![0; 50];
        tensor.get_bytes(&mut copy, &strides, &origin, &dimensions);
        for offset in [0, 17, 34] {
            assert_eq!(copy[offset..offset + 16], source[offset..offset + 16]);
        }

        assert!(
            catch_unwind(AssertUnwindSafe(|| tensor.get_bytes(&mut copy[..49], &strides, &origin, &dimensions)))
                .is_err()
        );
        let odd = MTLTensorExtents::with_values(&[1, 0]).unwrap();
        assert!(catch_unwind(AssertUnwindSafe(|| tensor.get_bytes(&mut copy, &strides, &odd, &dimensions))).is_err());
    }
}
