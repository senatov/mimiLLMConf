//! Unified theme and UI constants for the GPUI editor.
use gpui::{Rgba, rgb, rgba};

// Window dimensions
pub const WINDOW_WIDTH: f32 = 1030.0;
pub const WINDOW_HEIGHT: f32 = 710.0;
pub const MIN_WINDOW_WIDTH: f32 = 814.0;
pub const MIN_WINDOW_HEIGHT: f32 = 510.0;

// Layout
pub const SIDEBAR_WIDTH: f32 = 208.0;
pub const HEADER_HEIGHT: f32 = 48.0;
pub const CARD_RADIUS: f32 = 15.0;
pub const ICON_SIZE: f32 = 18.0;
pub const APP_ICON_SIZE: f32 = 34.0;
pub const STATUS_DOT_SIZE: f32 = 8.0;
pub const CONTENT_MAX_WIDTH: f32 = 1020.0;

// Spacing (reserved for future use)
#[allow(dead_code)]
pub const PADDING_XS: f32 = 4.0;
#[allow(dead_code)]
pub const PADDING_SM: f32 = 8.0;
#[allow(dead_code)]
pub const PADDING_MD: f32 = 12.0;
#[allow(dead_code)]
pub const PADDING_LG: f32 = 16.0;
#[allow(dead_code)]
pub const PADDING_XL: f32 = 24.0;
#[allow(dead_code)]
pub const GAP_SM: f32 = 8.0;
#[allow(dead_code)]
pub const GAP_MD: f32 = 12.0;
#[allow(dead_code)]
pub const GAP_LG: f32 = 16.0;

// Font sizes
pub const FONT_SIZE_XS: f32 = 12.0;
pub const FONT_SIZE_SM: f32 = 13.0;
pub const FONT_SIZE_MD: f32 = 14.0;
pub const FONT_SIZE_LG: f32 = 16.0;
pub const FONT_SIZE_XL: f32 = 22.0;
pub const FONT_SIZE_XXL: f32 = 24.0;
pub const FONT_SIZE_METRIC: f32 = 23.0;

// Border widths (reserved for future use)
#[allow(dead_code)]
pub const BORDER_WIDTH: f32 = 1.0;
#[allow(dead_code)]
pub const BORDER_WIDTH_FOCUS: f32 = 2.0;

// Context input
pub const CONTEXT_INPUT_WIDTH: f32 = 100.0;
pub const CONTEXT_INPUT_MAX_LEN: usize = 6;

// Select dropdown
pub const SELECT_DROPDOWN_WIDTH: f32 = 340.0;

// Log display
pub const LOG_MAX_HEIGHT: f32 = 420.0;

/// Color palette for light and dark appearances.
#[derive(Clone, Copy)]
pub struct Theme {
    pub ink: Rgba,
    pub muted: Rgba,
    pub line: Rgba,
    pub panel: Rgba,
    pub base: Rgba,
    pub rail: Rgba,
    pub blue: Rgba,
    pub highlight: Rgba,
    pub secondary: Rgba,
    pub separator: Rgba,
    pub accent: Rgba,
    pub surface: Rgba,
    pub error: Rgba,
    pub success: Rgba,
    pub warning: Rgba,
    pub info: Rgba,
}

impl Theme {
    pub fn new(dark_mode: bool) -> Self {
        let shade = |light: u32, dark: u32| if dark_mode { rgba(dark) } else { rgba(light) };
        Self {
            ink: shade(0x1c1c1eff, 0xf5f5f7ff),
            muted: shade(0x62626aff, 0xbfbfc6ff),
            line: shade(0x39394020, 0xffffff22),
            panel: shade(0xffffffff, 0x303033ff),
            base: shade(0xf5f5f7ff, 0x1c1c1eff),
            rail: shade(0xe4e9f1b5, 0x242530bb),
            blue: shade(0x0065d6ff, 0x62acffff),
            highlight: shade(0x007aff1c, 0x459fff33),
            secondary: shade(0x595961ff, 0xbfbfc6ff),
            separator: shade(0x39394026, 0xffffff22),
            accent: shade(0x0066d6ff, 0x459fffff),
            surface: shade(0xffffffea, 0x343437ed),
            error: shade(0xae4200ff, 0xffb56bff),
            success: rgb(0x25b36c),
            warning: rgb(0xf4a21a),
            info: rgb(0x378df7),
        }
    }

    /// State badge colors for server status.
    pub fn state_color(&self, state: &str) -> Rgba {
        match state {
            "Ready" => self.success,
            "Sleeping" => self.warning,
            "Stopped" => rgb(0x92929b),
            "Loading" => self.info,
            "Unavailable" | "Access denied" | "Model mismatch" => rgb(0xe76552),
            _ => self.muted,
        }
    }

    /// Button colors.
    pub fn primary_button(&self) -> (Rgba, Rgba) {
        (rgb(0x006fe6), rgb(0x005ec9))
    }

    /// Hover background for pills.
    pub fn pill_hover(&self, dark: bool) -> Rgba {
        if dark {
            rgba(0x525255ff)
        } else {
            rgba(0xffffffff)
        }
    }

    /// Context input background.
    pub fn context_input_bg(&self, dark: bool) -> Rgba {
        if dark {
            rgba(0x00000033)
        } else {
            rgba(0x76768012)
        }
    }

    /// Replace-selection highlight.
    pub fn replace_highlight(&self, dark: bool) -> Rgba {
        if dark {
            rgba(0x007aff88)
        } else {
            rgba(0x007aff38)
        }
    }

    /// Monospace font family per platform.
    pub fn mono_font(&self) -> &'static str {
        if cfg!(target_os = "macos") {
            "Menlo"
        } else if cfg!(windows) {
            "Consolas"
        } else {
            "monospace"
        }
    }
}
