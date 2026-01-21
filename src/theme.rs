use iced::theme::{self, Theme};
use iced::Color;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

#[derive(Clone, Copy)]
pub struct ColorScheme {
    // Primary colors
    pub cosmic_blue: Color,
    pub cosmic_purple: Color,
    pub cosmic_accent: Color,
    pub cosmic_accent_dark: Color,

    // Background colors
    pub bg_primary: Color,
    pub bg_secondary: Color,
    pub bg_tertiary: Color,
    pub bg_hover: Color,

    // Surface colors
    pub surface: Color,
    pub surface_hover: Color,
    pub surface_active: Color,
    pub surface_elevated: Color,

    // Text colors
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_disabled: Color,

    // Status colors
    pub success: Color,
    pub warning: Color,
    pub error: Color,
    pub info: Color,

    // Border colors
    pub border: Color,
    pub border_light: Color,
    pub border_focus: Color,
}

impl ColorScheme {
    pub fn dark() -> Self {
        Self {
            cosmic_blue: Color::from_rgb(0.25, 0.55, 0.95),
            cosmic_purple: Color::from_rgb(0.6, 0.35, 0.95),
            cosmic_accent: Color::from_rgb(0.45, 0.65, 1.0),
            cosmic_accent_dark: Color::from_rgb(0.35, 0.55, 0.9),
            bg_primary: Color::from_rgb(0.09, 0.09, 0.10),
            bg_secondary: Color::from_rgb(0.13, 0.13, 0.15),
            bg_tertiary: Color::from_rgb(0.17, 0.17, 0.19),
            bg_hover: Color::from_rgb(0.20, 0.20, 0.22),
            surface: Color::from_rgb(0.12, 0.12, 0.14),
            surface_hover: Color::from_rgb(0.16, 0.16, 0.18),
            surface_active: Color::from_rgb(0.20, 0.20, 0.22),
            surface_elevated: Color::from_rgb(0.14, 0.14, 0.16),
            text_primary: Color::from_rgb(0.95, 0.95, 0.97),
            text_secondary: Color::from_rgb(0.7, 0.7, 0.75),
            text_disabled: Color::from_rgb(0.5, 0.5, 0.55),
            success: Color::from_rgb(0.2, 0.8, 0.4),
            warning: Color::from_rgb(1.0, 0.7, 0.2),
            error: Color::from_rgb(0.95, 0.3, 0.3),
            info: Color::from_rgb(0.3, 0.6, 0.95),
            border: Color::from_rgb(0.25, 0.25, 0.30),
            border_light: Color::from_rgb(0.20, 0.20, 0.25),
            border_focus: Color::from_rgb(0.45, 0.65, 1.0),
        }
    }

    pub fn light() -> Self {
        Self {
            cosmic_blue: Color::from_rgb(0.2, 0.5, 0.9),
            cosmic_purple: Color::from_rgb(0.55, 0.3, 0.9),
            cosmic_accent: Color::from_rgb(0.4, 0.6, 1.0),
            cosmic_accent_dark: Color::from_rgb(0.3, 0.5, 0.85),
            bg_primary: Color::from_rgb(0.98, 0.98, 0.99),
            bg_secondary: Color::from_rgb(0.95, 0.95, 0.97),
            bg_tertiary: Color::from_rgb(0.92, 0.92, 0.94),
            bg_hover: Color::from_rgb(0.90, 0.90, 0.92),
            surface: Color::from_rgb(1.0, 1.0, 1.0),
            surface_hover: Color::from_rgb(0.98, 0.98, 1.0),
            surface_active: Color::from_rgb(0.96, 0.96, 0.98),
            surface_elevated: Color::from_rgb(1.0, 1.0, 1.0),
            text_primary: Color::from_rgb(0.1, 0.1, 0.12),
            text_secondary: Color::from_rgb(0.35, 0.35, 0.4),
            text_disabled: Color::from_rgb(0.6, 0.6, 0.65),
            success: Color::from_rgb(0.15, 0.75, 0.35),
            warning: Color::from_rgb(0.95, 0.65, 0.15),
            error: Color::from_rgb(0.9, 0.25, 0.25),
            info: Color::from_rgb(0.25, 0.55, 0.9),
            border: Color::from_rgb(0.85, 0.85, 0.9),
            border_light: Color::from_rgb(0.9, 0.9, 0.95),
            border_focus: Color::from_rgb(0.4, 0.6, 1.0),
        }
    }
}

