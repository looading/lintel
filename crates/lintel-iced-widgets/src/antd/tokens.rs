//! Ant Design 5.x design tokens, mapped onto iced [`Color`]s and layout metrics.
//!
//! The values here follow the Ant Design 5 seed/map tokens and the derived
//! tokens of the default (light) and dark algorithms. They are intentionally
//! plain data so applications can build their own [`crate::antd::AntTheme`] via
//! struct update syntax or override individual tokens.
//!
//! Reference: <https://ant.design/docs/spec/colors-cn> and
//! <https://ant.design/docs/spec/introduce-cn>.

use lintel_lib_iced::{Color, Shadow, Vector};

/// Light vs dark appearance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Appearance {
  /// Ant Design default light algorithm.
  #[default]
  Light,
  /// Ant Design dark algorithm.
  Dark,
}

/// The complete Ant Design visual language needed by the widget suite.
///
/// Every field is a token: components never hard-code palette values.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AntTheme {
  pub appearance: Appearance,

  // ---- Brand / status -------------------------------------------------
  /// `colorPrimary` — daybreak blue `#1677ff` (light) / `#3c89e8` (dark).
  pub color_primary: Color,
  /// `colorPrimaryHover` (`blue-5` / lightened dark primary).
  pub color_primary_hover: Color,
  /// `colorPrimaryActive` (`blue-7`).
  pub color_primary_active: Color,
  /// `colorPrimaryBg` — weakest primary wash (`blue-1`).
  pub color_primary_bg: Color,
  /// `colorPrimaryBgHover` (`blue-2`).
  pub color_primary_bg_hover: Color,
  /// `colorPrimaryBorder` (`blue-3`).
  pub color_primary_border: Color,
  /// `colorPrimaryBorderHover` (`blue-4`).
  pub color_primary_border_hover: Color,

  pub color_success: Color,
  /// Solid-button hover (green step 5 `#73d13d`). Stroke/border hover uses
  /// [`AntTheme::color_success_border_hover`] (step 4).
  pub color_success_hover: Color,
  pub color_success_active: Color,
  pub color_success_bg: Color,
  pub color_success_border: Color,
  /// Map token `colorSuccessHover` (`#95de64`, step 4) for border hover.
  pub color_success_border_hover: Color,

  pub color_warning: Color,
  /// Solid-button hover (gold step 5 `#ffc53d`).
  pub color_warning_hover: Color,
  pub color_warning_active: Color,
  pub color_warning_bg: Color,
  pub color_warning_border: Color,
  /// Map token `colorWarningHover` (`#ffd666`, step 4) for border hover.
  pub color_warning_border_hover: Color,

  pub color_error: Color,
  /// Solid-button hover (red step 5 `#ff7875`).
  pub color_error_hover: Color,
  pub color_error_active: Color,
  pub color_error_bg: Color,
  pub color_error_border: Color,
  /// Border hover (`#ffa39e`, step 4).
  pub color_error_border_hover: Color,

  pub color_info: Color,
  pub color_info_bg: Color,

  // ---- Text -----------------------------------------------------------
  /// `colorText` — strongest text.
  pub text: Color,
  /// `colorTextSecondary`.
  pub text_secondary: Color,
  /// `colorTextTertiary` (placeholders / disabled-ish).
  pub text_tertiary: Color,
  /// `colorTextQuaternary`.
  pub text_quaternary: Color,
  /// Text color used on top of saturated primary/status fills.
  pub text_on_solid: Color,

  // ---- Borders --------------------------------------------------------
  /// `colorBorder` — strongest component border.
  pub border: Color,
  /// `colorBorderSecondary` — dividers / subtle borders.
  pub border_secondary: Color,

  // ---- Surfaces -------------------------------------------------------
  /// `colorBgLayout` — the canvas behind containers.
  pub bg_layout: Color,
  /// `colorBgContainer` — cards / inputs / buttons.
  pub bg_container: Color,
  /// `colorBgElevated` — dropdowns / modals / popovers.
  pub bg_elevated: Color,
  /// `colorBgSpotlight` — tooltips and dark spotlights.
  pub bg_spotlight: Color,
  /// `colorBgMask` — modal scrim.
  pub mask: Color,

  // ---- Fills (hover backgrounds) -------------------------------------
  pub fill: Color,
  pub fill_secondary: Color,
  pub fill_tertiary: Color,
  pub fill_quaternary: Color,

  // ---- Palette scales (tags / badges / custom) ------------------------
  pub blue: [Color; 10],
  pub green: [Color; 10],
  pub gold: [Color; 10],
  pub red: [Color; 10],
  pub purple: [Color; 10],
  pub cyan: [Color; 10],
  pub magenta: [Color; 10],
  pub orange: [Color; 10],
  pub geekblue: [Color; 10],
  pub lime: [Color; 10],
  pub volcano: [Color; 10],

  // ---- Typography -----------------------------------------------------
  /// Base font size (`fontSize` = 14).
  pub font_size: f32,
  pub font_size_sm: f32,
  pub font_size_lg: f32,
  pub font_size_xl: f32,
  pub font_size_heading_5: f32,
  pub font_size_heading_4: f32,
  pub font_size_heading_3: f32,
  pub font_size_heading_2: f32,
  pub font_size_heading_1: f32,
  /// Base line height in pixels (`lineHeight` 1.5714 × 14 ≈ 22).
  pub line_height: f32,
  pub font_weight_strong: f32,

  // ---- Radius ---------------------------------------------------------
  pub radius: f32,
  pub radius_sm: f32,
  pub radius_lg: f32,
  pub radius_xl: f32,
  pub radius_circle: f32,

  // ---- Control heights ------------------------------------------------
  /// `controlHeightXS` = 16.
  pub control_height_xs: f32,
  pub control_height_sm: f32,
  pub control_height: f32,
  pub control_height_lg: f32,

  // ---- Spacing scale (4px base unit) ---------------------------------
  // Official aliases: XXS=4, XS=8, SM=12, base padding/margin=16, MD=20,
  // LG=24, XL=32, XXL=48. Note the `MD` trap: `paddingMD` is 20 while the
  // bare `padding` token is 16.
  pub padding_xxs: f32,
  pub padding_xs: f32,
  pub padding_sm: f32,
  /// Bare `padding` token = 16.
  pub padding_base: f32,
  /// `paddingMD` = 20.
  pub padding_md: f32,
  pub padding_lg: f32,
  pub padding_xl: f32,
  pub margin_xs: f32,
  pub margin_sm: f32,
  /// Bare `margin` token = 16.
  pub margin_base: f32,
  /// `marginMD` = 20.
  pub margin_md: f32,
  pub margin_lg: f32,
  pub margin_xl: f32,
  pub margin_xxl: f32,

  // ---- Shadows --------------------------------------------------------
  /// `boxShadow` — subtle card/control shadow.
  pub shadow: Shadow,
  /// `boxShadowSecondary` — elevated overlays (modal/drawer/popover).
  pub shadow_elevated: Shadow,
  /// `boxShadowCard`.
  pub shadow_card: Shadow,
  /// Focus ring around inputs/buttons (`0 0 0 2px rgba(22,119,255,.1)`).
  pub focus_ring: Color,

  // ---- Motion (seconds) ----------------------------------------------
  pub motion_duration_fast: f32,
  pub motion_duration_mid: f32,
  pub motion_duration_slow: f32,
}

