//! Colours. `Color32` exists because the prototype's `model.rs` imports it; everything else is the
//! `Palette` of the egui prototype, copied so the two arms can be compared pixel for pixel.

/// The shape the prototype's domain needs: four bytes, `from_rgb`, and alpha. Nothing else.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Color32 {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color32 {
    pub const fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub const fn from_rgba_unmultiplied(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub const fn with_alpha(self, a: u8) -> Self {
        Self { a, ..self }
    }
}

/// GPUI takes colours as `Rgba`, built from a hex literal in `0xRRGGBBAA` order.
impl From<Color32> for gpui_kit::Rgba {
    fn from(c: Color32) -> Self {
        gpui_kit::rgba(
            ((c.r as u32) << 24) | ((c.g as u32) << 16) | ((c.b as u32) << 8) | c.a as u32,
        )
    }
}

pub fn rgba(c: Color32) -> gpui_kit::Rgba {
    c.into()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ThemePreset {
    GitHubDark,
    GitHubLight,
}

impl ThemePreset {
    pub fn label(self) -> &'static str {
        match self {
            ThemePreset::GitHubDark => "GitHub dark",
            ThemePreset::GitHubLight => "GitHub light",
        }
    }

    pub fn next(self) -> Self {
        match self {
            ThemePreset::GitHubDark => ThemePreset::GitHubLight,
            ThemePreset::GitHubLight => ThemePreset::GitHubDark,
        }
    }

    pub fn palette(self) -> Palette {
        match self {
            ThemePreset::GitHubDark => Palette::github_dark(),
            ThemePreset::GitHubLight => Palette::github_light(),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    /// The Blocks surface: black in the dark theme, white in the light one.
    pub surface: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub wave: Color32,
    pub playhead: Color32,
    pub loop_colour: Color32,
    pub selection: Color32,
    pub line_edge: Color32,
}

impl Palette {
    pub fn github_dark() -> Self {
        Self {
            bg: Color32::from_rgb(13, 17, 23),
            surface: Color32::from_rgb(1, 4, 9),
            text: Color32::from_rgb(230, 237, 243),
            text_dim: Color32::from_rgb(139, 148, 158),
            wave: Color32::from_rgb(121, 192, 255),
            playhead: Color32::from_rgb(240, 246, 252),
            loop_colour: Color32::from_rgb(227, 179, 65),
            selection: Color32::from_rgb(88, 166, 255),
            line_edge: Color32::from_rgb(48, 54, 61),
        }
    }

    pub fn github_light() -> Self {
        Self {
            bg: Color32::from_rgb(255, 255, 255),
            surface: Color32::from_rgb(255, 255, 255),
            text: Color32::from_rgb(31, 35, 40),
            text_dim: Color32::from_rgb(89, 99, 110),
            wave: Color32::from_rgb(9, 105, 218),
            playhead: Color32::from_rgb(130, 80, 223),
            loop_colour: Color32::from_rgb(154, 103, 0),
            selection: Color32::from_rgb(9, 105, 218),
            line_edge: Color32::from_rgb(208, 215, 222),
        }
    }

    /// The waveform on a saturated block has to go dark: `Blocks` paints black on the parts.
    pub fn wave_on_block(&self) -> Color32 {
        Color32::from_rgba_unmultiplied(0, 0, 0, 150)
    }

    pub fn is_dark(&self) -> bool {
        self.bg.r < 128
    }
}
