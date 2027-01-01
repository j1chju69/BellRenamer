use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, FontId, Rounding, Stroke, Vec2};
use std::fs;
use std::sync::Arc;

pub const FONT_BOLD_FAMILY: &str = "bold";
pub const FONT_SIGNATURE_FAMILY: &str = "signature";

pub fn font_regular(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn font_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(Arc::from(FONT_BOLD_FAMILY)))
}

pub fn font_signature(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(Arc::from(FONT_SIGNATURE_FAMILY)))
}

/// Windows 환경에서 한글 및 스타일 서체를 로드합니다.
pub fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let malgun_loaded = if let Ok(data) = fs::read("C:\\Windows\\Fonts\\malgun.ttf") {
        fonts
            .font_data
            .insert("malgun".to_owned(), FontData::from_owned(data));
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "malgun".to_owned());
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .insert(0, "malgun".to_owned());
        true
    } else {
        false
    };

    let default_prop = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();

    let bold_entry = fonts
        .families
        .entry(FontFamily::Name(Arc::from(FONT_BOLD_FAMILY)))
        .or_default();
    if let Ok(data) = fs::read("C:\\Windows\\Fonts\\malgunbd.ttf") {
        fonts
            .font_data
            .insert("malgunbd".to_owned(), FontData::from_owned(data));
        bold_entry.push("malgunbd".to_owned());
    }
    if malgun_loaded {
        bold_entry.push("malgun".to_owned());
    }
    for f in &default_prop {
        if !bold_entry.contains(f) {
            bold_entry.push(f.clone());
        }
    }

    let sig_entry = fonts
        .families
        .entry(FontFamily::Name(Arc::from(FONT_SIGNATURE_FAMILY)))
        .or_default();
    let sig_candidates = [
        ("georgiaz", "C:\\Windows\\Fonts\\georgiaz.ttf"),
        ("segoeuiz", "C:\\Windows\\Fonts\\segoeuiz.ttf"),
    ];
    for (name, path) in sig_candidates {
        if let Ok(data) = fs::read(path) {
            fonts
                .font_data
                .insert(name.to_owned(), FontData::from_owned(data));
            sig_entry.push(name.to_owned());
            break;
        }
    }
    if fonts.font_data.contains_key("malgunbd") {
        sig_entry.push("malgunbd".to_owned());
    }
    if malgun_loaded {
        sig_entry.push("malgun".to_owned());
    }
    for f in &default_prop {
        if !sig_entry.contains(f) {
            sig_entry.push(f.clone());
        }
    }

    ctx.set_fonts(fonts);
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonTone {
    PrimaryApply,
    UndoCancel,
    TextEdit,
    DeleteOp,
    NumberOp,
    ListManage,
    PathOp,
    ExtOp,
    Neutral,
    AccentBlue,
}

#[derive(Clone, Copy)]
pub struct ButtonPalette {
    pub bg: Color32,
    pub bg_hover: Color32,
    pub bg_active: Color32,
    pub border: Color32,
    pub border_hover: Color32,
    pub icon: Color32,
    pub text: Color32,
    pub is_solid: bool,
}

impl ButtonTone {
    pub fn accent_color(self, dark_mode: bool) -> Color32 {
        match (self, dark_mode) {
            (ButtonTone::PrimaryApply, false) => Color32::from_rgb(16, 163, 98),
            (ButtonTone::PrimaryApply, true) => Color32::from_rgb(34, 197, 122),
            (ButtonTone::UndoCancel, false) => Color32::from_rgb(234, 108, 22),
            (ButtonTone::UndoCancel, true) => Color32::from_rgb(245, 130, 48),
            (ButtonTone::TextEdit, false) => Color32::from_rgb(37, 99, 235),
            (ButtonTone::TextEdit, true) => Color32::from_rgb(96, 165, 250),
            (ButtonTone::DeleteOp, false) => Color32::from_rgb(225, 58, 92),
            (ButtonTone::DeleteOp, true) => Color32::from_rgb(251, 113, 133),
            (ButtonTone::NumberOp, false) => Color32::from_rgb(124, 58, 237),
            (ButtonTone::NumberOp, true) => Color32::from_rgb(167, 139, 250),
            (ButtonTone::ListManage, false) => Color32::from_rgb(13, 148, 136),
            (ButtonTone::ListManage, true) => Color32::from_rgb(45, 212, 191),
            (ButtonTone::PathOp, false) => Color32::from_rgb(202, 122, 6),
            (ButtonTone::PathOp, true) => Color32::from_rgb(251, 191, 36),
            (ButtonTone::ExtOp, false) => Color32::from_rgb(79, 70, 229),
            (ButtonTone::ExtOp, true) => Color32::from_rgb(129, 140, 248),
            (ButtonTone::Neutral, false) => Color32::from_rgb(71, 85, 105),
            (ButtonTone::Neutral, true) => Color32::from_rgb(148, 163, 184),
            (ButtonTone::AccentBlue, false) => Color32::from_rgb(30, 86, 217),
            (ButtonTone::AccentBlue, true) => Color32::from_rgb(59, 130, 246),
        }
    }

