//! The EB Garamond typeface, embedded.
//!
//! All 10 OpenType variants ship as [`EmbeddedFont`] entries,
//! feature-gated per variant so a binary only carries the weights
//! it declares - plus `all` for the whole set [`EB_GARAMOND`].
//! The font is OFL-licensed (`assets/FONT-LICENSE.txt`), upstream
//! at <https://github.com/octaviopardo/EBGaramond12>.

pub use smearor_commons_font::EmbeddedFont;
pub use smearor_commons_font::EmbeddedFonts;

/// `EBGaramond-Bold.otf` - bold.
#[cfg(feature = "bold")]
pub const EB_GARAMOND_BOLD: EmbeddedFont = EmbeddedFont {
    name: "EBGaramond-Bold.otf",
    bytes: include_bytes!("../assets/EBGaramond-Bold.otf"),
};

/// `EBGaramond-BoldItalic.otf` - bold italic.
#[cfg(feature = "bold-italic")]
pub const EB_GARAMOND_BOLD_ITALIC: EmbeddedFont = EmbeddedFont {
    name: "EBGaramond-BoldItalic.otf",
    bytes: include_bytes!("../assets/EBGaramond-BoldItalic.otf"),
};

/// `EBGaramond-ExtraBold.otf` - extra bold.
#[cfg(feature = "extra-bold")]
pub const EB_GARAMOND_EXTRA_BOLD: EmbeddedFont = EmbeddedFont {
    name: "EBGaramond-ExtraBold.otf",
    bytes: include_bytes!("../assets/EBGaramond-ExtraBold.otf"),
};

/// `EBGaramond-ExtraBoldItalic.otf` - extra bold italic.
#[cfg(feature = "extra-bold-italic")]
pub const EB_GARAMOND_EXTRA_BOLD_ITALIC: EmbeddedFont = EmbeddedFont {
    name: "EBGaramond-ExtraBoldItalic.otf",
    bytes: include_bytes!("../assets/EBGaramond-ExtraBoldItalic.otf"),
};

/// `EBGaramond-Italic.otf` - italic.
#[cfg(feature = "italic")]
pub const EB_GARAMOND_ITALIC: EmbeddedFont = EmbeddedFont {
    name: "EBGaramond-Italic.otf",
    bytes: include_bytes!("../assets/EBGaramond-Italic.otf"),
};

/// `EBGaramond-Medium.otf` - medium.
#[cfg(feature = "medium")]
pub const EB_GARAMOND_MEDIUM: EmbeddedFont = EmbeddedFont {
    name: "EBGaramond-Medium.otf",
    bytes: include_bytes!("../assets/EBGaramond-Medium.otf"),
};

/// `EBGaramond-MediumItalic.otf` - medium italic.
#[cfg(feature = "medium-italic")]
pub const EB_GARAMOND_MEDIUM_ITALIC: EmbeddedFont = EmbeddedFont {
    name: "EBGaramond-MediumItalic.otf",
    bytes: include_bytes!("../assets/EBGaramond-MediumItalic.otf"),
};

/// `EBGaramond-Regular.otf` - regular.
#[cfg(feature = "regular")]
pub const EB_GARAMOND_REGULAR: EmbeddedFont = EmbeddedFont {
    name: "EBGaramond-Regular.otf",
    bytes: include_bytes!("../assets/EBGaramond-Regular.otf"),
};

/// `EBGaramond-SemiBold.otf` - semi bold.
#[cfg(feature = "semi-bold")]
pub const EB_GARAMOND_SEMI_BOLD: EmbeddedFont = EmbeddedFont {
    name: "EBGaramond-SemiBold.otf",
    bytes: include_bytes!("../assets/EBGaramond-SemiBold.otf"),
};

/// `EBGaramond-SemiBoldItalic.otf` - semi bold italic.
#[cfg(feature = "semi-bold-italic")]
pub const EB_GARAMOND_SEMI_BOLD_ITALIC: EmbeddedFont = EmbeddedFont {
    name: "EBGaramond-SemiBoldItalic.otf",
    bytes: include_bytes!("../assets/EBGaramond-SemiBoldItalic.otf"),
};

/// All bundled EB Garamond variants.
#[cfg(feature = "all")]
pub const EB_GARAMOND: EmbeddedFonts = EmbeddedFonts::new(&[
    EB_GARAMOND_BOLD,
    EB_GARAMOND_BOLD_ITALIC,
    EB_GARAMOND_EXTRA_BOLD,
    EB_GARAMOND_EXTRA_BOLD_ITALIC,
    EB_GARAMOND_ITALIC,
    EB_GARAMOND_MEDIUM,
    EB_GARAMOND_MEDIUM_ITALIC,
    EB_GARAMOND_REGULAR,
    EB_GARAMOND_SEMI_BOLD,
    EB_GARAMOND_SEMI_BOLD_ITALIC,
]);
