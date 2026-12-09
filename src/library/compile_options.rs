use std::collections::HashMap;

use objc2::{
    encode::Encoding,
    extern_class, extern_conformance, extern_methods, msg_send,
    rc::{Allocated, Retained},
    runtime::{NSObject, ProtocolObject},
};
use objc2_foundation::{CopyingHelper, NSArray, NSCopying, NSDictionary, NSNumber, NSObjectProtocol, NSString};

use super::{
    MTLCompileSymbolVisibility, MTLFloatingPointConversionRoundingMode, MTLLanguageVersion,
    MTLLibraryOptimizationLevel, MTLLibraryType, MTLMathFloatingPointFunctions, MTLMathMode,
};
use crate::{MTLDynamicLibrary, types::MTLSize};

/// The value of a preprocessor macro in [`MTLCompileOptions::preprocessor_macros`].
///
/// Metal accepts string and number values.
#[derive(Clone, Debug, PartialEq)]
pub enum MTLPreprocessorMacroValue {
    /// A string value.
    String(String),
    /// A signed integer value.
    I64(i64),
    /// An unsigned integer value.
    U64(u64),
    /// A floating-point value.
    F64(f64),
}

impl MTLPreprocessorMacroValue {
    fn from_ns_object(value: Retained<NSObject>) -> Self {
        let value = match value.downcast::<NSString>() {
            Ok(value) => return Self::String(value.to_string()),
            Err(value) => value,
        };

        let value = value.downcast::<NSNumber>().expect("preprocessor macro values are NSString or NSNumber");
        match value.encoding() {
            Encoding::Bool | Encoding::Char | Encoding::Short | Encoding::Int | Encoding::Long | Encoding::LongLong => {
                Self::I64(value.as_i64())
            },
            Encoding::UChar | Encoding::UShort | Encoding::UInt | Encoding::ULong | Encoding::ULongLong => {
                Self::U64(value.as_u64())
            },
            Encoding::Float | Encoding::Double => Self::F64(value.as_f64()),
            encoding => panic!("unexpected NSNumber encoding {encoding:?} in preprocessor macros"),
        }
    }

    fn to_ns_object(&self) -> Retained<NSObject> {
        match self {
            Self::String(value) => NSString::from_str(value).into_super(),
            Self::I64(value) => NSNumber::new_i64(*value).into_super().into_super(),
            Self::U64(value) => NSNumber::new_u64(*value).into_super().into_super(),
            Self::F64(value) => NSNumber::new_f64(*value).into_super().into_super(),
        }
    }
}

extern_class!(
    /// Options for compiling Metal library source.
    ///
    /// Availability: macOS 10.11+, iOS 8.0+
    ///
    /// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlcompileoptions?language=objc)
    #[unsafe(super(NSObject))]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct MTLCompileOptions;
);

extern_conformance!(
    unsafe impl NSCopying for MTLCompileOptions {}
);

unsafe impl CopyingHelper for MTLCompileOptions {
    type Result = Self;
}

extern_conformance!(
    unsafe impl NSObjectProtocol for MTLCompileOptions {}
);