impl AntTheme {
  /// Ant Design 5 default light theme.
  pub fn light() -> Self {
    let black = Color::BLACK;
    let white = Color::WHITE;

    Self {
      appearance: Appearance::Light,

      color_primary: rgb(0x16, 0x77, 0xff),
      color_primary_hover: rgb(0x40, 0x96, 0xff),
      color_primary_active: rgb(0x09, 0x58, 0xd9),
      color_primary_bg: rgb(0xe6, 0xf4, 0xff),
      color_primary_bg_hover: rgb(0xba, 0xe0, 0xff),
      color_primary_border: rgb(0x91, 0xca, 0xff),
      color_primary_border_hover: rgb(0x69, 0xb1, 0xff),

      color_success: rgb(0x52, 0xc4, 0x1a),
      color_success_hover: rgb(0x73, 0xd1, 0x3d),
      color_success_active: rgb(0x38, 0x9e, 0x0d),
      color_success_bg: rgb(0xf6, 0xff, 0xed),
      color_success_border: rgb(0xb7, 0xeb, 0x8f),
      color_success_border_hover: rgb(0x95, 0xde, 0x64),

      color_warning: rgb(0xfa, 0xad, 0x14),
      color_warning_hover: rgb(0xff, 0xc5, 0x3d),
      color_warning_active: rgb(0xd4, 0x88, 0x06),
      color_warning_bg: rgb(0xff, 0xfb, 0xe6),
      color_warning_border: rgb(0xff, 0xe5, 0x8f),
      color_warning_border_hover: rgb(0xff, 0xd6, 0x66),

      color_error: rgb(0xff, 0x4d, 0x4f),
      color_error_hover: rgb(0xff, 0x78, 0x75),
      color_error_active: rgb(0xd9, 0x36, 0x3e),
      color_error_bg: rgb(0xff, 0xf2, 0xf0),
      color_error_border: rgb(0xff, 0xcc, 0xc7),
      color_error_border_hover: rgb(0xff, 0xa3, 0x9e),

      color_info: rgb(0x16, 0x77, 0xff),
      color_info_bg: rgb(0xe6, 0xf4, 0xff),

      text: rgba(0, 0, 0, 0.88),
      text_secondary: rgba(0, 0, 0, 0.65),
      text_tertiary: rgba(0, 0, 0, 0.45),
      text_quaternary: rgba(0, 0, 0, 0.25),
      text_on_solid: white,

      border: rgb(0xd9, 0xd9, 0xd9),
      border_secondary: rgb(0xf0, 0xf0, 0xf0),

      bg_layout: rgb(0xf5, 0xf5, 0xf5),
      bg_container: white,
      bg_elevated: white,
      bg_spotlight: rgba(0, 0, 0, 0.85),
      mask: rgba(0, 0, 0, 0.45),

      fill: rgba(0, 0, 0, 0.15),
      fill_secondary: rgba(0, 0, 0, 0.06),
      fill_tertiary: rgba(0, 0, 0, 0.04),
      fill_quaternary: rgba(0, 0, 0, 0.02),

      blue: palette([
        0xe6f4ff, 0xbae0ff, 0x91caff, 0x69b1ff, 0x4096ff, 0x1677ff, 0x0958d9, 0x003eb3, 0x002c8c, 0x001d66,
      ]),
      green: palette([
        0xf6ffed, 0xd9f7be, 0xb7eb8f, 0x95de63, 0x73d13d, 0x52c41a, 0x389e0d, 0x23780b, 0x135208, 0x092b06,
      ]),
      gold: palette([
        0xfffbe6, 0xfff1b8, 0xffe58f, 0xffd666, 0xffc53d, 0xfaad14, 0xd48806, 0xad6800, 0x874d00, 0x613400,
      ]),
      red: palette([
        0xfff1f0, 0xffccc7, 0xffa39e, 0xff7875, 0xff4d4f, 0xf5222d, 0xcf1322, 0xa8071a, 0x820014, 0x5c0011,
      ]),
      purple: palette([
        0xf9f0ff, 0xefdbff, 0xd3adf7, 0xb37ff0, 0x9254e8, 0x722ed1, 0x531dab, 0x391085, 0x22075e, 0x120342,
      ]),
      cyan: palette([
        0xe6fffb, 0xb5f5ec, 0x87e8de, 0x5cd9cf, 0x36cfcf, 0x13c2c2, 0x08979c, 0x006d75, 0x00474f, 0x002329,
      ]),
      magenta: palette([
        0xfff0f6, 0xffd6e7, 0xffadd2, 0xff85c0, 0xf759ab, 0xeb2f96, 0xc41d7f, 0x9e1068, 0x780652, 0x52033d,
      ]),
      orange: palette([
        0xfff7e6, 0xffe7ba, 0xffd591, 0xffc069, 0xffa940, 0xfa8c16, 0xd46b08, 0xad4e00, 0x873800, 0x612500,
      ]),
      geekblue: palette([
        0xf0f5ff, 0xd6e4ff, 0xadc8ff, 0x85a5ff, 0x597ef7, 0x2f54eb, 0x1d39c4, 0x10239e, 0x061178, 0x030852,
      ]),
      lime: palette([
        0xfcffe6, 0xf4ffb8, 0xeaff8f, 0xd3f261, 0xbae637, 0xa0d911, 0x7cb305, 0x5b8c00, 0x3f6600, 0x254000,
      ]),
      volcano: palette([
        0xfff2e8, 0xffd8bf, 0xffbb96, 0xff9c6e, 0xfa7945, 0xfa541c, 0xd4380d, 0xad2102, 0x871400, 0x610b00,
      ]),

      font_size: 14.0,
      font_size_sm: 12.0,
      font_size_lg: 16.0,
      font_size_xl: 20.0,
      font_size_heading_5: 16.0,
      font_size_heading_4: 20.0,
      font_size_heading_3: 24.0,
      font_size_heading_2: 30.0,
      font_size_heading_1: 38.0,
      line_height: 22.0,
      font_weight_strong: 600.0,

      radius: 6.0,
      radius_sm: 4.0,
      radius_lg: 8.0,
      radius_xl: 12.0,
      radius_circle: 100.0,

      control_height_xs: 16.0,
      control_height_sm: 24.0,
      control_height: 32.0,
      control_height_lg: 40.0,

      padding_xxs: 4.0,
      padding_xs: 8.0,
      padding_sm: 12.0,
      padding_base: 16.0,
      padding_md: 20.0,
      padding_lg: 24.0,
      padding_xl: 32.0,
      margin_xs: 8.0,
      margin_sm: 12.0,
      margin_base: 16.0,
      margin_md: 20.0,
      margin_lg: 24.0,
      margin_xl: 32.0,
      margin_xxl: 48.0,

      shadow: Shadow {
        color: rgba(0, 0, 0, 0.06),
        offset: Vector::new(0.0, 1.0),
        blur_radius: 2.0,
      },
      shadow_elevated: Shadow {
        color: rgba(0, 0, 0, 0.12),
        offset: Vector::new(0.0, 6.0),
        blur_radius: 16.0,
      },
      shadow_card: Shadow {
        color: rgba(0, 0, 0, 0.12),
        offset: Vector::new(0.0, 3.0),
        blur_radius: 6.0,
      },
      focus_ring: rgba(0x05, 0x91, 0xff, 0.10),

      motion_duration_fast: 0.1,
      motion_duration_mid: 0.2,
      motion_duration_slow: 0.3,
    }
  }

