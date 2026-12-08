use objc2::{Encode, Encoding, RefEncode};

/// A Metal feature set, superseded by [`MTLGPUFamily`](crate::MTLGPUFamily).
///
/// Availability: macOS 10.11+, iOS 8.0+, tvOS 9.0+; deprecated in macOS 13.0, iOS 16.0, tvOS 16.0
///
/// See also [Apple's documentation](https://developer.apple.com/documentation/metal/mtlfeatureset?language=objc)
#[expect(non_camel_case_types, reason = "variant names match Apple's MTLFeatureSet constants")]
#[deprecated(note = "use MTLGPUFamily instead")]
#[repr(u64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MTLFeatureSet {
    /// iOS GPU family 1, version 1.
    ///
    /// Availability: iOS 8.0+; unavailable on macOS, Mac Catalyst, tvOS
    #[cfg(any(all(target_os = "ios", not(target_abi = "macabi")), target_os = "visionos"))]
    iOS_GPUFamily1_v1 = 0,
    /// iOS GPU family 2, version 1.
    ///
    /// Availability: iOS 8.0+; unavailable on macOS, Mac Catalyst, tvOS
    #[cfg(any(all(target_os = "ios", not(target_abi = "macabi")), target_os = "visionos"))]
    iOS_GPUFamily2_v1 = 1,

    /// iOS GPU family 1, version 2.
    ///
    /// Availability: iOS 9.0+; unavailable on macOS, Mac Catalyst, tvOS
    #[cfg(any(all(target_os = "ios", not(target_abi = "macabi")), target_os = "visionos"))]
    iOS_GPUFamily1_v2 = 2,
    /// iOS GPU family 2, version 2.
    ///
    /// Availability: iOS 9.0+; unavailable on macOS, Mac Catalyst, tvOS
    #[cfg(any(all(target_os = "ios", not(target_abi = "macabi")), target_os = "visionos"))]
    iOS_GPUFamily2_v2 = 3,
    /// iOS GPU family 3, version 1.
    ///
    /// Availability: iOS 9.0+; unavailable on macOS, Mac Catalyst, tvOS
    #[cfg(any(all(target_os = "ios", not(target_abi = "macabi")), target_os = "visionos"))]
    iOS_GPUFamily3_v1 = 4,

    /// iOS GPU family 1, version 3.
    ///
    /// Availability: iOS 10.0+; unavailable on macOS, Mac Catalyst, tvOS
    #[cfg(any(all(target_os = "ios", not(target_abi = "macabi")), target_os = "visionos"))]
    iOS_GPUFamily1_v3 = 5,
    /// iOS GPU family 2, version 3.
    ///
    /// Availability: iOS 10.0+; unavailable on macOS, Mac Catalyst, tvOS
    #[cfg(any(all(target_os = "ios", not(target_abi = "macabi")), target_os = "visionos"))]
    iOS_GPUFamily2_v3 = 6,
    /// iOS GPU family 3, version 2.
    ///
    /// Availability: iOS 10.0+; unavailable on macOS, Mac Catalyst, tvOS
    #[cfg(any(all(target_os = "ios", not(target_abi = "macabi")), target_os = "visionos"))]
    iOS_GPUFamily3_v2 = 7,

    /// iOS GPU family 1, version 4.
    ///
    /// Availability: iOS 11.0+; unavailable on macOS, Mac Catalyst, tvOS
    #[cfg(any(all(target_os = "ios", not(target_abi = "macabi")), target_os = "visionos"))]
    iOS_GPUFamily1_v4 = 8,
    /// iOS GPU family 2, version 4.
    ///
    /// Availability: iOS 11.0+; unavailable on macOS, Mac Catalyst, tvOS
    #[cfg(any(all(target_os = "ios", not(target_abi = "macabi")), target_os = "visionos"))]
    iOS_GPUFamily2_v4 = 9,
    /// iOS GPU family 3, version 3.
    ///
    /// Availability: iOS 11.0+; unavailable on macOS, Mac Catalyst, tvOS
    #[cfg(any(all(target_os = "ios", not(target_abi = "macabi")), target_os = "visionos"))]
    iOS_GPUFamily3_v3 = 10,
    /// iOS GPU family 4, version 1.
    ///
    /// Availability: iOS 11.0+; unavailable on macOS, Mac Catalyst, tvOS
    #[cfg(any(all(target_os = "ios", not(target_abi = "macabi")), target_os = "visionos"))]
    iOS_GPUFamily4_v1 = 11,

    /// iOS GPU family 1, version 5.
    ///
    /// Availability: iOS 12.0+; unavailable on macOS, Mac Catalyst, tvOS
    #[cfg(any(all(target_os = "ios", not(target_abi = "macabi")), target_os = "visionos"))]
    iOS_GPUFamily1_v5 = 12,
    /// iOS GPU family 2, version 5.
    ///
    /// Availability: iOS 12.0+; unavailable on macOS, Mac Catalyst, tvOS
    #[cfg(any(all(target_os = "ios", not(target_abi = "macabi")), target_os = "visionos"))]
    iOS_GPUFamily2_v5 = 13,
    /// iOS GPU family 3, version 4.
    ///
    /// Availability: iOS 12.0+; unavailable on macOS, Mac Catalyst, tvOS
    #[cfg(any(all(target_os = "ios", not(target_abi = "macabi")), target_os = "visionos"))]
    iOS_GPUFamily3_v4 = 14,
    /// iOS GPU family 4, version 2.
    ///
    /// Availability: iOS 12.0+; unavailable on macOS, Mac Catalyst, tvOS
    #[cfg(any(all(target_os = "ios", not(target_abi = "macabi")), target_os = "visionos"))]
    iOS_GPUFamily4_v2 = 15,
    /// iOS GPU family 5, version 1.
    ///
    /// Availability: iOS 12.0+; unavailable on macOS, Mac Catalyst, tvOS
    #[cfg(any(all(target_os = "ios", not(target_abi = "macabi")), target_os = "visionos"))]
    iOS_GPUFamily5_v1 = 16,

    /// macOS GPU family 1, version 1.
    ///
    /// Availability: macOS 10.11+; unavailable on iOS, Mac Catalyst
    #[cfg(target_os = "macos")]
    macOS_GPUFamily1_v1 = 10000,
    /// macOS GPU family 1, version 2.
    ///
    /// Availability: macOS 10.12+; unavailable on iOS, Mac Catalyst
    #[cfg(target_os = "macos")]
    macOS_GPUFamily1_v2 = 10001,
    /// macOS read-write texture tier 2.
    ///
    /// Availability: macOS 10.12+; unavailable on iOS
    #[cfg(target_os = "macos")]
    macOS_ReadWriteTextureTier2 = 10002,

    /// macOS GPU family 1, version 3.
    ///
    /// Availability: macOS 10.13+; unavailable on iOS, Mac Catalyst
    #[cfg(target_os = "macos")]
    macOS_GPUFamily1_v3 = 10003,

    /// macOS GPU family 1, version 4.
    ///
    /// Availability: macOS 10.14+; unavailable on iOS, Mac Catalyst
    #[cfg(target_os = "macos")]
    macOS_GPUFamily1_v4 = 10004,
    /// macOS GPU family 2, version 1.
    ///
    /// Availability: macOS 10.14+; unavailable on iOS, Mac Catalyst
    #[cfg(target_os = "macos")]
    macOS_GPUFamily2_v1 = 10005,

    /// tvOS GPU family 1, version 1.
    ///
    /// Availability: tvOS 9.0+; unavailable on macOS, iOS
    #[cfg(target_os = "tvos")]
    tvOS_GPUFamily1_v1 = 30000,
    /// tvOS GPU family 1, version 2.
    ///
    /// Availability: tvOS 10.0+; unavailable on macOS, iOS
    #[cfg(target_os = "tvos")]
    tvOS_GPUFamily1_v2 = 30001,
    /// tvOS GPU family 1, version 3.
    ///
    /// Availability: tvOS 11.0+; unavailable on macOS, iOS
    #[cfg(target_os = "tvos")]
    tvOS_GPUFamily1_v3 = 30002,
    /// tvOS GPU family 2, version 1.
    ///
    /// Availability: tvOS 11.0+; unavailable on macOS, iOS
    #[cfg(target_os = "tvos")]
    tvOS_GPUFamily2_v1 = 30003,
    /// tvOS GPU family 1, version 4.
    ///
    /// Availability: tvOS 12.0+; unavailable on macOS, iOS
    #[cfg(target_os = "tvos")]
    tvOS_GPUFamily1_v4 = 30004,
    /// tvOS GPU family 2, version 2.
    ///
    /// Availability: tvOS 12.0+; unavailable on macOS, iOS
    #[cfg(target_os = "tvos")]
    tvOS_GPUFamily2_v2 = 30005,
}

