use eframe::egui;
use egui::{Color32, FontId, TextStyle};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub background: Color32,
    pub text: Color32,
    pub comment: Color32,
    pub keyword: Color32,
    pub string: Color32,
    pub number: Color32,
    pub function: Color32,
    pub type_name: Color32,
    pub variable: Color32,
    pub constant: Color32,
    pub property: Color32,
    pub attribute: Color32,
    pub operator: Color32,
    pub selection: Color32,
    pub cursor: Color32,
    pub line_number: Color32,
    pub gutter: Color32,
}

impl Theme {
    pub fn vs_code_dark() -> Self {
        Self {
            name: "VS Code Dark+".to_string(),
            background: Color32::from_rgb(30, 30, 30),
            text: Color32::from_rgb(212, 212, 212),
            comment: Color32::from_rgb(106, 153, 85),
            keyword: Color32::from_rgb(86, 156, 214),
            string: Color32::from_rgb(206, 145, 120),
            number: Color32::from_rgb(181, 206, 168),
            function: Color32::from_rgb(220, 220, 170),
            type_name: Color32::from_rgb(78, 201, 176),
            variable: Color32::from_rgb(156, 220, 254),
            constant: Color32::from_rgb(79, 193, 255),
            property: Color32::from_rgb(156, 220, 254),
            attribute: Color32::from_rgb(197, 134, 192),
            operator: Color32::from_rgb(212, 212, 212),
            selection: Color32::from_rgb(38, 79, 120),
            cursor: Color32::WHITE,
            line_number: Color32::from_rgb(133, 133, 133),
            gutter: Color32::from_rgb(37, 37, 38),
        }
    }

    pub fn vs_code_light() -> Self {
        Self {
            name: "VS Code Light+".to_string(),
            background: Color32::from_rgb(255, 255, 255),
            text: Color32::from_rgb(0, 0, 0),
            comment: Color32::from_rgb(0, 128, 0),
            keyword: Color32::from_rgb(0, 0, 255),
            string: Color32::from_rgb(163, 21, 21),
            number: Color32::from_rgb(9, 134, 88),
            function: Color32::from_rgb(121, 94, 38),
            type_name: Color32::from_rgb(38, 127, 153),
            variable: Color32::from_rgb(0, 16, 128),
            constant: Color32::from_rgb(9, 134, 88),
            property: Color32::from_rgb(0, 16, 128),
            attribute: Color32::from_rgb(175, 0, 219),
            operator: Color32::from_rgb(0, 0, 0),
            selection: Color32::from_rgb(173, 214, 255),
            cursor: Color32::BLACK,
            line_number: Color32::from_rgb(150, 150, 150),
            gutter: Color32::from_rgb(240, 240, 240),
        }
    }

    pub fn darcula() -> Self {
        Self {
            name: "IntelliJ Darcula".to_string(),
            background: Color32::from_rgb(43, 43, 43),
            text: Color32::from_rgb(169, 183, 198),
            comment: Color32::from_rgb(128, 128, 128),
            keyword: Color32::from_rgb(204, 120, 50),
            string: Color32::from_rgb(106, 135, 89),
            number: Color32::from_rgb(104, 151, 187),
            function: Color32::from_rgb(255, 198, 109),
            type_name: Color32::from_rgb(204, 120, 50),
            variable: Color32::from_rgb(169, 183, 198),
            constant: Color32::from_rgb(152, 118, 170),
            property: Color32::from_rgb(169, 183, 198),
            attribute: Color32::from_rgb(187, 165, 82),
            operator: Color32::from_rgb(169, 183, 198),
            selection: Color32::from_rgb(33, 66, 131),
            cursor: Color32::WHITE,
            line_number: Color32::from_rgb(128, 128, 128),
            gutter: Color32::from_rgb(49, 51, 53),
        }
    }

    pub fn emacs_classic() -> Self {
        Self {
            name: "Emacs Classic".to_string(),
            background: Color32::from_rgb(0, 0, 0),
            text: Color32::from_rgb(255, 255, 255),
            comment: Color32::from_rgb(0, 255, 0),
            keyword: Color32::from_rgb(255, 255, 0),
            string: Color32::from_rgb(255, 165, 0),
            number: Color32::from_rgb(0, 255, 255),
            function: Color32::from_rgb(255, 192, 203),
            type_name: Color32::from_rgb(173, 216, 230),
            variable: Color32::from_rgb(255, 255, 255),
            constant: Color32::from_rgb(0, 255, 255),
            property: Color32::from_rgb(173, 216, 230),
            attribute: Color32::from_rgb(255, 0, 255),
            operator: Color32::from_rgb(255, 255, 0),
            selection: Color32::from_rgb(50, 50, 100),
            cursor: Color32::WHITE,
            line_number: Color32::from_rgb(100, 100, 100),
            gutter: Color32::from_rgb(20, 20, 20),
        }
    }

    pub fn all_defaults() -> Vec<Self> {
        vec![
            Self::vs_code_dark(),
            Self::vs_code_light(),
            Self::darcula(),
            Self::emacs_classic(),
        ]
    }
}

pub fn apply_theme(ctx: &egui::Context, theme: &Theme) {
    let mut style = (*ctx.style()).clone();
    style.visuals.panel_fill = theme.background;
    style.visuals.window_fill = theme.background;
    style.visuals.extreme_bg_color = theme.gutter;
    style.visuals.widgets.noninteractive.bg_fill = theme.background;
    style.visuals.selection.bg_fill = theme.selection;
    // Text colors are applied per-token in the editor
    ctx.set_style(style);
}