  /// Ant Design 5 dark algorithm.
  pub fn dark() -> Self {
    let mut t = Self::light();
    t.appearance = Appearance::Dark;

    // Dark algorithm primary map (5.29.3): base #1668dc, hover #3c89e8,
    // active #1554ad.
    t.color_primary = rgb(0x16, 0x68, 0xdc);
    t.color_primary_hover = rgb(0x3c, 0x89, 0xe8);
    t.color_primary_active = rgb(0x15, 0x54, 0xad);
    t.color_primary_bg = rgb(0x11, 0x1a, 0x2c);
    t.color_primary_bg_hover = rgb(0x11, 0x25, 0x45);
    t.color_primary_border = rgb(0x15, 0x32, 0x5b);
    t.color_primary_border_hover = rgb(0x15, 0x41, 0x7e);

    t.color_success = rgb(0x49, 0xaa, 0x19);
    t.color_success_hover = rgb(0x6b, 0xe3, 0x39);
    t.color_success_active = rgb(0x3c, 0x86, 0x18);
    t.color_success_bg = rgb(0x16, 0x23, 0x12);
    t.color_success_border = rgb(0x27, 0x49, 0x16);
    t.color_success_border_hover = rgb(0x30, 0x63, 0x17);

    t.color_warning = rgb(0xd8, 0x96, 0x14);
    t.color_warning_hover = rgb(0xe8, 0xb3, 0x39);
    t.color_warning_active = rgb(0xaa, 0x77, 0x14);
    t.color_warning_bg = rgb(0x2b, 0x21, 0x11);
    t.color_warning_border = rgb(0x59, 0x42, 0x14);
    t.color_warning_border_hover = rgb(0x7c, 0x59, 0x14);

    t.color_error = rgb(0xdc, 0x44, 0x46);
    t.color_error_hover = rgb(0xe8, 0x6e, 0x6b);
    t.color_error_active = rgb(0xad, 0x39, 0x3a);
    t.color_error_bg = rgb(0x2c, 0x16, 0x18);
    t.color_error_border = rgb(0x5b, 0x25, 0x26);
    t.color_error_border_hover = rgb(0x7e, 0x2e, 0x2f);

    t.color_info = t.color_primary;
    t.color_info_bg = t.color_primary_bg;

    t.text = rgba(255, 255, 255, 0.85);
    t.text_secondary = rgba(255, 255, 255, 0.65);
    t.text_tertiary = rgba(255, 255, 255, 0.45);
    t.text_quaternary = rgba(255, 255, 255, 0.25);

    t.border = rgb(0x42, 0x42, 0x42);
    t.border_secondary = rgb(0x30, 0x30, 0x30);

    t.bg_layout = rgb(0x00, 0x00, 0x00);
    t.bg_container = rgb(0x14, 0x14, 0x14);
    t.bg_elevated = rgb(0x1f, 0x1f, 0x1f);
    // Dark `colorBgSpotlight` is the opaque `#424242` surface.
    t.bg_spotlight = rgb(0x42, 0x42, 0x42);
    // The mask token is NOT remapped by the dark algorithm.
    t.mask = rgba(0, 0, 0, 0.45);

    t.fill = rgba(255, 255, 255, 0.18);
    t.fill_secondary = rgba(255, 255, 255, 0.12);
    t.fill_tertiary = rgba(255, 255, 255, 0.08);
    t.fill_quaternary = rgba(255, 255, 255, 0.04);

    t.shadow = Shadow {
      color: rgba(0, 0, 0, 0.32),
      offset: Vector::new(0.0, 1.0),
      blur_radius: 2.0,
    };
    t.shadow_elevated = Shadow {
      color: rgba(0, 0, 0, 0.48),
      offset: Vector::new(0.0, 6.0),
      blur_radius: 16.0,
    };
    t.shadow_card = Shadow {
      color: rgba(0, 0, 0, 0.4),
      offset: Vector::new(0.0, 3.0),
      blur_radius: 6.0,
    };
    t.focus_ring = rgba(0x3c, 0x89, 0xe8, 0.2);

    t
  }

