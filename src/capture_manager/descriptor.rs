use std::path::{Path, PathBuf};

use objc2::{
    ProtocolType, extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::{AnyObject, NSObject, ProtocolObject},
};
use objc2_foundation::{CopyingHelper, NSCopying, NSObjectProtocol, NSURL};

use crate::{
    MTLCaptureScope, MTLCommandQueue, MTLDevice, MetalError, capture_manager::MTLCaptureDestination, util::file_url,
};

/// A Metal object that can be captured by [`MTLCaptureDescriptor`].
#[derive(Clone, Debug)]
pub enum MTLCaptureTarget {
    /// Captures all command queues belonging to the device.
    Device(Retained<ProtocolObject<dyn MTLDevice>>),
    /// Captures a single command queue.
    CommandQueue(Retained<ProtocolObject<dyn MTLCommandQueue>>),
    /// Captures work bracketed by the capture scope.
    Scope(Retained<ProtocolObject<dyn MTLCaptureScope>>),
}

impl MTLCaptureTarget {
    fn as_any_object(&self) -> &AnyObject {
        match self {
            Self::Device(target) => protocol_object_as_any(target),
            Self::CommandQueue(target) => protocol_object_as_any(target),
            Self::Scope(target) => protocol_object_as_any(target),
        }
    }
}

fn protocol_object_as_any<P: ?Sized + 'static>(object: &ProtocolObject<P>) -> &AnyObject {
    <ProtocolObject<P> as AsRef<AnyObject>>::as_ref(object)
}

/// The error returned when a capture descriptor holds an object that is not a device, command
/// queue, or capture scope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnknownMTLCaptureTarget;

impl core::fmt::Display for UnknownMTLCaptureTarget {
    fn fmt(
        &self,
        formatter: &mut core::fmt::Formatter<'_>,
    ) -> core::fmt::Result {
        formatter.write_str("capture object is not a Metal device, command queue, or capture scope")
    }
}

impl std::error::Error for UnknownMTLCaptureTarget {}

fn conforms_to<P: ?Sized + ProtocolType>(object: &AnyObject) -> bool {
    let Some(protocol) = P::protocol() else {
        return false;
    };
    unsafe { msg_send![object, conformsToProtocol: protocol] }
}

extern_class!(
    /// Parameters that describe how to start a capture.
    ///
    /// Availability: macOS 10.15+, iOS 13.0+
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLCaptureDescriptor;
);

extern_conformance!(
    unsafe impl NSCopying for MTLCaptureDescriptor {}
);

unsafe impl CopyingHelper for MTLCaptureDescriptor {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLCaptureDescriptor {}
);

impl MTLCaptureDescriptor {
    extern_methods!(
        /// The destination you want the GPU trace to be captured to.
        #[unsafe(method(destination))]
        #[unsafe(method_family = none)]
        pub fn destination(&self) -> MTLCaptureDestination;

        /// Sets the destination you want the GPU trace to be captured to.
        #[unsafe(method(setDestination:))]
        #[unsafe(method_family = none)]
        pub fn set_destination(
            &self,
            destination: MTLCaptureDestination,
        );
    );

    /// The object that is captured.
    ///
    /// Returns `None` if no object is set.
    ///
    /// # Errors
    ///
    /// Returns [`UnknownMTLCaptureTarget`] if the property was populated outside this API with an
    /// object that is not a device, command queue, or capture scope.
    pub fn capture_object(&self) -> Result<Option<MTLCaptureTarget>, UnknownMTLCaptureTarget> {
        let object: Option<Retained<AnyObject>> = unsafe { msg_send![self, captureObject] };
        let Some(object) = object else {
            return Ok(None);
        };

        if conforms_to::<dyn MTLDevice>(&object) {
            // SAFETY: The runtime conformance check above proves that this
            // object implements `MTLDevice` before changing its Rust view.
            let target = unsafe { Retained::cast_unchecked(object) };
            return Ok(Some(MTLCaptureTarget::Device(target)));
        }
        if conforms_to::<dyn MTLCommandQueue>(&object) {
            // SAFETY: The runtime conformance check above proves that this
            // object implements `MTLCommandQueue` before changing its Rust view.
            let target = unsafe { Retained::cast_unchecked(object) };
            return Ok(Some(MTLCaptureTarget::CommandQueue(target)));
        }
        if conforms_to::<dyn MTLCaptureScope>(&object) {
            // SAFETY: The runtime conformance check above proves that this
            // object implements `MTLCaptureScope` before changing its Rust view.
            let target = unsafe { Retained::cast_unchecked(object) };
            return Ok(Some(MTLCaptureTarget::Scope(target)));
        }

        Err(UnknownMTLCaptureTarget)
    }

    /// Sets the object that is captured.
    pub fn set_capture_object(
        &self,
        capture_object: Option<&MTLCaptureTarget>,
    ) {
        let capture_object = capture_object.map(MTLCaptureTarget::as_any_object);
        unsafe {
            let _: () = msg_send![self, setCaptureObject: capture_object];
        }
    }

    /// The file path the GPU trace document will be captured to.
    ///
    /// Must be specified when [`destination`](Self::destination) is
    /// [`MTLCaptureDestination::GPU_TRACE_DOCUMENT`]. Returns `None` if no URL is set or the URL is not a
    /// file URL.
    pub fn output_path(&self) -> Option<PathBuf> {
        let output_url: Option<Retained<NSURL>> = unsafe { msg_send![self, outputURL] };
        output_url.and_then(|url| url.to_file_path())
    }

    /// Sets the file path the GPU trace document will be captured to.
    ///
    /// # Errors
    ///
    /// Returns an error if `output_path` cannot be represented as a file URL.
    pub fn set_output_path(
        &self,
        output_path: Option<&Path>,
    ) -> Result<(), MetalError> {
        let output_url = output_path.map(|path| file_url(path, "MTLCaptureDescriptor::set_output_path")).transpose()?;
        unsafe {
            let _: () = msg_send![self, setOutputURL: output_url.as_deref()];
        }
        Ok(())
    }
}

impl MTLCaptureDescriptor {
    extern_methods!(
        /// Initializes an allocated descriptor with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates a descriptor with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLCaptureDescriptor {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    ///
    /// # Errors
    ///
    /// Returns an error if a provided path cannot be represented as a file URL.
    #[builder]
    pub fn builder(
        destination: Option<MTLCaptureDestination>,
        capture_object: Option<&MTLCaptureTarget>,
        output_path: Option<&Path>,
    ) -> Result<Retained<Self>, MetalError> {
        let descriptor = Self::new();
        if let Some(destination) = destination {
            descriptor.set_destination(destination);
        }
        if let Some(capture_object) = capture_object {
            descriptor.set_capture_object(Some(capture_object));
        }
        if let Some(output_path) = output_path {
            descriptor.set_output_path(Some(output_path))?;
        }
        Ok(descriptor)
    }
}