pub fn get_colors(mode: ThemeMode) -> ColorScheme {
    match mode {
        ThemeMode::Dark => ColorScheme::dark(),
        ThemeMode::Light => ColorScheme::light(),
    }
}

pub fn cosmic_theme(mode: ThemeMode) -> Theme {
    let colors = get_colors(mode);
    Theme::custom(
        "Cosmic".to_string(),
        theme::Palette {
            background: colors.bg_primary,
            text: colors.text_primary,
            primary: colors.cosmic_accent,
            success: colors.success,
            danger: colors.error,
        },
    )
}

// ============== Container Styles ==============

pub struct CardStyle {
    pub mode: ThemeMode,
}

impl iced::widget::container::StyleSheet for CardStyle {
    type Style = iced::Theme;

    fn appearance(&self, _style: &Self::Style) -> iced::widget::container::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::container::Appearance {
            text_color: Some(colors.text_primary),
            background: Some(iced::Background::Color(colors.surface_elevated)),
            border: iced::Border {
                color: colors.border_light,
                width: 1.0,
                radius: 12.0.into(),
            },
            shadow: iced::Shadow {
                color: if self.mode == ThemeMode::Dark {
                    Color::from_rgba(0.0, 0.0, 0.0, 0.15)
                } else {
                    Color::from_rgba(0.0, 0.0, 0.0, 0.08)
                },
                offset: iced::Vector::new(0.0, 2.0),
                blur_radius: 8.0,
            },
        }
    }
}

pub struct HeaderStyle {
    pub mode: ThemeMode,
}

impl iced::widget::container::StyleSheet for HeaderStyle {
    type Style = iced::Theme;

    fn appearance(&self, _style: &Self::Style) -> iced::widget::container::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::container::Appearance {
            text_color: None,
            background: Some(iced::Background::Color(colors.surface_elevated)),
            border: iced::Border {
                color: colors.border_light,
                width: 1.0,
                radius: 12.0.into(),
            },
            shadow: iced::Shadow {
                color: if self.mode == ThemeMode::Dark {
                    Color::from_rgba(0.0, 0.0, 0.0, 0.15)
                } else {
                    Color::from_rgba(0.0, 0.0, 0.0, 0.08)
                },
                offset: iced::Vector::new(0.0, 2.0),
                blur_radius: 8.0,
            },
        }
    }
}

pub struct ItemStyle {
    pub mode: ThemeMode,
}

impl iced::widget::container::StyleSheet for ItemStyle {
    type Style = iced::Theme;

    fn appearance(&self, _style: &Self::Style) -> iced::widget::container::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::container::Appearance {
            text_color: Some(colors.text_secondary),
            background: Some(iced::Background::Color(colors.bg_secondary)),
            border: iced::Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 6.0.into(),
            },
            shadow: Default::default(),
        }
    }
}

// ============== Button Styles ==============

pub struct PrimaryButtonStyle {
    pub mode: ThemeMode,
}

impl iced::widget::button::StyleSheet for PrimaryButtonStyle {
    type Style = iced::Theme;

    fn active(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(colors.cosmic_accent)),
            border: iced::Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 8.0.into(),
            },
            text_color: Color::WHITE,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn hovered(&self, style: &Self::Style) -> iced::widget::button::Appearance {
        let mut appearance = self.active(style);
        let colors = get_colors(self.mode);
        appearance.background = Some(iced::Background::Color(colors.cosmic_blue));
        appearance
    }

    fn pressed(&self, style: &Self::Style) -> iced::widget::button::Appearance {
        let mut appearance = self.active(style);
        let colors = get_colors(self.mode);
        appearance.background = Some(iced::Background::Color(colors.cosmic_accent_dark));
        appearance
    }

    fn disabled(&self, style: &Self::Style) -> iced::widget::button::Appearance {
        let mut appearance = self.active(style);
        let colors = get_colors(self.mode);
        appearance.background = Some(iced::Background::Color(colors.bg_tertiary));
        appearance.text_color = colors.text_disabled;
        appearance
    }
}

pub struct SecondaryButtonStyle {
    pub mode: ThemeMode,
}

impl iced::widget::button::StyleSheet for SecondaryButtonStyle {
    type Style = iced::Theme;

    fn active(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(colors.surface)),
            border: iced::Border {
                color: colors.border,
                width: 1.0,
                radius: 8.0.into(),
            },
            text_color: colors.text_primary,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn hovered(&self, style: &Self::Style) -> iced::widget::button::Appearance {
        let mut appearance = self.active(style);
        let colors = get_colors(self.mode);
        appearance.background = Some(iced::Background::Color(colors.surface_hover));
        appearance.border.color = colors.cosmic_accent;
        appearance
    }

