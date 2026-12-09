use objc2::{extern_protocol, runtime::ProtocolObject};

use super::MTLResourceViewPool;
use crate::{MTLBuffer, MTLResourceID, MTLTexture, MTLTextureDescriptor, MTLTextureViewDescriptor};

extern_protocol!(
    /// A pool of lightweight texture views.
    ///
    /// Use texture view pools to create lightweight texture view objects of [`MTLTexture`] and [`MTLBuffer`]
    /// instances.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtltextureviewpool?language=objc)
    ///
    /// # Thread safety
    ///
    /// `Send + Sync` through [`MTLResourceViewPool`]. Writing distinct indices from different threads is fine;
    /// writing an index while another thread writes it, or copies it with
    /// [`copy_resource_views_from_pool`](crate::MTLResourceViewPoolExt::copy_resource_views_from_pool), is a race.
    pub unsafe trait MTLTextureViewPool: MTLResourceViewPool {
        /// Copies a default texture view to a slot in this texture view pool at an index provided.
        ///
        /// `texture` is the texture whose texture view to copy; `index` is the slot in this pool into which this
        /// method copies the texture view. Returns the [`MTLResourceID`] of the newly created texture view in this
        /// pool.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(setTextureView:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_texture_view(
            &self,
            texture: &ProtocolObject<dyn MTLTexture>,
            index: usize,
        ) -> MTLResourceID;

        /// Creates a new lightweight texture view.
        ///
        /// This method creates a lightweight texture view over a texture according to a descriptor you provide. It
        /// then associates the texture view with a slot in this texture view pool at the index you specify.
        ///
        /// # Arguments
        ///
        /// * `texture` - The texture for which to create a new lightweight texture view.
        /// * `descriptor` - A descriptor specifying properties of the texture view to create.
        /// * `index` - The slot in the texture pool into which this method writes the new texture view.
        ///
        /// Returns the [`MTLResourceID`] of the newly created texture view in this pool.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(setTextureView:descriptor:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_texture_view_with_descriptor(
            &self,
            texture: &ProtocolObject<dyn MTLTexture>,
            descriptor: &MTLTextureViewDescriptor,
            index: usize,
        ) -> MTLResourceID;

        /// Creates a new lightweight texture view of a buffer.
        ///
        /// This method creates a lightweight texture view over a buffer, according to a descriptor you provide. It
        /// then associates the texture view with a slot in this texture view pool at the index you specify.
        ///
        /// # Arguments
        ///
        /// * `buffer` - The buffer for which to create a new texture view.
        /// * `descriptor` - A descriptor specifying properties of the texture view to create.
        /// * `offset` - A byte offset within `buffer` at which the data for the texture view starts.
        /// * `bytes_per_row` - The number of bytes between adjacent rows of pixels in the source buffer's memory.
        /// * `index` - The slot in the pool into which this method writes the new texture view.
        ///
        /// Returns the [`MTLResourceID`] of the new buffer view in this pool.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(setTextureViewFromBuffer:descriptor:offset:bytesPerRow:atIndex:))]
        #[unsafe(method_family = none)]
        fn set_texture_view_from_buffer(
            &self,
            buffer: &ProtocolObject<dyn MTLBuffer>,
            descriptor: &MTLTextureDescriptor,
            offset: usize,
            bytes_per_row: usize,
            index: usize,
        ) -> MTLResourceID;
    }
);