    pub fn palette(self, dark_mode: bool) -> ButtonPalette {
        if !dark_mode {
            match self {
                ButtonTone::PrimaryApply => ButtonPalette {
                    bg: Color32::from_rgb(16, 163, 98),
                    bg_hover: Color32::from_rgb(12, 142, 84),
                    bg_active: Color32::from_rgb(10, 118, 70),
                    border: Color32::from_rgb(11, 130, 77),
                    border_hover: Color32::from_rgb(8, 106, 62),
                    icon: Color32::WHITE,
                    text: Color32::WHITE,
                    is_solid: true,
                },
                ButtonTone::UndoCancel => ButtonPalette {
                    bg: Color32::from_rgb(234, 108, 22),
                    bg_hover: Color32::from_rgb(212, 92, 14),
                    bg_active: Color32::from_rgb(186, 76, 10),
                    border: Color32::from_rgb(198, 86, 14),
                    border_hover: Color32::from_rgb(168, 70, 10),
                    icon: Color32::WHITE,
                    text: Color32::WHITE,
                    is_solid: true,
                },
                ButtonTone::AccentBlue => ButtonPalette {
                    bg: Color32::from_rgb(37, 99, 235),
                    bg_hover: Color32::from_rgb(29, 78, 216),
                    bg_active: Color32::from_rgb(30, 64, 175),
                    border: Color32::from_rgb(29, 78, 216),
                    border_hover: Color32::from_rgb(23, 62, 178),
                    icon: Color32::WHITE,
                    text: Color32::WHITE,
                    is_solid: true,
                },
                ButtonTone::TextEdit => ButtonPalette {
                    bg: Color32::from_rgb(235, 243, 255),
                    bg_hover: Color32::from_rgb(214, 230, 255),
                    bg_active: Color32::from_rgb(191, 216, 254),
                    border: Color32::from_rgb(176, 206, 250),
                    border_hover: Color32::from_rgb(59, 130, 246),
                    icon: Color32::from_rgb(29, 78, 216),
                    text: Color32::from_rgb(23, 47, 110),
                    is_solid: false,
                },
                ButtonTone::DeleteOp => ButtonPalette {
                    bg: Color32::from_rgb(255, 238, 241),
                    bg_hover: Color32::from_rgb(254, 218, 224),
                    bg_active: Color32::from_rgb(253, 194, 205),
                    border: Color32::from_rgb(249, 186, 199),
                    border_hover: Color32::from_rgb(225, 58, 92),
                    icon: Color32::from_rgb(205, 36, 70),
                    text: Color32::from_rgb(122, 22, 46),
                    is_solid: false,
                },
                ButtonTone::NumberOp => ButtonPalette {
                    bg: Color32::from_rgb(243, 238, 255),
                    bg_hover: Color32::from_rgb(229, 219, 255),
                    bg_active: Color32::from_rgb(212, 196, 254),
                    border: Color32::from_rgb(206, 190, 248),
                    border_hover: Color32::from_rgb(124, 58, 237),
                    icon: Color32::from_rgb(109, 40, 217),
                    text: Color32::from_rgb(66, 28, 132),
                    is_solid: false,
                },
                ButtonTone::ListManage => ButtonPalette {
                    bg: Color32::from_rgb(230, 249, 246),
                    bg_hover: Color32::from_rgb(204, 242, 236),
                    bg_active: Color32::from_rgb(176, 233, 224),
                    border: Color32::from_rgb(154, 220, 210),
                    border_hover: Color32::from_rgb(13, 148, 136),
                    icon: Color32::from_rgb(13, 130, 120),
                    text: Color32::from_rgb(16, 72, 68),
                    is_solid: false,
                },
                ButtonTone::PathOp => ButtonPalette {
                    bg: Color32::from_rgb(255, 246, 224),
                    bg_hover: Color32::from_rgb(254, 234, 190),
                    bg_active: Color32::from_rgb(252, 218, 148),
                    border: Color32::from_rgb(242, 206, 132),
                    border_hover: Color32::from_rgb(217, 132, 6),
                    icon: Color32::from_rgb(190, 108, 4),
                    text: Color32::from_rgb(112, 58, 8),
                    is_solid: false,
                },
                ButtonTone::ExtOp => ButtonPalette {
                    bg: Color32::from_rgb(236, 239, 255),
                    bg_hover: Color32::from_rgb(218, 224, 255),
                    bg_active: Color32::from_rgb(196, 206, 254),
                    border: Color32::from_rgb(184, 194, 248),
                    border_hover: Color32::from_rgb(79, 70, 229),
                    icon: Color32::from_rgb(67, 56, 202),
                    text: Color32::from_rgb(42, 38, 118),
                    is_solid: false,
                },
                ButtonTone::Neutral => ButtonPalette {
                    bg: Color32::from_rgb(241, 245, 249),
                    bg_hover: Color32::from_rgb(226, 232, 240),
                    bg_active: Color32::from_rgb(203, 213, 225),
                    border: Color32::from_rgb(194, 204, 218),
                    border_hover: Color32::from_rgb(100, 116, 139),
                    icon: Color32::from_rgb(71, 85, 105),
                    text: Color32::from_rgb(30, 41, 59),
                    is_solid: false,
                },
            }
        } else {
            match self {
                ButtonTone::PrimaryApply => ButtonPalette {
                    bg: Color32::from_rgb(20, 158, 96),
                    bg_hover: Color32::from_rgb(26, 182, 112),
                    bg_active: Color32::from_rgb(16, 132, 80),
                    border: Color32::from_rgb(52, 211, 138),
                    border_hover: Color32::from_rgb(110, 231, 174),
                    icon: Color32::WHITE,
                    text: Color32::WHITE,
                    is_solid: true,
                },
                ButtonTone::UndoCancel => ButtonPalette {
                    bg: Color32::from_rgb(218, 98, 20),
                    bg_hover: Color32::from_rgb(236, 118, 36),
                    bg_active: Color32::from_rgb(186, 80, 14),
                    border: Color32::from_rgb(251, 158, 72),
                    border_hover: Color32::from_rgb(253, 186, 116),
                    icon: Color32::WHITE,
                    text: Color32::WHITE,
                    is_solid: true,
                },
                ButtonTone::AccentBlue => ButtonPalette {
                    bg: Color32::from_rgb(45, 110, 240),
                    bg_hover: Color32::from_rgb(66, 132, 252),
                    bg_active: Color32::from_rgb(34, 88, 204),
                    border: Color32::from_rgb(96, 165, 250),
                    border_hover: Color32::from_rgb(147, 197, 253),
                    icon: Color32::WHITE,
                    text: Color32::WHITE,
                    is_solid: true,
                },
                ButtonTone::TextEdit => ButtonPalette {
                    bg: Color32::from_rgb(28, 44, 74),
                    bg_hover: Color32::from_rgb(36, 58, 98),
                    bg_active: Color32::from_rgb(44, 72, 120),
                    border: Color32::from_rgb(56, 88, 144),
                    border_hover: Color32::from_rgb(96, 165, 250),
                    icon: Color32::from_rgb(125, 185, 255),
                    text: Color32::from_rgb(224, 238, 255),
                    is_solid: false,
                },
                ButtonTone::DeleteOp => ButtonPalette {
                    bg: Color32::from_rgb(66, 30, 42),
                    bg_hover: Color32::from_rgb(88, 38, 54),
                    bg_active: Color32::from_rgb(108, 44, 64),
                    border: Color32::from_rgb(132, 54, 78),
                    border_hover: Color32::from_rgb(251, 113, 133),
                    icon: Color32::from_rgb(253, 138, 156),
                    text: Color32::from_rgb(255, 226, 232),
                    is_solid: false,
                },
                ButtonTone::NumberOp => ButtonPalette {
                    bg: Color32::from_rgb(46, 32, 78),
                    bg_hover: Color32::from_rgb(60, 42, 102),
                    bg_active: Color32::from_rgb(76, 52, 126),
                    border: Color32::from_rgb(96, 68, 158),
                    border_hover: Color32::from_rgb(167, 139, 250),
                    icon: Color32::from_rgb(196, 174, 255),
                    text: Color32::from_rgb(238, 230, 255),
                    is_solid: false,
                },
                ButtonTone::ListManage => ButtonPalette {
                    bg: Color32::from_rgb(22, 54, 58),
                    bg_hover: Color32::from_rgb(28, 72, 76),
                    bg_active: Color32::from_rgb(36, 90, 94),
                    border: Color32::from_rgb(44, 112, 116),
                    border_hover: Color32::from_rgb(45, 212, 191),
                    icon: Color32::from_rgb(94, 234, 212),
                    text: Color32::from_rgb(218, 250, 244),
                    is_solid: false,
                },
                ButtonTone::PathOp => ButtonPalette {
                    bg: Color32::from_rgb(62, 46, 22),
                    bg_hover: Color32::from_rgb(84, 62, 28),
                    bg_active: Color32::from_rgb(104, 76, 34),
                    border: Color32::from_rgb(134, 98, 42),
                    border_hover: Color32::from_rgb(251, 191, 36),
                    icon: Color32::from_rgb(253, 211, 77),
                    text: Color32::from_rgb(255, 242, 210),
                    is_solid: false,
                },
                ButtonTone::ExtOp => ButtonPalette {
                    bg: Color32::from_rgb(36, 40, 82),
                    bg_hover: Color32::from_rgb(48, 54, 108),
                    bg_active: Color32::from_rgb(60, 68, 134),
                    border: Color32::from_rgb(78, 86, 166),
                    border_hover: Color32::from_rgb(129, 140, 248),
                    icon: Color32::from_rgb(165, 174, 255),
                    text: Color32::from_rgb(228, 232, 255),
                    is_solid: false,
                },
                ButtonTone::Neutral => ButtonPalette {
                    bg: Color32::from_rgb(42, 50, 68),
                    bg_hover: Color32::from_rgb(56, 66, 90),
                    bg_active: Color32::from_rgb(68, 80, 108),
                    border: Color32::from_rgb(78, 92, 122),
                    border_hover: Color32::from_rgb(148, 163, 184),
                    icon: Color32::from_rgb(203, 213, 225),
                    text: Color32::from_rgb(226, 232, 240),
                    is_solid: false,
                },
            }
        }
    }
}