#[cfg(any(target_os = "macos", target_os = "tvos"))]
#[expect(
    deprecated,
    non_upper_case_globals,
    reason = "implements the deprecated MTLFeatureSet; alias names match Apple's constants"
)]
impl MTLFeatureSet {
    /// Former name of [`macOS_GPUFamily1_v1`](Self::macOS_GPUFamily1_v1).
    ///
    /// Availability: macOS 10.11+; unavailable on iOS
    #[deprecated(note = "use macOS_GPUFamily1_v1")]
    #[cfg(target_os = "macos")]
    pub const OSX_GPUFamily1_v1: Self = Self::macOS_GPUFamily1_v1;

    /// Former name of [`macOS_GPUFamily1_v2`](Self::macOS_GPUFamily1_v2).
    ///
    /// Availability: macOS 10.12+; unavailable on iOS
    #[deprecated(note = "use macOS_GPUFamily1_v2")]
    #[cfg(target_os = "macos")]
    pub const OSX_GPUFamily1_v2: Self = Self::macOS_GPUFamily1_v2;

    /// Former name of [`macOS_ReadWriteTextureTier2`](Self::macOS_ReadWriteTextureTier2).
    ///
    /// Availability: macOS 10.12+; unavailable on iOS
    #[deprecated(note = "use macOS_ReadWriteTextureTier2")]
    #[cfg(target_os = "macos")]
    pub const OSX_ReadWriteTextureTier2: Self = Self::macOS_ReadWriteTextureTier2;

    /// Former name of [`tvOS_GPUFamily1_v1`](Self::tvOS_GPUFamily1_v1).
    ///
    /// Availability: tvOS 9.0+; unavailable on macOS, iOS
    #[deprecated(note = "use tvOS_GPUFamily1_v1")]
    #[cfg(target_os = "tvos")]
    pub const TVOS_GPUFamily1_v1: Self = Self::tvOS_GPUFamily1_v1;
}

#[expect(deprecated, reason = "implements the deprecated MTLFeatureSet")]
unsafe impl Encode for MTLFeatureSet {
    const ENCODING: Encoding = u64::ENCODING;
}

#[expect(deprecated, reason = "implements the deprecated MTLFeatureSet")]
unsafe impl RefEncode for MTLFeatureSet {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
