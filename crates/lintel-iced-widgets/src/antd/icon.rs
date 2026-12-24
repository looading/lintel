//! A small, dependency-free icon set drawn in the Ant Design *Outlined*
//! language: 24×24 grid, 2px round strokes. The geometry here is authored for
//! this crate (not copied from `@ant-design/icons-svg`), so the license stays
//! clean. Every icon is rendered through [`iced::widget::svg`] and tinted with
//! the active token color.

use once_cell::sync::Lazy;

use lintel_lib_iced::{Color, Element, Length};

use crate::svg::{Handle, Style as SvgStyle, Svg};

/// Icon identifiers used across the Ant-style components.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Icon {
  Close,
  Check,
  CheckCircle,
  CloseCircle,
  InfoCircle,
  Warning,
  ExclamationCircle,
  QuestionCircle,
  Plus,
  Minus,
  Search,
  ChevronDown,
  ChevronUp,
  ChevronRight,
  ChevronLeft,
  CaretDown,
  CaretUp,
  DoubleRight,
  DoubleLeft,
  ArrowUp,
  ArrowDown,
  ArrowLeft,
  ArrowRight,
  Loading,
  Eye,
  EyeInvisible,
  Lock,
  User,
  Bell,
  Home,
  Setting,
  Menu,
  More,
  Edit,
  Delete,
  Folder,
  File,
  Download,
  Upload,
  Refresh,
  Star,
  Calendar,
  Clock,
  Filter,
  Link,
  Copy,
  Inbox,
  Smile,
}

macro_rules! icon_handles {
  ( $( $variant:ident => $svg:expr ),* $(,)? ) => {
    $(
      static $variant: Lazy<Handle> = Lazy::new(|| Handle::from_memory($svg.as_bytes()));
    )*

    fn handle(icon: Icon) -> Handle {
      match icon {
        $( Icon::$variant => $variant.clone(), )*
      }
    }
  };
}

// Each body is inner SVG markup; the wrapper supplies the shared attributes.
macro_rules! icon_svg {
  ($body:expr) => {
    concat!(
      r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">"#,
      $body,
      r#"</svg>"#
    )
  };
}

