use core::ops::Range;

use objc2::{Message, extern_protocol, msg_send, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSObjectProtocol, NSRange, NSString};

use crate::{MTLDevice, MTLResourceID};

extern_protocol!(
    /// Contains views over resources of a specific type, and allows you to manage those views.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlresourceviewpool?language=objc)
    ///
    /// # Thread safety
    ///
    /// Apple does not declare this protocol `Sendable`, but its properties are read-only and views are written
    /// per index, like a [`MTLVisibleFunctionTable`](crate::MTLVisibleFunctionTable). These bindings declare
    /// `Send + Sync`, and so does [`MTLTextureViewPool`](crate::MTLTextureViewPool). Writing distinct indices
    /// from different threads is fine; writing an index while another thread writes it, or copies it with
    /// [`copy_resource_views_from_pool`](MTLResourceViewPoolExt::copy_resource_views_from_pool) (which writes
    /// the destination range and reads the source range), is a race.
    pub unsafe trait MTLResourceViewPool: NSObjectProtocol + Send + Sync {
        /// Obtains the resource ID corresponding to the resource view at index 0 in this resource view pool.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(baseResourceID))]
        #[unsafe(method_family = none)]
        fn base_resource_id(&self) -> MTLResourceID;

        /// Queries the number of resource views that this pool contains.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(resourceViewCount))]
        #[unsafe(method_family = none)]
        fn resource_view_count(&self) -> usize;

        /// Obtains a reference to the GPU device this pool belongs to.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(device))]
        #[unsafe(method_family = none)]
        fn device(&self) -> Retained<ProtocolObject<dyn MTLDevice>>;
    }
);

/// Rust-native wrappers for [`MTLResourceViewPool`] methods that use Foundation types.
///
/// Availability: macOS 26.0+, iOS 26.0+
pub trait MTLResourceViewPoolExt: MTLResourceViewPool + Message {
    /// Queries the optional debug label of this resource view pool.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    fn label(&self) -> Option<String>
    where
        Self: Sized,
    {
        let label: Option<Retained<NSString>> = unsafe { msg_send![self, label] };
        label.map(|label| label.to_string())
    }

    /// Copies a range of resource views from a source view pool to a destination location in this view pool.
    ///
    /// # Arguments
    ///
    /// * `source_pool` - The resource view pool from which to copy resource views.
    /// * `source_range` - The range in the source resource view pool to copy.
    /// * `destination_index` - The starting index in this destination view pool into which to copy the source range
    ///   of resource views.
    ///
    /// Returns the [`MTLResourceID`] of the resource view corresponding to `destination_index` of the copy in this
    /// resource view pool.
    ///
    /// # Panics
    ///
    /// Panics if `source_range.start` exceeds `source_range.end`.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    fn copy_resource_views_from_pool(
        &self,
        source_pool: &ProtocolObject<dyn MTLResourceViewPool>,
        source_range: Range<usize>,
        destination_index: usize,
    ) -> MTLResourceID
    where
        Self: Sized,
    {
        unsafe {
            msg_send![
                self,
                copyResourceViewsFromPool: source_pool,
                sourceRange: NSRange::from(source_range),
                destinationIndex: destination_index
            ]
        }
    }
}

impl<T: MTLResourceViewPool + Message> MTLResourceViewPoolExt for T {}
