use core::{ffi::c_void, ptr::NonNull};

use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::NSArray;

use super::{MTLTensorAuxiliaryPlane, MTLTensorDataType, MTLTensorExtents, MTLTensorPlaneType, MTLTensorUsage};
use crate::{MTLBuffer, MTLResource, MTLResourceID};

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
    #[expect(
        clippy::missing_safety_doc,
        reason = "extern_protocol does not attach this safety section to its generated unsafe trait"
    )]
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

        /// Replaces a slice of the data plane of this tensor with data from a pointer you provide.
        ///
        /// Create the tensor with [`MTLResourceOptions::STORAGE_MODE_SHARED`](crate::MTLResourceOptions::STORAGE_MODE_SHARED)
        /// for CPU access via this method.
        ///
        /// Strides need to be monotonically non-decreasing: for any `i > 0`,
        /// `strides[i] >= strides[i-1] * dimensions[i-1]`. The first dimension of
        /// `slice_origin` and `slice_dimensions` needs to be byte aligned.
        ///
        /// # Arguments
        ///
        /// - `slice_origin`: Per-dimension offsets, in elements, of the first element to write.
        /// - `slice_dimensions`: Per-dimension sizes, in elements, of the slice to write.
        /// - `bytes`: The data to copy into the slice.
        /// - `strides`: Strides, in elements, that describe the layout of the data in `bytes`.
        ///
        /// # Safety
        ///
        /// `bytes` must be valid for reads of the whole layout that `slice_dimensions`, `strides`,
        /// and this tensor's data type describe, and `strides` must meet the requirements above.
        #[unsafe(method(replaceSliceOrigin:sliceDimensions:withBytes:strides:))]
        #[unsafe(method_family = none)]
        unsafe fn replace(
            &self,
            slice_origin: &MTLTensorExtents,
            slice_dimensions: &MTLTensorExtents,
            bytes: NonNull<c_void>,
            strides: &MTLTensorExtents,
        );

        /// Copies data from a slice of the data plane of this tensor into a pointer you provide.
        ///
        /// Create the tensor with [`MTLResourceOptions::STORAGE_MODE_SHARED`](crate::MTLResourceOptions::STORAGE_MODE_SHARED)
        /// for CPU access via this method.
        ///
        /// Strides need to be monotonically non-decreasing: for any `i > 0`,
        /// `strides[i] >= strides[i-1] * dimensions[i-1]`. The first dimension of
        /// `slice_origin` and `slice_dimensions` needs to be byte aligned.
        ///
        /// # Arguments
        ///
        /// - `bytes`: The destination this method copies the slice into.
        /// - `strides`: Strides, in elements, that describe the layout of the data in `bytes`.
        /// - `slice_origin`: Per-dimension offsets, in elements, of the first element to copy.
        /// - `slice_dimensions`: Per-dimension sizes, in elements, of the slice to copy.
        ///
        /// # Safety
        ///
        /// `bytes` must be valid for writes of the whole layout that `slice_dimensions`, `strides`,
        /// and this tensor's data type describe, and `strides` must meet the requirements above.
        #[unsafe(method(getBytes:strides:fromSliceOrigin:sliceDimensions:))]
        #[unsafe(method_family = none)]
        unsafe fn get_bytes(
            &self,
            bytes: NonNull<c_void>,
            strides: &MTLTensorExtents,
            slice_origin: &MTLTensorExtents,
            slice_dimensions: &MTLTensorExtents,
        );

        /// Copies data from a slice of a plane of this tensor into a pointer you provide.
        ///
        /// When reading from auxiliary planes, specify `slice_origin` and `slice_dimensions`
        /// in plane coordinates by applying the auxiliary plane's block factors. All other
        /// requirements match [`get_bytes`](Self::get_bytes).
        ///
        /// Availability: macOS 27.0+, iOS 27.0+
        ///
        /// # Safety
        ///
        /// `bytes` must be valid for writes of the whole layout that `slice_dimensions`, `strides`,
        /// and the data type of `plane` describe, and `strides` must be monotonically non-decreasing
        /// as described on [`get_bytes`](Self::get_bytes).
        #[unsafe(method(getBytes:strides:fromSliceOrigin:sliceDimensions:plane:))]
        #[unsafe(method_family = none)]
        unsafe fn get_bytes_from_plane(
            &self,
            bytes: NonNull<c_void>,
            strides: &MTLTensorExtents,
            slice_origin: &MTLTensorExtents,
            slice_dimensions: &MTLTensorExtents,
            plane: MTLTensorPlaneType,
        );

        /// Replaces a slice of a plane of this tensor with data from a pointer you provide.
        ///
        /// When writing to auxiliary planes, specify `slice_origin` and `slice_dimensions`
        /// in plane coordinates by applying the auxiliary plane's block factors. All other
        /// requirements match [`replace`](Self::replace).
        ///
        /// Availability: macOS 27.0+, iOS 27.0+
        ///
        /// # Safety
        ///
        /// `bytes` must be valid for reads of the whole layout that `slice_dimensions`, `strides`,
        /// and the data type of `plane` describe, and `strides` must be monotonically non-decreasing
        /// as described on [`replace`](Self::replace).
        #[unsafe(method(replaceSliceOrigin:sliceDimensions:plane:withBytes:strides:))]
        #[unsafe(method_family = none)]
        unsafe fn replace_in_plane(
            &self,
            slice_origin: &MTLTensorExtents,
            slice_dimensions: &MTLTensorExtents,
            plane: MTLTensorPlaneType,
            bytes: NonNull<c_void>,
            strides: &MTLTensorExtents,
        );
    }
);

/// Rust-native collection accessors for [`MTLTensor`].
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
}

impl<T: MTLTensor + Message> MTLTensorExt for T {}