icon_handles! {
  Close => icon_svg!(r#"<line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/>"#),
  Check => icon_svg!(r#"<polyline points="20 6 9 17 4 12"/>"#),
  CheckCircle => icon_svg!(r#"<path d="M22 11.08V12a10 10 0 1 1-5.93-9.14"/><polyline points="22 4 12 14.01 9 11.01"/>"#),
  CloseCircle => icon_svg!(r#"<circle cx="12" cy="12" r="10"/><line x1="15" y1="9" x2="9" y2="15"/><line x1="9" y1="9" x2="15" y2="15"/>"#),
  InfoCircle => icon_svg!(r#"<circle cx="12" cy="12" r="10"/><line x1="12" y1="16" x2="12" y2="12"/><line x1="12" y1="8" x2="12.01" y2="8"/>"#),
  Warning => icon_svg!(r#"<path d="M10.29 3.86 1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z"/><line x1="12" y1="9" x2="12" y2="13"/><line x1="12" y1="17" x2="12.01" y2="17"/>"#),
  ExclamationCircle => icon_svg!(r#"<circle cx="12" cy="12" r="10"/><line x1="12" y1="8" x2="12" y2="12"/><line x1="12" y1="16" x2="12.01" y2="16"/>"#),
  QuestionCircle => icon_svg!(r#"<circle cx="12" cy="12" r="10"/><path d="M9.09 9a3 3 0 0 1 5.83 1c0 2-3 3-3 3"/><line x1="12" y1="17" x2="12.01" y2="17"/>"#),
  Plus => icon_svg!(r#"<line x1="12" y1="5" x2="12" y2="19"/><line x1="5" y1="12" x2="19" y2="12"/>"#),
  Minus => icon_svg!(r#"<line x1="5" y1="12" x2="19" y2="12"/>"#),
  Search => icon_svg!(r#"<circle cx="11" cy="11" r="8"/><line x1="21" y1="21" x2="16.65" y2="16.65"/>"#),
  ChevronDown => icon_svg!(r#"<polyline points="6 9 12 15 18 9"/>"#),
  ChevronUp => icon_svg!(r#"<polyline points="18 15 12 9 6 15"/>"#),
  ChevronRight => icon_svg!(r#"<polyline points="9 18 15 12 9 6"/>"#),
  ChevronLeft => icon_svg!(r#"<polyline points="15 18 9 12 15 6"/>"#),
  CaretDown => icon_svg!(r#"<path d="M6 9l6 6 6-6z" fill="currentColor" stroke="none"/>"#),
  CaretUp => icon_svg!(r#"<path d="M6 15l6-6 6 6z" fill="currentColor" stroke="none"/>"#),
  DoubleRight => icon_svg!(r#"<polyline points="11 17 16 12 11 7"/><polyline points="6 17 11 12 6 7"/>"#),
  DoubleLeft => icon_svg!(r#"<polyline points="13 17 8 12 13 7"/><polyline points="18 17 13 12 18 7"/>"#),
  ArrowUp => icon_svg!(r#"<line x1="12" y1="19" x2="12" y2="5"/><polyline points="5 12 12 5 19 12"/>"#),
  ArrowDown => icon_svg!(r#"<line x1="12" y1="5" x2="12" y2="19"/><polyline points="19 12 12 19 5 12"/>"#),
  ArrowLeft => icon_svg!(r#"<line x1="19" y1="12" x2="5" y2="12"/><polyline points="12 19 5 12 12 5"/>"#),
  ArrowRight => icon_svg!(r#"<line x1="5" y1="12" x2="19" y2="12"/><polyline points="12 5 19 12 12 19"/>"#),
  Loading => icon_svg!(r#"<path d="M21 12a9 9 0 1 1-6.219-8.56" />"#),
  Eye => icon_svg!(r#"<path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"/><circle cx="12" cy="12" r="3"/>"#),
  EyeInvisible => icon_svg!(r#"<path d="M17.94 17.94A10.07 10.07 0 0 1 12 20c-7 0-11-8-11-8a18.45 18.45 0 0 1 5.06-5.94M9.9 4.24A9.12 9.12 0 0 1 12 4c7 0 11 8 11 8a18.5 18.5 0 0 1-2.16 3.19m-6.72-1.07a3 3 0 1 1-4.24-4.24"/><line x1="1" y1="1" x2="23" y2="23"/>"#),
  Lock => icon_svg!(r#"<rect x="3" y="11" width="18" height="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/>"#),
  User => icon_svg!(r#"<path d="M20 21v-2a4 4 0 0 0-4-4H8a4 4 0 0 0-4 4v2"/><circle cx="12" cy="7" r="4"/>"#),
  Bell => icon_svg!(r#"<path d="M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9"/><path d="M13.73 21a2 2 0 0 1-3.46 0"/>"#),
  Home => icon_svg!(r#"<path d="M3 9l9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><polyline points="9 22 9 12 15 12 15 22"/>"#),
  Setting => icon_svg!(r#"<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/>"#),
  Menu => icon_svg!(r#"<line x1="3" y1="12" x2="21" y2="12"/><line x1="3" y1="6" x2="21" y2="6"/><line x1="3" y1="18" x2="21" y2="18"/>"#),
  More => icon_svg!(r#"<circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/><circle cx="5" cy="12" r="1"/>"#),
  Edit => icon_svg!(r#"<path d="M11 4H4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7"/><path d="M18.5 2.5a2.12 2.12 0 0 1 3 3L12 15l-4 1 1-4 9.5-9.5z"/>"#),
  Delete => icon_svg!(r#"<polyline points="3 6 5 6 21 6"/><path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/><line x1="10" y1="11" x2="10" y2="17"/><line x1="14" y1="11" x2="14" y2="17"/>"#),
  Folder => icon_svg!(r#"<path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/>"#),
  File => icon_svg!(r#"<path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/>"#),
  Download => icon_svg!(r#"<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/>"#),
  Upload => icon_svg!(r#"<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="17 8 12 3 7 8"/><line x1="12" y1="3" x2="12" y2="15"/>"#),
  Refresh => icon_svg!(r#"<polyline points="23 4 23 10 17 10"/><polyline points="1 20 1 14 7 14"/><path d="M3.51 9a9 9 0 0 1 14.85-3.36L23 10M1 14l4.64 4.36A9 9 0 0 0 20.49 15"/>"#),
  Star => icon_svg!(r#"<polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/>"#),
  Calendar => icon_svg!(r#"<rect x="3" y="4" width="18" height="18" rx="2" ry="2"/><line x1="16" y1="2" x2="16" y2="6"/><line x1="8" y1="2" x2="8" y2="6"/><line x1="3" y1="10" x2="21" y2="10"/>"#),
  Clock => icon_svg!(r#"<circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/>"#),
  Filter => icon_svg!(r#"<polygon points="22 3 2 3 10 12.46 10 19 14 21 14 12.46 22 3"/>"#),
  Link => icon_svg!(r#"<path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/>"#),
  Copy => icon_svg!(r#"<rect x="9" y="9" width="13" height="13" rx="2" ry="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/>"#),
  Inbox => icon_svg!(r#"<polyline points="22 12 16 12 14 15 10 15 8 12 2 12"/><path d="M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z"/>"#),
  Smile => icon_svg!(r#"<circle cx="12" cy="12" r="10"/><path d="M8 14s1.5 2 4 2 4-2 4-2"/><line x1="9" y1="9" x2="9.01" y2="9"/><line x1="15" y1="9" x2="15.01" y2="9"/>"#),
}

/// Render an [`Icon`] at `size` pixels, tinted with `color`.
pub fn icon(icon: Icon, size: f32, color: Color) -> Svg<'static> {
  Svg::new(handle(icon))
    .width(size)
    .height(size)
    .style(move |_, _| SvgStyle { color: Some(color) })
}

/// Render an icon that inherits the surrounding text color (e.g. inside a
/// [`button`](crate::antd::button::Button) so hover/press states recolor it).
pub fn icon_inherit(icon: Icon, size: f32) -> Svg<'static> {
  Svg::new(handle(icon))
    .width(size)
    .height(size)
    .style(|_, _| SvgStyle::default())
    .inherit_text_color(true)
}

/// Render an icon that fills its parent length (useful inside fixed-size boxes).
pub fn icon_fit(icon: Icon, color: Color) -> Svg<'static> {
  Svg::new(handle(icon))
    .width(Length::Fill)
    .height(Length::Fill)
    .style(move |_, _| SvgStyle { color: Some(color) })
}

/// Convenience wrapper returning an [`Element`].
pub fn icon_element<'a, Message: 'a>(kind: Icon, size: f32, color: Color) -> Element<'a, Message> {
  icon(kind, size, color).into()
}