#[derive(Clone, Copy)]
pub struct AppPalette {
    pub canvas_bg: Color32,
    pub topbar_bg: Color32,
    pub topbar_border: Color32,
    pub topbar_accent: Color32,
    pub brand_text: Color32,
    pub side_panel_bg: Color32,
    pub side_panel_border: Color32,
    pub section_text: Color32,
    pub section_rule: Color32,
    pub statusbar_bg: Color32,
    pub statusbar_border: Color32,
    pub status_dot: Color32,
    pub status_text: Color32,
    pub pill_bg: Color32,
    pub pill_border: Color32,
    pub pill_text: Color32,
    pub changed_pill_bg: Color32,
    pub changed_pill_border: Color32,
    pub changed_pill_text: Color32,
    // 테이블
    pub table_bg: Color32,
    pub table_border: Color32,
    pub header_bg: Color32,
    pub header_text: Color32,
    pub header_border: Color32,
    pub col_divider_header: Color32,
    pub col_divider_body: Color32,
    pub col_divider_hover: Color32,
    pub row_even_bg: Color32,
    pub row_odd_bg: Color32,
    pub row_hover_bg: Color32,
    pub row_sel_bg: Color32,
    pub row_sel_accent: Color32,
    pub row_h_line: Color32,
    pub text_normal: Color32,
    pub text_muted: Color32,
    pub text_changed: Color32,
    pub changed_cell_bg: Color32,
    pub drop_card_bg: Color32,
    pub drop_card_border: Color32,
    pub drop_icon: Color32,
    pub drop_overlay_bg: Color32,
    pub drop_overlay_border: Color32,
    // 시그니처 배지 ("Produced by Chun Jong-Un")
    pub sig_bg: Color32,
    pub sig_border: Color32,
    pub sig_shadow: Color32,
    pub sig_bell: Color32,
    pub sig_prefix: Color32,
    pub sig_name: Color32,
    pub sig_name_shadow: Color32,
    // 테마 토글 버튼
    pub theme_toggle_bg: Color32,
    pub theme_toggle_hover: Color32,
    pub theme_toggle_border: Color32,
    pub theme_toggle_icon: Color32,
    pub theme_toggle_text: Color32,
    // 폴더/파일 아이콘 및 모달 배경
    pub folder_icon: Color32,
    pub file_icon: Color32,
    pub modal_backdrop: Color32,
}