    fn pressed(&self, style: &Self::Style) -> iced::widget::button::Appearance {
        let mut appearance = self.active(style);
        let colors = get_colors(self.mode);
        appearance.background = Some(iced::Background::Color(colors.surface_active));
        appearance
    }

    fn disabled(&self, style: &Self::Style) -> iced::widget::button::Appearance {
        let mut appearance = self.active(style);
        let colors = get_colors(self.mode);
        appearance.background = Some(iced::Background::Color(colors.bg_tertiary));
        appearance.text_color = colors.text_disabled;
        appearance.border.color = colors.border;
        appearance
    }
}

pub struct DangerButtonStyle {
    pub mode: ThemeMode,
}

impl iced::widget::button::StyleSheet for DangerButtonStyle {
    type Style = iced::Theme;

    fn active(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(colors.surface)),
            border: iced::Border {
                color: colors.border,
                width: 1.0,
                radius: 8.0.into(),
            },
            text_color: colors.text_secondary,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn hovered(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        let error_color = if self.mode == ThemeMode::Dark {
            Color::from_rgba(0.85, 0.2, 0.2, 1.0)
        } else {
            Color::from_rgba(0.9, 0.2, 0.2, 1.0)
        };
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(error_color)),
            border: iced::Border {
                color: error_color,
                width: 1.0,
                radius: 8.0.into(),
            },
            text_color: Color::WHITE,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn pressed(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        let error_color = if self.mode == ThemeMode::Dark {
            Color::from_rgba(0.95, 0.15, 0.15, 1.0)
        } else {
            Color::from_rgba(0.85, 0.15, 0.15, 1.0)
        };
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(error_color)),
            border: iced::Border {
                color: error_color,
                width: 1.0,
                radius: 8.0.into(),
            },
            text_color: Color::WHITE,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn disabled(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(colors.bg_tertiary)),
            border: iced::Border {
                color: colors.border,
                width: 1.0,
                radius: 8.0.into(),
            },
            text_color: colors.text_disabled,
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }
}

pub struct TransparentButtonStyle {
    pub mode: ThemeMode,
    pub is_selected: bool,
}

impl iced::widget::button::StyleSheet for TransparentButtonStyle {
    type Style = iced::Theme;

    fn active(&self, _style: &Self::Style) -> iced::widget::button::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::button::Appearance {
            background: Some(iced::Background::Color(Color::TRANSPARENT)),
            border: iced::Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 0.0.into(),
            },
            text_color: if self.is_selected {
                colors.cosmic_accent
            } else {
                colors.text_primary
            },
            shadow: Default::default(),
            shadow_offset: iced::Vector::new(0.0, 0.0),
        }
    }

    fn hovered(&self, style: &Self::Style) -> iced::widget::button::Appearance {
        self.active(style)
    }

    fn pressed(&self, style: &Self::Style) -> iced::widget::button::Appearance {
        self.active(style)
    }

    fn disabled(&self, style: &Self::Style) -> iced::widget::button::Appearance {
        let mut appearance = self.active(style);
        let colors = get_colors(self.mode);
        appearance.text_color = colors.text_disabled;
        appearance
    }
}

// ============== Input Styles ==============

pub struct TextInputStyle {
    pub mode: ThemeMode,
}

impl iced::widget::text_input::StyleSheet for TextInputStyle {
    type Style = iced::Theme;

    fn active(&self, _style: &Self::Style) -> iced::widget::text_input::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::text_input::Appearance {
            background: iced::Background::Color(colors.bg_secondary),
            border: iced::Border {
                color: colors.border,
                width: 1.0,
                radius: 8.0.into(),
            },
            icon_color: colors.text_secondary,
        }
    }

    fn focused(&self, _style: &Self::Style) -> iced::widget::text_input::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::text_input::Appearance {
            background: iced::Background::Color(colors.bg_secondary),
            border: iced::Border {
                color: colors.border_focus,
                width: 2.0,
                radius: 8.0.into(),
            },
            icon_color: colors.cosmic_accent,
        }
    }

    fn placeholder_color(&self, _style: &Self::Style) -> Color {
        let colors = get_colors(self.mode);
        colors.text_disabled
    }

    fn value_color(&self, _style: &Self::Style) -> Color {
        let colors = get_colors(self.mode);
        colors.text_primary
    }

    fn selection_color(&self, _style: &Self::Style) -> Color {
        Color::from_rgba(0.4, 0.6, 1.0, 0.3)
    }

    fn disabled(&self, style: &Self::Style) -> iced::widget::text_input::Appearance {
        let mut appearance = self.active(style);
        let colors = get_colors(self.mode);
        appearance.background = iced::Background::Color(colors.bg_tertiary);
        appearance
    }

    fn disabled_color(&self, _style: &Self::Style) -> Color {
        let colors = get_colors(self.mode);
        colors.text_disabled
    }
}

