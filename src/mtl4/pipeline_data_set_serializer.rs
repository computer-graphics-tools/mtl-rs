use std::path::Path;

use objc2::{
    Message,
    encode::{Encode, Encoding, RefEncode},
    extern_class, extern_conformance, extern_methods, extern_protocol, msg_send,
    rc::{Allocated, Retained},
};
use objc2_foundation::{CopyingHelper, NSCopying, NSData, NSError, NSObject, NSObjectProtocol};

use crate::{MetalError, MetalErrorBridge, util::file_url};

/// Configuration options for pipeline dataset serializer objects.
///
/// Use these options to enable different functionality in instances of [`MTL4PipelineDataSetSerializer`].
///
/// You can combine these values with a bitwise OR and assign the result to
/// [`MTL4PipelineDataSetSerializerDescriptor::set_configuration`] to specify the desired level of serialization
/// support for instances of [`MTL4PipelineDataSetSerializer`].
///
/// Availability: macOS 26.0+, iOS 26.0+
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4pipelinedatasetserializerconfiguration?language=objc)
// NS_OPTIONS
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MTL4PipelineDataSetSerializerConfiguration(pub usize);
bitflags::bitflags! {
    impl MTL4PipelineDataSetSerializerConfiguration: usize {
/// Enables serializing pipeline scripts.
///
/// Set this mask to use [`MTL4PipelineDataSetSerializerExt::serialize_as_pipelines_script`].
///
/// This is the default behavior.
        #[doc(alias = "MTL4PipelineDataSetSerializerConfigurationCaptureDescriptors")]
        const CaptureDescriptors = 1<<0;
/// Enables serializing pipeline binary functions.
///
/// Set this mask to use [`MTL4PipelineDataSetSerializerExt::serialize_as_archive_and_flush`].
        #[doc(alias = "MTL4PipelineDataSetSerializerConfigurationCaptureBinaries")]
        const CaptureBinaries = 1<<1;
    }
}

unsafe impl Encode for MTL4PipelineDataSetSerializerConfiguration {
    const ENCODING: Encoding = usize::ENCODING;
}

unsafe impl RefEncode for MTL4PipelineDataSetSerializerConfiguration {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

extern_class!(
    /// Groups together properties to create a pipeline data set serializer.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4pipelinedatasetserializerdescriptor?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTL4PipelineDataSetSerializerDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTL4PipelineDataSetSerializerDescriptor {}
);

unsafe impl CopyingHelper for MTL4PipelineDataSetSerializerDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTL4PipelineDataSetSerializerDescriptor {}
);

impl MTL4PipelineDataSetSerializerDescriptor {
    extern_methods!(
        /// Specifies the configuration of the serialization process.
        ///
        /// The configuration of the serialization process determines the mechanisms you use to serialize pipeline data sets.
        ///
        /// When this configuration contains [`MTL4PipelineDataSetSerializerConfiguration::CaptureDescriptors`], use
        /// [`MTL4PipelineDataSetSerializerExt::serialize_as_pipelines_script`] to serialize pipeline scripts.
        ///
        /// If this option contains [`MTL4PipelineDataSetSerializerConfiguration::CaptureBinaries`], the serializer can
        /// additionally serialize to a binary archive by calling
        /// [`MTL4PipelineDataSetSerializerExt::serialize_as_archive_and_flush`].
        #[unsafe(method(configuration))]
        #[unsafe(method_family = none)]
        pub fn configuration(&self) -> MTL4PipelineDataSetSerializerConfiguration;

        /// Setter for [`configuration`][Self::configuration].
        #[unsafe(method(setConfiguration:))]
        #[unsafe(method_family = none)]
        pub fn set_configuration(
            &self,
            configuration: MTL4PipelineDataSetSerializerConfiguration,
        );
    );
}

/// Methods declared on superclass `NSObject`.
impl MTL4PipelineDataSetSerializerDescriptor {
    extern_methods!(
        /// Initializes a newly allocated instance with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates an instance with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTL4PipelineDataSetSerializerDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(configuration: Option<MTL4PipelineDataSetSerializerConfiguration>) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(configuration) = configuration {
            descriptor.set_configuration(configuration);
        }
        descriptor
    }
}

extern_protocol!(
    /// A fast-addition container for collecting data during pipeline state creation.
    ///
    /// Pipeline data serializer instances allow you to create binary archives and serialize pipeline scripts to use with
    /// the offline Metal binary generator (`metal-tt`); see
    /// [Compiling binary archives from a custom configuration script](https://developer.apple.com/documentation/metal/compiling-binary-archives-from-a-custom-configuration-script).
    ///
    /// You capture and retain all relevant data for all pipelines a compiler instance creates by providing an instance of
    /// this object to its [`MTL4CompilerDescriptor`](crate::MTL4CompilerDescriptor).
    ///
    /// After capturing data, you can serialize it to a binary archive to persist its contents offline by calling
    /// [`serialize_as_archive_and_flush`](MTL4PipelineDataSetSerializerExt::serialize_as_archive_and_flush). You can
    /// also serialize a pipeline script suitable for the offline binary generator (`metal-tt`) by calling
    /// [`serialize_as_pipelines_script`](MTL4PipelineDataSetSerializerExt::serialize_as_pipelines_script).
    ///
    /// The objects a pipeline data set serializer contains are opaque and can't accelerate compilation for compilers
    /// they are not attached to. Additionally, your program can't read data out of data set serializer instances.
    ///
    /// Availability: macOS 26.0+, iOS 26.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtl4pipelinedatasetserializer?language=objc)
    ///
    /// # Thread safety
    ///
    /// Apple does not declare this protocol `Sendable`, but the `Sendable` [`MTL4Compiler`](crate::MTL4Compiler) it is
    /// attached to records into it from every thread that compiles. These bindings declare `Send + Sync`.
    pub unsafe trait MTL4PipelineDataSetSerializer: NSObjectProtocol + Send + Sync {}
);

/// Rust-native serialization methods for [`MTL4PipelineDataSetSerializer`].
pub trait MTL4PipelineDataSetSerializerExt: MTL4PipelineDataSetSerializer + Message {
    /// Serializes the pipeline data set to a binary archive at `path`.
    ///
    /// # Errors
    ///
    /// Returns an error if `path` can't be represented as a file URL, or if Metal fails to write the archive.
    fn serialize_as_archive_and_flush(
        &self,
        path: &Path,
    ) -> Result<(), MetalError>
    where
        Self: Sized,
    {
        let url = file_url(path, "serializeAsArchiveAndFlushToURL:error:")?;
        unsafe { msg_send![self, serializeAsArchiveAndFlushToURL: &*url, error: _] }.map_err(MetalError::from_nserror)
    }

    /// Serializes the pipeline data set to a pipeline script and returns its raw bytes.
    ///
    /// # Errors
    ///
    /// Returns an error if Metal fails to serialize the pipeline script.
    fn serialize_as_pipelines_script(&self) -> Result<Box<[u8]>, MetalError>
    where
        Self: Sized,
    {
        let data: Result<Retained<NSData>, Retained<NSError>> =
            unsafe { msg_send![self, serializeAsPipelinesScriptWithError: _] };
        data.map(|data| data.to_vec().into_boxed_slice()).map_err(MetalError::from_nserror)
    }
}

impl<T: MTL4PipelineDataSetSerializer + Message> MTL4PipelineDataSetSerializerExt for T {}