impl AppPalette {
    pub fn for_mode(dark_mode: bool) -> Self {
        if !dark_mode {
            Self {
                canvas_bg: Color32::from_rgb(241, 245, 251),
                topbar_bg: Color32::from_rgb(255, 255, 255),
                topbar_border: Color32::from_rgb(212, 222, 236),
                topbar_accent: Color32::from_rgb(37, 99, 235),
                brand_text: Color32::from_rgb(22, 50, 128),
                side_panel_bg: Color32::from_rgb(236, 241, 249),
                side_panel_border: Color32::from_rgb(208, 219, 234),
                section_text: Color32::from_rgb(71, 85, 105),
                section_rule: Color32::from_rgb(204, 214, 228),
                statusbar_bg: Color32::from_rgb(250, 252, 255),
                statusbar_border: Color32::from_rgb(210, 220, 234),
                status_dot: Color32::from_rgb(37, 99, 235),
                status_text: Color32::from_rgb(51, 65, 85),
                pill_bg: Color32::from_rgb(226, 234, 248),
                pill_border: Color32::from_rgb(190, 206, 232),
                pill_text: Color32::from_rgb(30, 58, 138),
                changed_pill_bg: Color32::from_rgb(220, 248, 234),
                changed_pill_border: Color32::from_rgb(134, 224, 178),
                changed_pill_text: Color32::from_rgb(6, 118, 71),
                table_bg: Color32::WHITE,
                table_border: Color32::from_rgb(190, 204, 224),
                header_bg: Color32::from_rgb(228, 236, 248),
                header_text: Color32::from_rgb(26, 44, 88),
                header_border: Color32::from_rgb(162, 180, 208),
                col_divider_header: Color32::from_rgb(156, 174, 204),
                col_divider_body: Color32::from_rgb(218, 226, 238),
                col_divider_hover: Color32::from_rgb(37, 99, 235),
                row_even_bg: Color32::WHITE,
                row_odd_bg: Color32::from_rgb(246, 249, 253),
                row_hover_bg: Color32::from_rgb(232, 241, 255),
                row_sel_bg: Color32::from_rgb(210, 229, 255),
                row_sel_accent: Color32::from_rgb(37, 99, 235),
                row_h_line: Color32::from_rgb(228, 234, 244),
                text_normal: Color32::from_rgb(30, 41, 59),
                text_muted: Color32::from_rgb(100, 116, 139),
                text_changed: Color32::from_rgb(5, 134, 78),
                changed_cell_bg: Color32::from_rgb(234, 252, 242),
                drop_card_bg: Color32::from_rgb(246, 249, 255),
                drop_card_border: Color32::from_rgb(164, 194, 242),
                drop_icon: Color32::from_rgb(59, 130, 246),
                drop_overlay_bg: Color32::from_rgba_unmultiplied(37, 99, 235, 28),
                drop_overlay_border: Color32::from_rgb(37, 99, 235),
                sig_bg: Color32::from_rgb(255, 249, 235),
                sig_border: Color32::from_rgb(218, 168, 42),
                sig_shadow: Color32::from_rgba_unmultiplied(180, 128, 18, 36),
                sig_bell: Color32::from_rgb(214, 146, 12),
                sig_prefix: Color32::from_rgb(110, 82, 32),
                sig_name: Color32::from_rgb(30, 58, 138),
                sig_name_shadow: Color32::from_rgba_unmultiplied(218, 168, 42, 70),
                theme_toggle_bg: Color32::from_rgb(236, 240, 255),
                theme_toggle_hover: Color32::from_rgb(218, 226, 255),
                theme_toggle_border: Color32::from_rgb(174, 188, 238),
                theme_toggle_icon: Color32::from_rgb(67, 56, 202),
                theme_toggle_text: Color32::from_rgb(44, 42, 118),
                folder_icon: Color32::from_rgb(214, 140, 12),
                file_icon: Color32::from_rgb(100, 116, 139),
                modal_backdrop: Color32::from_rgba_unmultiplied(15, 23, 42, 85),
            }
        } else {
            Self {
                canvas_bg: Color32::from_rgb(19, 24, 35),
                topbar_bg: Color32::from_rgb(27, 34, 49),
                topbar_border: Color32::from_rgb(48, 59, 82),
                topbar_accent: Color32::from_rgb(96, 165, 250),
                brand_text: Color32::from_rgb(234, 242, 255),
                side_panel_bg: Color32::from_rgb(23, 29, 43),
                side_panel_border: Color32::from_rgb(44, 54, 76),
                section_text: Color32::from_rgb(164, 178, 204),
                section_rule: Color32::from_rgb(52, 64, 88),
                statusbar_bg: Color32::from_rgb(25, 31, 45),
                statusbar_border: Color32::from_rgb(46, 56, 78),
                status_dot: Color32::from_rgb(96, 165, 250),
                status_text: Color32::from_rgb(208, 218, 234),
                pill_bg: Color32::from_rgb(36, 48, 72),
                pill_border: Color32::from_rgb(62, 82, 120),
                pill_text: Color32::from_rgb(168, 204, 255),
                changed_pill_bg: Color32::from_rgb(18, 58, 44),
                changed_pill_border: Color32::from_rgb(34, 148, 98),
                changed_pill_text: Color32::from_rgb(110, 238, 172),
                table_bg: Color32::from_rgb(24, 30, 44),
                table_border: Color32::from_rgb(58, 72, 98),
                header_bg: Color32::from_rgb(36, 46, 68),
                header_text: Color32::from_rgb(226, 236, 252),
                header_border: Color32::from_rgb(76, 94, 128),
                col_divider_header: Color32::from_rgb(84, 102, 138),
                col_divider_body: Color32::from_rgb(44, 54, 74),
                col_divider_hover: Color32::from_rgb(96, 165, 250),
                row_even_bg: Color32::from_rgb(24, 30, 44),
                row_odd_bg: Color32::from_rgb(30, 37, 53),
                row_hover_bg: Color32::from_rgb(38, 50, 76),
                row_sel_bg: Color32::from_rgb(38, 72, 130),
                row_sel_accent: Color32::from_rgb(96, 165, 250),
                row_h_line: Color32::from_rgb(40, 48, 66),
                text_normal: Color32::from_rgb(224, 232, 244),
                text_muted: Color32::from_rgb(140, 156, 182),
                text_changed: Color32::from_rgb(82, 232, 154),
                changed_cell_bg: Color32::from_rgb(20, 52, 42),
                drop_card_bg: Color32::from_rgb(29, 37, 54),
                drop_card_border: Color32::from_rgb(70, 98, 154),
                drop_icon: Color32::from_rgb(104, 170, 255),
                drop_overlay_bg: Color32::from_rgba_unmultiplied(59, 130, 246, 38),
                drop_overlay_border: Color32::from_rgb(96, 165, 250),
                sig_bg: Color32::from_rgb(42, 36, 24),
                sig_border: Color32::from_rgb(232, 182, 62),
                sig_shadow: Color32::from_rgba_unmultiplied(0, 0, 0, 90),
                sig_bell: Color32::from_rgb(252, 204, 68),
                sig_prefix: Color32::from_rgb(214, 194, 148),
                sig_name: Color32::from_rgb(255, 224, 128),
                sig_name_shadow: Color32::from_rgba_unmultiplied(0, 0, 0, 130),
                theme_toggle_bg: Color32::from_rgb(56, 48, 28),
                theme_toggle_hover: Color32::from_rgb(74, 62, 34),
                theme_toggle_border: Color32::from_rgb(198, 152, 48),
                theme_toggle_icon: Color32::from_rgb(252, 204, 68),
                theme_toggle_text: Color32::from_rgb(255, 238, 186),
                folder_icon: Color32::from_rgb(251, 191, 36),
                file_icon: Color32::from_rgb(148, 163, 184),
                modal_backdrop: Color32::from_rgba_unmultiplied(0, 0, 0, 135),
            }
        }
    }
}