// ============== Toggle/Checkbox Styles ==============

pub struct ToggleStyle {
    pub mode: ThemeMode,
}

impl iced::widget::checkbox::StyleSheet for ToggleStyle {
    type Style = iced::Theme;

    fn active(&self, _style: &Self::Style, is_checked: bool) -> iced::widget::checkbox::Appearance {
        let colors = get_colors(self.mode);
        iced::widget::checkbox::Appearance {
            background: if is_checked {
                iced::Background::Color(colors.cosmic_accent)
            } else {
                iced::Background::Color(colors.bg_tertiary)
            },
            icon_color: Color::WHITE,
            border: iced::Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 12.0.into(),
            },
            text_color: Some(colors.text_primary),
        }
    }

    fn hovered(&self, style: &Self::Style, is_checked: bool) -> iced::widget::checkbox::Appearance {
        let mut appearance = self.active(style, is_checked);
        let colors = get_colors(self.mode);
        if is_checked {
            appearance.background = iced::Background::Color(colors.cosmic_blue);
        } else {
            appearance.background = iced::Background::Color(colors.bg_hover);
        }
        appearance
    }
}

// ============== Tab Styles ==============

pub struct TabStyle {
    pub mode: ThemeMode,
}

impl iced_aw::style::tab_bar::StyleSheet for TabStyle {
    type Style = iced::Theme;

    fn active(&self, _style: &Self::Style, is_active: bool) -> iced_aw::style::tab_bar::Appearance {
        let colors = get_colors(self.mode);
        
        iced_aw::style::tab_bar::Appearance {
            background: if is_active {
                Some(iced::Background::Color(colors.surface_elevated))
            } else {
                Some(iced::Background::Color(colors.bg_secondary))
            },
            border_color: if is_active {
                Some(colors.cosmic_accent)
            } else {
                Some(colors.border_light)
            },
            border_width: if is_active { 2.0 } else { 1.0 },
            tab_label_background: if is_active {
                iced::Background::Color(colors.surface_elevated)
            } else {
                iced::Background::Color(colors.bg_secondary)
            },
            tab_label_border_color: Color::TRANSPARENT,
            tab_label_border_width: 0.0,
            icon_color: if is_active {
                colors.cosmic_accent
            } else {
                colors.text_secondary
            },
            icon_background: None,
            icon_border_radius: 0.0.into(),
            text_color: if is_active {
                colors.text_primary
            } else {
                colors.text_secondary
            },
        }
    }

    fn hovered(&self, style: &Self::Style, is_active: bool) -> iced_aw::style::tab_bar::Appearance {
        let mut appearance = self.active(style, is_active);
        let colors = get_colors(self.mode);
        
        if !is_active {
            appearance.tab_label_background = iced::Background::Color(colors.surface_hover);
            appearance.text_color = colors.text_primary;
            appearance.icon_color = colors.cosmic_accent;
        }
        
        appearance
    }
}

// ============== Project Item Style ==============

pub struct ProjectItemStyle {
    pub mode: ThemeMode,
    pub is_selected: bool,
}

impl iced::widget::container::StyleSheet for ProjectItemStyle {
    type Style = iced::Theme;

    fn appearance(&self, _style: &Self::Style) -> iced::widget::container::Appearance {
        let colors = get_colors(self.mode);
        
        let bg_color = if self.is_selected {
            if self.mode == ThemeMode::Dark {
                Color::from_rgba(0.45, 0.65, 1.0, 0.18)
            } else {
                Color::from_rgba(0.4, 0.6, 1.0, 0.18)
            }
        } else {
            colors.bg_secondary
        };

        iced::widget::container::Appearance {
            text_color: Some(colors.text_primary),
            background: Some(iced::Background::Color(bg_color)),
            border: iced::Border {
                color: if self.is_selected {
                    colors.cosmic_accent
                } else {
                    Color::TRANSPARENT
                },
                width: if self.is_selected { 1.0 } else { 0.0 },
                radius: 8.0.into(),
            },
            shadow: Default::default(),
        }
    }
}