  /// Returns the theme for an appearance.
  pub fn for_appearance(appearance: Appearance) -> Self {
    match appearance {
      Appearance::Light => Self::light(),
      Appearance::Dark => Self::dark(),
    }
  }
}

impl Default for AntTheme {
  fn default() -> Self {
    Self::light()
  }
}

/// Status color family used by alerts, tags, badges and result pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusKind {
  Success,
  Info,
  Warning,
  Error,
}

impl AntTheme {
  /// Solid status color for a [`StatusKind`].
  pub fn status(&self, kind: StatusKind) -> Color {
    match kind {
      StatusKind::Success => self.color_success,
      StatusKind::Info => self.color_info,
      StatusKind::Warning => self.color_warning,
      StatusKind::Error => self.color_error,
    }
  }

  /// Hover variant of a status color.
  pub fn status_hover(&self, kind: StatusKind) -> Color {
    match kind {
      StatusKind::Success => self.color_success_hover,
      StatusKind::Info => self.color_primary_hover,
      StatusKind::Warning => self.color_warning_hover,
      StatusKind::Error => self.color_error_hover,
    }
  }

  /// Active/pressed variant of a status color.
  pub fn status_active(&self, kind: StatusKind) -> Color {
    match kind {
      StatusKind::Success => self.color_success_active,
      StatusKind::Info => self.color_primary_active,
      StatusKind::Warning => self.color_warning_active,
      StatusKind::Error => self.color_error_active,
    }
  }