fn build_visuals(dark_mode: bool) -> egui::Visuals {
    let pal = AppPalette::for_mode(dark_mode);
    let mut v = if dark_mode {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    v.panel_fill = pal.canvas_bg;
    v.window_fill = if dark_mode {
        Color32::from_rgb(28, 35, 50)
    } else {
        Color32::WHITE
    };
    v.window_stroke = Stroke::new(1.0_f32, pal.table_border);
    v.window_rounding = Rounding::same(10.0);
    v.window_shadow = egui::epaint::Shadow {
        offset: Vec2::new(0.0, 6.0),
        blur: 18.0,
        spread: 0.0,
        color: Color32::from_rgba_unmultiplied(0, 0, 0, if dark_mode { 110 } else { 36 }),
    };
    v.menu_rounding = Rounding::same(8.0);
    v.popup_shadow = egui::epaint::Shadow {
        offset: Vec2::new(0.0, 4.0),
        blur: 12.0,
        spread: 0.0,
        color: Color32::from_rgba_unmultiplied(0, 0, 0, if dark_mode { 95 } else { 28 }),
    };
    v.faint_bg_color = pal.row_odd_bg;
    v.extreme_bg_color = if dark_mode {
        Color32::from_rgb(17, 22, 32)
    } else {
        Color32::from_rgb(248, 250, 254)
    };
    v.selection.bg_fill = if dark_mode {
        Color32::from_rgb(45, 110, 240)
    } else {
        Color32::from_rgb(37, 99, 235)
    };
    v.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.hyperlink_color = pal.topbar_accent;

    let wr = Rounding::same(6.0);
    v.widgets.noninteractive.bg_fill = pal.canvas_bg;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, pal.topbar_border);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, pal.text_normal);
    v.widgets.noninteractive.rounding = wr;

    v.widgets.inactive.bg_fill = if dark_mode {
        Color32::from_rgb(38, 48, 68)
    } else {
        Color32::from_rgb(241, 245, 251)
    };
    v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, pal.table_border);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, pal.text_normal);
    v.widgets.inactive.rounding = wr;

    v.widgets.hovered.bg_fill = if dark_mode {
        Color32::from_rgb(48, 64, 96)
    } else {
        Color32::from_rgb(224, 236, 255)
    };
    v.widgets.hovered.weak_bg_fill = if dark_mode {
        Color32::from_rgb(44, 58, 86)
    } else {
        Color32::from_rgb(228, 238, 255)
    };
    v.widgets.hovered.bg_stroke = Stroke::new(1.2_f32, pal.topbar_accent);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, pal.brand_text);
    v.widgets.hovered.rounding = wr;

    v.widgets.active.bg_fill = if dark_mode {
        Color32::from_rgb(56, 78, 122)
    } else {
        Color32::from_rgb(200, 222, 255)
    };
    v.widgets.active.bg_stroke = Stroke::new(1.4_f32, pal.topbar_accent);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, pal.brand_text);
    v.widgets.active.rounding = wr;

    v
}

pub fn apply_theme(ctx: &egui::Context, dark_mode: bool) {
    ctx.set_visuals_of(egui::Theme::Light, build_visuals(false));
    ctx.set_visuals_of(egui::Theme::Dark, build_visuals(true));

    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        ctx.style_mut_of(theme, |style| {
            style.spacing.button_padding = Vec2::new(10.0, 5.0);
            style.spacing.item_spacing = Vec2::new(6.0, 5.0);
            style.spacing.window_margin = egui::Margin::same(14.0);
            style.spacing.menu_margin = egui::Margin::same(6.0);
        });
    }

    ctx.options_mut(|opt| {
        opt.theme_preference = if dark_mode {
            egui::ThemePreference::Dark
        } else {
            egui::ThemePreference::Light
        };
    });
    ctx.request_repaint();
}