impl MTLCompileOptions {
    extern_methods!(
        /// Whether the compiler may perform floating-point optimizations that may violate the IEEE 754
        /// standard.
        ///
        /// This also enables the high-precision variant of math functions for single-precision floating-point
        /// scalar and vector types. Defaults to `true`.
        ///
        /// Availability: macOS 10.11+, iOS 8.0+; deprecated in macOS 15.0, iOS 18.0
        #[deprecated(note = "use math_mode instead")]
        #[unsafe(method(fastMathEnabled))]
        #[unsafe(method_family = none)]
        pub fn fast_math_enabled(&self) -> bool;

        /// Sets [`fast_math_enabled`][Self::fast_math_enabled].
        ///
        /// Availability: macOS 10.11+, iOS 8.0+; deprecated in macOS 15.0, iOS 18.0
        #[deprecated(note = "use set_math_mode instead")]
        #[unsafe(method(setFastMathEnabled:))]
        #[unsafe(method_family = none)]
        pub fn set_fast_math_enabled(
            &self,
            enabled: bool,
        );

        /// The floating-point arithmetic optimizations. The default depends on the language version.
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(mathMode))]
        #[unsafe(method_family = none)]
        pub fn math_mode(&self) -> MTLMathMode;

        /// Sets [`math_mode`][Self::math_mode].
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(setMathMode:))]
        #[unsafe(method_family = none)]
        pub fn set_math_mode(
            &self,
            math_mode: MTLMathMode,
        );

        /// The default math functions for single-precision floating-point.
        ///
        /// Defaults to [`MTLMathFloatingPointFunctions::Fast`].
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(mathFloatingPointFunctions))]
        #[unsafe(method_family = none)]
        pub fn math_floating_point_functions(&self) -> MTLMathFloatingPointFunctions;

        /// Sets [`math_floating_point_functions`][Self::math_floating_point_functions].
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(setMathFloatingPointFunctions:))]
        #[unsafe(method_family = none)]
        pub fn set_math_floating_point_functions(
            &self,
            functions: MTLMathFloatingPointFunctions,
        );

        /// The Metal Shading Language version used to interpret the source.
        ///
        /// Availability: macOS 10.11+, iOS 9.0+
        #[unsafe(method(languageVersion))]
        #[unsafe(method_family = none)]
        pub fn language_version(&self) -> MTLLanguageVersion;

        /// Sets [`language_version`][Self::language_version].
        ///
        /// Availability: macOS 10.11+, iOS 9.0+
        #[unsafe(method(setLanguageVersion:))]
        #[unsafe(method_family = none)]
        pub fn set_language_version(
            &self,
            version: MTLLanguageVersion,
        );

        /// The type the library is compiled as. Defaults to [`MTLLibraryType::EXECUTABLE`].
        ///
        /// [`MTLLibraryType::EXECUTABLE`] builds a library of `kernel`, `vertex` and `fragment` qualified
        /// functions. [`MTLLibraryType::DYNAMIC`] builds a library used to create an [`MTLDynamicLibrary`],
        /// which contains no qualified functions, but whose unqualified functions and variables can be an
        /// external dependency when compiling other libraries.
        ///
        /// Availability: macOS 11.0+, iOS 14.0+
        #[unsafe(method(libraryType))]
        #[unsafe(method_family = none)]
        pub fn library_type(&self) -> MTLLibraryType;

        /// Sets [`library_type`][Self::library_type].
        ///
        /// Availability: macOS 11.0+, iOS 14.0+
        #[unsafe(method(setLibraryType:))]
        #[unsafe(method_family = none)]
        pub fn set_library_type(
            &self,
            library_type: MTLLibraryType,
        );

        /// Whether the compiler compiles shaders to preserve invariance. Defaults to `false`.
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 14.0+
        #[unsafe(method(preserveInvariance))]
        #[unsafe(method_family = none)]
        pub fn preserve_invariance(&self) -> bool;

        /// Sets [`preserve_invariance`][Self::preserve_invariance].
        ///
        /// Availability: macOS 11.0+, Mac Catalyst 14.0+, iOS 14.0+
        #[unsafe(method(setPreserveInvariance:))]
        #[unsafe(method_family = none)]
        pub fn set_preserve_invariance(
            &self,
            preserve_invariance: bool,
        );

        /// The compiler optimization level.
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(optimizationLevel))]
        #[unsafe(method_family = none)]
        pub fn optimization_level(&self) -> MTLLibraryOptimizationLevel;

        /// Sets [`optimization_level`][Self::optimization_level].
        ///
        /// Availability: macOS 13.0+, iOS 16.0+
        #[unsafe(method(setOptimizationLevel:))]
        #[unsafe(method_family = none)]
        pub fn set_optimization_level(
            &self,
            level: MTLLibraryOptimizationLevel,
        );

        /// The default visibility of symbols; [`MTLCompileSymbolVisibility::Hidden`] adds a compiler command
        /// that hides symbols by default.
        ///
        /// Availability: macOS 13.3+, iOS 16.4+
        #[unsafe(method(compileSymbolVisibility))]
        #[unsafe(method_family = none)]
        pub fn compile_symbol_visibility(&self) -> MTLCompileSymbolVisibility;

        /// Sets [`compile_symbol_visibility`][Self::compile_symbol_visibility].
        ///
        /// Availability: macOS 13.3+, iOS 16.4+
        #[unsafe(method(setCompileSymbolVisibility:))]
        #[unsafe(method_family = none)]
        pub fn set_compile_symbol_visibility(
            &self,
            visibility: MTLCompileSymbolVisibility,
        );

        /// Whether the compiler allows references to undefined symbols.
        ///
        /// Availability: macOS 13.3+, iOS 16.4+
        #[unsafe(method(allowReferencingUndefinedSymbols))]
        #[unsafe(method_family = none)]
        pub fn allow_referencing_undefined_symbols(&self) -> bool;

        /// Sets [`allow_referencing_undefined_symbols`][Self::allow_referencing_undefined_symbols].
        ///
        /// Availability: macOS 13.3+, iOS 16.4+
        #[unsafe(method(setAllowReferencingUndefinedSymbols:))]
        #[unsafe(method_family = none)]
        pub fn set_allow_referencing_undefined_symbols(
            &self,
            allow: bool,
        );

        /// The total threads per threadgroup the compiler assumes.
        ///
        /// Availability: macOS 13.3+, iOS 16.4+
        #[unsafe(method(maxTotalThreadsPerThreadgroup))]
        #[unsafe(method_family = none)]
        pub fn max_total_threads_per_threadgroup(&self) -> usize;

        /// Sets [`max_total_threads_per_threadgroup`][Self::max_total_threads_per_threadgroup].
        ///
        /// Availability: macOS 13.3+, iOS 16.4+
        #[unsafe(method(setMaxTotalThreadsPerThreadgroup:))]
        #[unsafe(method_family = none)]
        pub fn set_max_total_threads_per_threadgroup(
            &self,
            max_total_threads: usize,
        );

        /// The required threads per threadgroup during dispatches.
        ///
        /// The `threads_per_threadgroup` argument of any dispatch must match this value if it is set. A size of
        /// 0 in every dimension disables this property.
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(requiredThreadsPerThreadgroup))]
        #[unsafe(method_family = none)]
        pub fn required_threads_per_threadgroup(&self) -> MTLSize;

        /// Sets [`required_threads_per_threadgroup`][Self::required_threads_per_threadgroup].
        ///
        /// Availability: macOS 26.0+, iOS 26.0+
        #[unsafe(method(setRequiredThreadsPerThreadgroup:))]
        #[unsafe(method_family = none)]
        pub fn set_required_threads_per_threadgroup(
            &self,
            size: MTLSize,
        );

        /// Whether the compiler enables logging in the shader. Defaults to `false`.
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(enableLogging))]
        #[unsafe(method_family = none)]
        pub fn enable_logging(&self) -> bool;

        /// Sets [`enable_logging`][Self::enable_logging].
        ///
        /// Availability: macOS 15.0+, iOS 18.0+
        #[unsafe(method(setEnableLogging:))]
        #[unsafe(method_family = none)]
        pub fn set_enable_logging(
            &self,
            enable_logging: bool,
        );

        /// The rounding mode for narrowing floating-point conversions.
        ///
        /// Defaults to [`MTLFloatingPointConversionRoundingMode::ToNearestEven`].
        ///
        /// Availability: macOS 27.0+, iOS 27.0+
        #[unsafe(method(floatingPointConversionRoundingMode))]
        #[unsafe(method_family = none)]
        pub fn floating_point_conversion_rounding_mode(&self) -> MTLFloatingPointConversionRoundingMode;

        /// Sets [`floating_point_conversion_rounding_mode`][Self::floating_point_conversion_rounding_mode].
        ///
        /// Availability: macOS 27.0+, iOS 27.0+
        #[unsafe(method(setFloatingPointConversionRoundingMode:))]
        #[unsafe(method_family = none)]
        pub fn set_floating_point_conversion_rounding_mode(
            &self,
            mode: MTLFloatingPointConversionRoundingMode,
        );
    );

    /// The preprocessor macros to consider when compiling the source, keyed by macro name.
    ///
    /// Defaults to `None`.
    ///
    /// # Panics
    ///
    /// Panics if a value is not a string or a number, which Metal does not allow.
    pub fn preprocessor_macros(&self) -> Option<HashMap<String, MTLPreprocessorMacroValue>> {
        let macros: Option<Retained<NSDictionary<NSString, NSObject>>> = unsafe { msg_send![self, preprocessorMacros] };
        macros.map(|macros| {
            let (keys, values) = macros.to_vecs();
            keys.into_iter()
                .map(|key| key.to_string())
                .zip(values.into_iter().map(MTLPreprocessorMacroValue::from_ns_object))
                .collect()
        })
    }

    /// Sets [`preprocessor_macros`][Self::preprocessor_macros].
    pub fn set_preprocessor_macros(
        &self,
        macros: Option<&HashMap<&str, MTLPreprocessorMacroValue>>,
    ) {
        let macros = macros.map(|macros| {
            let keys: Vec<Retained<NSString>> = macros.keys().map(|key| NSString::from_str(key)).collect();
            let key_refs: Vec<&NSString> = keys.iter().map(|key| &**key).collect();
            let values: Vec<Retained<NSObject>> =
                macros.values().map(MTLPreprocessorMacroValue::to_ns_object).collect();
            let value_refs: Vec<&NSObject> = values.iter().map(|value| &**value).collect();
            NSDictionary::from_slices(&key_refs, &value_refs)
        });
        unsafe {
            let _: () = msg_send![self, setPreprocessorMacros: macros.as_deref()];
        }
    }

    /// The dynamic libraries to link against.
    ///
    /// The install name of each library is embedded into the compilation result. When a function from the
    /// resulting library is used, the embedded install names automatically load the dynamic libraries.
    /// `None` when no libraries should be loaded automatically, either because the library has no external
    /// dependencies or because
    /// [`MTLComputePipelineDescriptor::preloaded_libraries`](crate::MTLComputePipelineDescriptor::preloaded_libraries)
    /// supplies them when creating the pipeline state.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    pub fn libraries(&self) -> Option<Box<[Retained<ProtocolObject<dyn MTLDynamicLibrary>>]>> {
        let libraries: Option<Retained<NSArray<ProtocolObject<dyn MTLDynamicLibrary>>>> =
            unsafe { msg_send![self, libraries] };
        libraries.map(|libraries| libraries.to_vec().into_boxed_slice())
    }

    /// Sets [`libraries`][Self::libraries].
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    pub fn set_libraries(
        &self,
        libraries: Option<&[&ProtocolObject<dyn MTLDynamicLibrary>]>,
    ) {
        let libraries = libraries.map(NSArray::from_slice);
        unsafe {
            let _: () = msg_send![self, setLibraries: libraries.as_deref()];
        }
    }

    /// The install name of the dynamic library being compiled.
    ///
    /// The install name is embedded into any other library that links against the compilation result, and is
    /// used to find the dynamic library when a pipeline state that depends on it is created. Specify one of:
    ///
    /// - an absolute path to a file from which the dynamic library can be loaded;
    /// - a path relative to `@executable_path`, which is replaced with the directory of the library that
    ///   contains the entry-point function used to create the pipeline state;
    /// - a path relative to `@loader_path`, which is replaced with the directory of the library that embeds
    ///   this install name.
    ///
    /// The first suits a dynamic library written with
    /// [`MTLDynamicLibraryExt::serialize_to_path`](crate::MTLDynamicLibraryExt::serialize_to_path) on the
    /// current device; the others suit libraries installed in a bundle or app.
    ///
    /// Ignored unless [`library_type`][Self::library_type] is [`MTLLibraryType::DYNAMIC`], in which case it
    /// must not be `None` or compilation fails.
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    pub fn install_name(&self) -> Option<String> {
        let name: Option<Retained<NSString>> = unsafe { msg_send![self, installName] };
        name.map(|name| name.to_string())
    }

    /// Sets [`install_name`][Self::install_name].
    ///
    /// Availability: macOS 11.0+, iOS 14.0+
    pub fn set_install_name(
        &self,
        name: Option<&str>,
    ) {
        unsafe {
            let _: () = msg_send![self, setInstallName: name.map(NSString::from_str).as_deref()];
        }
    }
}