  /// Weak background wash for a status.
  pub fn status_bg(&self, kind: StatusKind) -> Color {
    match kind {
      StatusKind::Success => self.color_success_bg,
      StatusKind::Info => self.color_info_bg,
      StatusKind::Warning => self.color_warning_bg,
      StatusKind::Error => self.color_error_bg,
    }
  }

  /// Weak border for a status.
  pub fn status_border(&self, kind: StatusKind) -> Color {
    match kind {
      StatusKind::Success => self.color_success_border,
      StatusKind::Info => self.color_primary_border,
      StatusKind::Warning => self.color_warning_border,
      StatusKind::Error => self.color_error_border,
    }
  }
}

fn rgb(hex_r: u8, g: u8, b: u8) -> Color {
  Color::from_rgb8(hex_r, g, b)
}

fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color {
  Color::from_rgba8(r, g, b, a)
}

fn palette(values: [u32; 10]) -> [Color; 10] {
  let mut out = [Color::BLACK; 10];
  let mut i = 0;
  while i < 10 {
    let v = values[i];
    out[i] = Color::from_rgb8(((v >> 16) & 0xff) as u8, ((v >> 8) & 0xff) as u8, (v & 0xff) as u8);
    i += 1;
  }
  out
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn light_primary_matches_antd_v5() {
    let t = AntTheme::light();
    assert_eq!(t.color_primary, Color::from_rgb8(0x16, 0x77, 0xff));
    assert_eq!(t.color_primary_hover, Color::from_rgb8(0x40, 0x96, 0xff));
    assert_eq!(t.color_primary_active, Color::from_rgb8(0x09, 0x58, 0xd9));
  }

  #[test]
  fn control_heights_follow_antd_scale() {
    let t = AntTheme::light();
    assert_eq!(t.control_height_xs, 16.0);
    assert_eq!(t.control_height_sm, 24.0);
    assert_eq!(t.control_height, 32.0);
    assert_eq!(t.control_height_lg, 40.0);
    assert_eq!(t.radius, 6.0);
    assert_eq!(t.font_size, 14.0);
  }

  #[test]
  fn spacing_keeps_base_and_md_distinct() {
    let t = AntTheme::light();
    assert_eq!(t.padding_base, 16.0);
    assert_eq!(t.padding_md, 20.0);
    assert_eq!(t.padding_lg, 24.0);
    assert_eq!(t.margin_md, 20.0);
  }

  #[test]
  fn dark_algorithm_matches_5_29_3() {
    let d = AntTheme::dark();
    assert_eq!(d.color_primary, Color::from_rgb8(0x16, 0x68, 0xdc));
    assert_eq!(d.color_primary_hover, Color::from_rgb8(0x3c, 0x89, 0xe8));
    assert_eq!(d.color_primary_active, Color::from_rgb8(0x15, 0x54, 0xad));
    assert_eq!(d.color_error, Color::from_rgb8(0xdc, 0x44, 0x46));
    assert_eq!(d.bg_elevated, Color::from_rgb8(0x1f, 0x1f, 0x1f));
    // Mask is not remapped by the dark algorithm.
    assert_eq!(d.mask, Color::from_rgba8(0, 0, 0, 0.45));
  }

  #[test]
  fn dark_theme_keeps_metrics_and_swaps_surfaces() {
    let light = AntTheme::light();
    let dark = AntTheme::dark();
    assert_eq!(dark.appearance, Appearance::Dark);
    assert_eq!(dark.control_height, light.control_height);
    assert_eq!(dark.radius, light.radius);
    assert_ne!(dark.bg_container, light.bg_container);
    assert_ne!(dark.text, light.text);
    assert_eq!(dark.bg_layout, Color::BLACK);
  }

  #[test]
  fn palettes_have_ten_steps() {
    let t = AntTheme::light();
    for step in t.blue {
      assert!(step.r >= 0.0 && step.r <= 1.0);
    }
    assert_eq!(t.blue[5], t.color_primary);
  }

  #[test]
  fn preset_palette_steps_match_antd_5_29_3() {
    let t = AntTheme::light();
    assert_eq!(t.purple[5], Color::from_rgb8(0x72, 0x2e, 0xd1));
    assert_eq!(t.geekblue[4], Color::from_rgb8(0x59, 0x7e, 0xf7));
    assert_eq!(t.lime[1], Color::from_rgb8(0xf4, 0xff, 0xb8));
    assert_eq!(t.lime[6], Color::from_rgb8(0x7c, 0xb3, 0x05));
    assert_eq!(t.volcano[5], Color::from_rgb8(0xfa, 0x54, 0x1c));
    assert_eq!(t.volcano[7], Color::from_rgb8(0xad, 0x21, 0x02));
    assert_eq!(t.red[0], Color::from_rgb8(0xff, 0xf1, 0xf0));
  }
}
