use block2::{Block, RcBlock};
use objc2::{Message, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::NSError;

use crate::{
    CallbackBlock, MTL4BinaryFunction, MTL4MachineLearningPipelineState, MTLComputePipelineReflection,
    MTLComputePipelineState, MTLDynamicLibrary, MTLLibrary, MTLRenderPipelineReflection, MTLRenderPipelineState,
    MetalError, MetalErrorBridge, abort_on_panic,
};

/// A completion handler for an asynchronous Metal call that delivers a new object or an error.
///
/// The closure receives the new object, or `None`, and the error Metal reports, or `None`.
///
/// # Thread safety
///
/// `Send + Sync`: the constructor accepts only `Send + Sync + 'static` closures, and block
/// reference counts are atomic.
pub struct MTLNewObjectCompletionHandler<T: Message>(RcBlock<dyn Fn(*mut T, *mut NSError)>);

unsafe impl<T: Message> Send for MTLNewObjectCompletionHandler<T> {}
unsafe impl<T: Message> Sync for MTLNewObjectCompletionHandler<T> {}

impl<T: Message> MTLNewObjectCompletionHandler<T> {
    /// Creates a callback with captures that can be transferred and shared with Metal's worker threads.
    /// Metal's borrowed callback objects are retained before invoking `handler`.
    ///
    /// [Apple's callback declaration](https://developer.apple.com/documentation/metal/mtldevice/makelibrary(source:options:completionhandler:)) includes:
    ///
    /// > `completionHandler: @escaping @Sendable`
    pub fn new(handler: impl Fn(Option<Retained<T>>, Option<MetalError>) + Send + Sync + 'static) -> Self {
        Self(RcBlock::new(move |object: *mut T, error: *mut NSError| {
            abort_on_panic(|| {
                handler(unsafe { Retained::retain(object) }, unsafe { MetalError::from_unretained(error) })
            });
        }))
    }
}

impl<T: Message> CallbackBlock for MTLNewObjectCompletionHandler<T> {
    type Signature = dyn Fn(*mut T, *mut NSError);

    fn as_block(&self) -> &Block<Self::Signature> {
        &self.0
    }
}

/// A completion handler for an asynchronous Metal pipeline creation that also delivers reflection.
///
/// The closure receives the new pipeline state, its reflection, and the error Metal reports; each is
/// `None` when Metal provides none.
///
/// # Thread safety
///
/// `Send + Sync`: the constructor accepts only `Send + Sync + 'static` closures, and block
/// reference counts are atomic.
pub struct MTLNewObjectWithReflectionCompletionHandler<T: Message, R: Message>(
    RcBlock<dyn Fn(*mut T, *mut R, *mut NSError)>,
);

unsafe impl<T: Message, R: Message> Send for MTLNewObjectWithReflectionCompletionHandler<T, R> {}
unsafe impl<T: Message, R: Message> Sync for MTLNewObjectWithReflectionCompletionHandler<T, R> {}

impl<T: Message, R: Message> MTLNewObjectWithReflectionCompletionHandler<T, R> {
    /// Creates a callback with captures that can be transferred and shared with Metal's worker threads.
    /// Metal's borrowed callback objects are retained before invoking `handler`.
    ///
    /// [Apple's callback declaration](https://developer.apple.com/documentation/metal/mtldevice/makecomputepipelinestate(function:options:completionhandler:)) includes:
    ///
    /// > `completionHandler: @escaping @Sendable`
    pub fn new(
        handler: impl Fn(Option<Retained<T>>, Option<Retained<R>>, Option<MetalError>) + Send + Sync + 'static
    ) -> Self {
        Self(RcBlock::new(move |object: *mut T, reflection: *mut R, error: *mut NSError| {
            abort_on_panic(|| {
                handler(unsafe { Retained::retain(object) }, unsafe { Retained::retain(reflection) }, unsafe {
                    MetalError::from_unretained(error)
                })
            });
        }))
    }
}

impl<T: Message, R: Message> CallbackBlock for MTLNewObjectWithReflectionCompletionHandler<T, R> {
    type Signature = dyn Fn(*mut T, *mut R, *mut NSError);

    fn as_block(&self) -> &Block<Self::Signature> {
        &self.0
    }
}

/// A callback that receives the new library or the error Metal reports.
pub type MTLNewLibraryCompletionHandler = MTLNewObjectCompletionHandler<ProtocolObject<dyn MTLLibrary>>;
/// A callback that receives the new dynamic library or the error Metal reports.
pub type MTLNewDynamicLibraryCompletionHandler = MTLNewObjectCompletionHandler<ProtocolObject<dyn MTLDynamicLibrary>>;
/// A callback that receives the new compute pipeline state or the error Metal reports.
pub type MTLNewComputePipelineStateCompletionHandler =
    MTLNewObjectCompletionHandler<ProtocolObject<dyn MTLComputePipelineState>>;
/// A callback that receives the new render pipeline state or the error Metal reports.
pub type MTLNewRenderPipelineStateCompletionHandler =
    MTLNewObjectCompletionHandler<ProtocolObject<dyn MTLRenderPipelineState>>;
/// A callback Metal calls when the compiler finishes a build task for a binary function.
///
/// Availability: macOS 26.0+, iOS 26.0+
pub type MTL4NewBinaryFunctionCompletionHandler = MTLNewObjectCompletionHandler<ProtocolObject<dyn MTL4BinaryFunction>>;
/// A callback Metal calls when the compiler finishes a build task for a machine learning pipeline state.
///
/// Availability: macOS 26.0+, iOS 26.0+
pub type MTL4NewMachineLearningPipelineStateCompletionHandler =
    MTLNewObjectCompletionHandler<ProtocolObject<dyn MTL4MachineLearningPipelineState>>;
/// A callback that receives the new compute pipeline state, its reflection, or the error Metal reports.
pub type MTLNewComputePipelineStateWithReflectionCompletionHandler = MTLNewObjectWithReflectionCompletionHandler<
    ProtocolObject<dyn MTLComputePipelineState>,
    MTLComputePipelineReflection,
>;
/// A callback that receives the new render pipeline state, its reflection, or the error Metal reports.
pub type MTLNewRenderPipelineStateWithReflectionCompletionHandler = MTLNewObjectWithReflectionCompletionHandler<
    ProtocolObject<dyn MTLRenderPipelineState>,
    MTLRenderPipelineReflection,
>;