impl MTLCompileOptions {
    extern_methods!(
        /// Initializes allocated compile options with default values.
        #[unsafe(method(init))]
        #[unsafe(method_family = init)]
        pub fn init(this: Allocated<Self>) -> Retained<Self>;

        /// Creates compile options with default values.
        #[unsafe(method(new))]
        #[unsafe(method_family = new)]
        pub fn new() -> Retained<Self>;
    );
}

#[cfg(feature = "bon")]
#[bon::bon]
impl MTLCompileOptions {
    /// Creates a descriptor and applies each provided property; unset properties keep their defaults.
    #[builder]
    pub fn builder(
        math_mode: Option<MTLMathMode>,
        math_floating_point_functions: Option<MTLMathFloatingPointFunctions>,
        language_version: Option<MTLLanguageVersion>,
        library_type: Option<MTLLibraryType>,
        preserve_invariance: Option<bool>,
        optimization_level: Option<MTLLibraryOptimizationLevel>,
        compile_symbol_visibility: Option<MTLCompileSymbolVisibility>,
        allow_referencing_undefined_symbols: Option<bool>,
        max_total_threads_per_threadgroup: Option<usize>,
        required_threads_per_threadgroup: Option<MTLSize>,
        enable_logging: Option<bool>,
        floating_point_conversion_rounding_mode: Option<MTLFloatingPointConversionRoundingMode>,
        preprocessor_macros: Option<&HashMap<&str, MTLPreprocessorMacroValue>>,
        libraries: Option<&[&ProtocolObject<dyn MTLDynamicLibrary>]>,
        install_name: Option<&str>,
    ) -> Retained<Self> {
        let descriptor = Self::new();
        if let Some(math_mode) = math_mode {
            descriptor.set_math_mode(math_mode);
        }
        if let Some(math_floating_point_functions) = math_floating_point_functions {
            descriptor.set_math_floating_point_functions(math_floating_point_functions);
        }
        if let Some(language_version) = language_version {
            descriptor.set_language_version(language_version);
        }
        if let Some(library_type) = library_type {
            descriptor.set_library_type(library_type);
        }
        if let Some(preserve_invariance) = preserve_invariance {
            descriptor.set_preserve_invariance(preserve_invariance);
        }
        if let Some(optimization_level) = optimization_level {
            descriptor.set_optimization_level(optimization_level);
        }
        if let Some(compile_symbol_visibility) = compile_symbol_visibility {
            descriptor.set_compile_symbol_visibility(compile_symbol_visibility);
        }
        if let Some(allow_referencing_undefined_symbols) = allow_referencing_undefined_symbols {
            descriptor.set_allow_referencing_undefined_symbols(allow_referencing_undefined_symbols);
        }
        if let Some(max_total_threads_per_threadgroup) = max_total_threads_per_threadgroup {
            descriptor.set_max_total_threads_per_threadgroup(max_total_threads_per_threadgroup);
        }
        if let Some(required_threads_per_threadgroup) = required_threads_per_threadgroup {
            descriptor.set_required_threads_per_threadgroup(required_threads_per_threadgroup);
        }
        if let Some(enable_logging) = enable_logging {
            descriptor.set_enable_logging(enable_logging);
        }
        if let Some(floating_point_conversion_rounding_mode) = floating_point_conversion_rounding_mode {
            descriptor.set_floating_point_conversion_rounding_mode(floating_point_conversion_rounding_mode);
        }
        if let Some(preprocessor_macros) = preprocessor_macros {
            descriptor.set_preprocessor_macros(Some(preprocessor_macros));
        }
        if let Some(libraries) = libraries {
            descriptor.set_libraries(Some(libraries));
        }
        if let Some(install_name) = install_name {
            descriptor.set_install_name(Some(install_name));
        }
        descriptor
    }
}
