# ebgaramond-rs

[![Version](https://img.shields.io/badge/version-0.1.0-f5b700.svg)](https://github.com/smearor/ebgaramond-rs)
[![Rust Edition](https://img.shields.io/badge/rust-2024-00a1e4.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![License](https://img.shields.io/badge/license-MIT-04e762.svg)](LICENSE)
[![Font](https://img.shields.io/badge/font-OFL-dc0073.svg)](crates/ebgaramond/assets/FONT-LICENSE.txt)

The [EB Garamond](https://github.com/octaviopardo/EBGaramond12) typeface as embedded font assets for the
Smearor ecosystem — compiled into the binary, ready for fontconfig
registration via `smearor-commons-font`.

## Usage

```toml
[dependencies]
ebgaramond = { git = "https://github.com/smearor/ebgaramond-rs", features = ["all"] }
```

```rust
ebgaramond::EB_GARAMOND.install_app("my-app");
```

Or a hand-picked set:

```rust
ebgaramond::EB_GARAMOND_REGULAR.install(&dir);
```

## Variants

| Feature | Constant | File |
|---|---|---|
| `bold` | `EB_GARAMOND_BOLD` | `EBGaramond-Bold.otf` |
| `bold-italic` | `EB_GARAMOND_BOLD_ITALIC` | `EBGaramond-BoldItalic.otf` |
| `extra-bold` | `EB_GARAMOND_EXTRA_BOLD` | `EBGaramond-ExtraBold.otf` |
| `extra-bold-italic` | `EB_GARAMOND_EXTRA_BOLD_ITALIC` | `EBGaramond-ExtraBoldItalic.otf` |
| `italic` | `EB_GARAMOND_ITALIC` | `EBGaramond-Italic.otf` |
| `medium` | `EB_GARAMOND_MEDIUM` | `EBGaramond-Medium.otf` |
| `medium-italic` | `EB_GARAMOND_MEDIUM_ITALIC` | `EBGaramond-MediumItalic.otf` |
| `regular` | `EB_GARAMOND_REGULAR` | `EBGaramond-Regular.otf` |
| `semi-bold` | `EB_GARAMOND_SEMI_BOLD` | `EBGaramond-SemiBold.otf` |
| `semi-bold-italic` | `EB_GARAMOND_SEMI_BOLD_ITALIC` | `EBGaramond-SemiBoldItalic.otf` |
| `all` | `EB_GARAMOND` (`EmbeddedFonts`) | the whole set |

## License

- Crate source: [MIT](LICENSE)
- EB Garamond font files: [SIL Open Font License 1.1](crates/ebgaramond/assets/FONT-LICENSE.txt),
  upstream at <https://github.com/octaviopardo/EBGaramond12>
