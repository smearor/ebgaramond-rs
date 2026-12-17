//! The EB Garamond typeface, embedded.
//!
//! The bundled variants ship as [`EmbeddedFont`] entries,
//! feature-gated per variant so a binary only carries the weights
//! it declares - plus `all` for the whole set [`EB_GARAMOND`].
//! The font is OFL-licensed (`assets/FONT-LICENSE.txt`), upstream
//! at <https://github.com/octaviopardo/EBGaramond12>.

pub use smearor_commons_font::EmbeddedFont;
pub use smearor_commons_font::EmbeddedFonts;

/// `EBGaramond-Regular.ttf`.
#[cfg(feature = "regular")]
pub const EB_GARAMOND_REGULAR: EmbeddedFont = EmbeddedFont {
    name: "EBGaramond-Regular.ttf",
    bytes: include_bytes!("../assets/EBGaramond-Regular.ttf"),
};

/// `EBGaramond-Bold.ttf`.
#[cfg(feature = "bold")]
pub const EB_GARAMOND_BOLD: EmbeddedFont = EmbeddedFont {
    name: "EBGaramond-Bold.ttf",
    bytes: include_bytes!("../assets/EBGaramond-Bold.ttf"),
};

/// The bundled EB Garamond set.
#[cfg(feature = "all")]
pub const EB_GARAMOND: EmbeddedFonts = EmbeddedFonts::new(&[EB_GARAMOND_REGULAR, EB_GARAMOND_BOLD]);
