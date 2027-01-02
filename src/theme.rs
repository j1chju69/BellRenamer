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

    let base_candidates = [
        ("malgun", "C:\\Windows\\Fonts\\malgun.ttf"),
        ("segoeui", "C:\\Windows\\Fonts\\segoeui.ttf"),
    ];
    let mut base_font_name: Option<String> = None;
    for (name, path) in base_candidates {
        if let Ok(data) = fs::read(path) {
            fonts
                .font_data
                .insert(name.to_owned(), FontData::from_owned(data));
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(0, name.to_owned());
            fonts
                .families
                .entry(FontFamily::Monospace)
                .or_default()
                .insert(0, name.to_owned());
            base_font_name = Some(name.to_owned());
            break;
        }
    }

    // eframe 내장 default_fonts 비활성화 시 기호(×, · 등) 누락 방지용 런타임 심볼 폴백
    let sym_loaded = if let Ok(data) = fs::read("C:\\Windows\\Fonts\\seguisym.ttf") {
        fonts
            .font_data
            .insert("seguisym".to_owned(), FontData::from_owned(data));
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .push("seguisym".to_owned());
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .push("seguisym".to_owned());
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
    if let Some(ref base) = base_font_name {
        bold_entry.push(base.clone());
    }
    if sym_loaded && !bold_entry.iter().any(|f| f == "seguisym") {
        bold_entry.push("seguisym".to_owned());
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
    if let Some(ref base) = base_font_name {
        sig_entry.push(base.clone());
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
    PathOp,
    Neutral,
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
    pub fn palette(self, dark_mode: bool) -> ButtonPalette {
        if dark_mode {
            // Obsidian Mono (Dark Default)
            match self {
                ButtonTone::PrimaryApply => ButtonPalette {
                    bg: Color32::from_rgb(236, 238, 242),
                    bg_hover: Color32::WHITE,
                    bg_active: Color32::from_rgb(212, 216, 224),
                    border: Color32::from_rgb(236, 238, 242),
                    border_hover: Color32::WHITE,
                    icon: Color32::from_rgb(17, 18, 20),
                    text: Color32::from_rgb(17, 18, 20),
                    is_solid: true,
                },
                ButtonTone::UndoCancel | ButtonTone::Neutral => ButtonPalette {
                    bg: Color32::TRANSPARENT,
                    bg_hover: Color32::from_rgb(30, 32, 38),
                    bg_active: Color32::from_rgb(38, 41, 50),
                    border: Color32::from_rgb(46, 49, 56),
                    border_hover: Color32::from_rgb(74, 79, 92),
                    icon: Color32::from_rgb(154, 160, 174),
                    text: Color32::from_rgb(236, 238, 242),
                    is_solid: false,
                },
                ButtonTone::PathOp => ButtonPalette {
                    // 폴더 이름 변경 선택 카드 (절제된 브래스 골드)
                    bg: Color32::from_rgb(28, 27, 22),
                    bg_hover: Color32::from_rgb(38, 35, 25),
                    bg_active: Color32::from_rgb(46, 42, 28),
                    border: Color32::from_rgb(91, 76, 42),
                    border_hover: Color32::from_rgb(212, 168, 83),
                    icon: Color32::from_rgb(212, 168, 83),
                    text: Color32::from_rgb(236, 238, 242),
                    is_solid: false,
                },
                ButtonTone::TextEdit => ButtonPalette {
                    // 폴더 내 파일 추가 선택 카드 (차분한 슬레이트 모노)
                    bg: Color32::from_rgb(26, 28, 33),
                    bg_hover: Color32::from_rgb(35, 38, 46),
                    bg_active: Color32::from_rgb(44, 48, 58),
                    border: Color32::from_rgb(53, 57, 68),
                    border_hover: Color32::from_rgb(110, 117, 133),
                    icon: Color32::from_rgb(196, 201, 212),
                    text: Color32::from_rgb(236, 238, 242),
                    is_solid: false,
                },
            }
        } else {
            // Matching Minimal Warm-Paper Mono (Light Mode)
            match self {
                ButtonTone::PrimaryApply => ButtonPalette {
                    bg: Color32::from_rgb(20, 21, 24),
                    bg_hover: Color32::from_rgb(38, 40, 46),
                    bg_active: Color32::from_rgb(10, 11, 13),
                    border: Color32::from_rgb(20, 21, 24),
                    border_hover: Color32::from_rgb(38, 40, 46),
                    icon: Color32::WHITE,
                    text: Color32::WHITE,
                    is_solid: true,
                },
                ButtonTone::UndoCancel | ButtonTone::Neutral => ButtonPalette {
                    bg: Color32::TRANSPARENT,
                    bg_hover: Color32::from_rgb(236, 238, 242),
                    bg_active: Color32::from_rgb(224, 227, 234),
                    border: Color32::from_rgb(214, 217, 224),
                    border_hover: Color32::from_rgb(168, 174, 186),
                    icon: Color32::from_rgb(90, 96, 110),
                    text: Color32::from_rgb(28, 30, 36),
                    is_solid: false,
                },
                ButtonTone::PathOp => ButtonPalette {
                    bg: Color32::from_rgb(251, 247, 236),
                    bg_hover: Color32::from_rgb(245, 236, 214),
                    bg_active: Color32::from_rgb(238, 226, 194),
                    border: Color32::from_rgb(214, 190, 134),
                    border_hover: Color32::from_rgb(168, 123, 36),
                    icon: Color32::from_rgb(168, 123, 36),
                    text: Color32::from_rgb(28, 30, 36),
                    is_solid: false,
                },
                ButtonTone::TextEdit => ButtonPalette {
                    bg: Color32::from_rgb(246, 247, 249),
                    bg_hover: Color32::from_rgb(236, 238, 242),
                    bg_active: Color32::from_rgb(226, 229, 235),
                    border: Color32::from_rgb(208, 212, 220),
                    border_hover: Color32::from_rgb(138, 144, 158),
                    icon: Color32::from_rgb(70, 76, 90),
                    text: Color32::from_rgb(28, 30, 36),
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
    pub accent: Color32,
    pub brand_text: Color32,
    pub side_panel_bg: Color32,
    pub side_panel_border: Color32,
    pub rail_hover_bg: Color32,
    pub rail_active_bg: Color32,
    pub rail_icon: Color32,
    pub rail_text: Color32,
    pub rail_text_hover: Color32,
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
        if dark_mode {
            // Obsidian Mono (Default Dark)
            Self {
                canvas_bg: Color32::from_rgb(14, 15, 17),
                topbar_bg: Color32::from_rgb(20, 21, 24),
                topbar_border: Color32::from_rgb(34, 36, 41),
                accent: Color32::from_rgb(212, 168, 83),
                brand_text: Color32::from_rgb(236, 238, 242),
                side_panel_bg: Color32::from_rgb(20, 21, 24),
                side_panel_border: Color32::from_rgb(34, 36, 41),
                rail_hover_bg: Color32::from_rgb(30, 32, 38),
                rail_active_bg: Color32::from_rgb(38, 41, 49),
                rail_icon: Color32::from_rgb(138, 144, 158),
                rail_text: Color32::from_rgb(174, 180, 192),
                rail_text_hover: Color32::from_rgb(236, 238, 242),
                section_rule: Color32::from_rgb(29, 31, 36),
                statusbar_bg: Color32::from_rgb(17, 18, 20),
                statusbar_border: Color32::from_rgb(34, 36, 41),
                status_dot: Color32::from_rgb(212, 168, 83),
                status_text: Color32::from_rgb(168, 174, 186),
                pill_bg: Color32::from_rgb(23, 25, 29),
                pill_border: Color32::from_rgb(38, 41, 48),
                pill_text: Color32::from_rgb(160, 165, 177),
                changed_pill_bg: Color32::from_rgb(28, 26, 18),
                changed_pill_border: Color32::from_rgb(91, 76, 42),
                changed_pill_text: Color32::from_rgb(226, 186, 106),
                table_bg: Color32::from_rgb(17, 18, 20),
                table_border: Color32::from_rgb(34, 36, 41),
                header_bg: Color32::from_rgb(23, 25, 29),
                header_text: Color32::from_rgb(160, 165, 177),
                header_border: Color32::from_rgb(38, 41, 48),
                col_divider_header: Color32::from_rgb(42, 45, 52),
                col_divider_body: Color32::from_rgb(29, 31, 36),
                col_divider_hover: Color32::from_rgb(212, 168, 83),
                row_even_bg: Color32::from_rgb(17, 18, 20),
                row_odd_bg: Color32::from_rgb(20, 21, 25),
                row_hover_bg: Color32::from_rgb(29, 31, 37),
                row_sel_bg: Color32::from_rgb(34, 36, 43),
                row_sel_accent: Color32::from_rgb(212, 168, 83),
                row_h_line: Color32::from_rgb(29, 31, 36),
                text_normal: Color32::from_rgb(236, 238, 242),
                text_muted: Color32::from_rgb(104, 109, 120),
                text_changed: Color32::from_rgb(226, 186, 106),
                changed_cell_bg: Color32::from_rgba_unmultiplied(212, 168, 83, 20),
                drop_card_bg: Color32::from_rgb(20, 21, 25),
                drop_card_border: Color32::from_rgb(46, 49, 58),
                drop_icon: Color32::from_rgb(212, 168, 83),
                drop_overlay_bg: Color32::from_rgba_unmultiplied(212, 168, 83, 24),
                drop_overlay_border: Color32::from_rgb(212, 168, 83),
                sig_bg: Color32::from_rgb(23, 22, 18),
                sig_border: Color32::from_rgba_unmultiplied(212, 168, 83, 95),
                sig_shadow: Color32::from_rgba_unmultiplied(0, 0, 0, 70),
                sig_bell: Color32::from_rgb(212, 168, 83),
                sig_prefix: Color32::from_rgb(126, 132, 146),
                sig_name: Color32::from_rgb(240, 213, 154),
                sig_name_shadow: Color32::from_rgba_unmultiplied(0, 0, 0, 120),
                theme_toggle_bg: Color32::from_rgb(26, 28, 33),
                theme_toggle_hover: Color32::from_rgb(35, 38, 46),
                theme_toggle_border: Color32::from_rgb(46, 49, 56),
                theme_toggle_icon: Color32::from_rgb(180, 186, 198),
                theme_toggle_text: Color32::from_rgb(196, 201, 212),
                folder_icon: Color32::from_rgb(212, 168, 83),
                file_icon: Color32::from_rgb(126, 132, 146),
                modal_backdrop: Color32::from_rgba_unmultiplied(6, 7, 9, 175),
            }
        } else {
            // Matching Minimal Warm-Paper Mono (Light Mode)
            Self {
                canvas_bg: Color32::from_rgb(245, 246, 248),
                topbar_bg: Color32::from_rgb(252, 252, 253),
                topbar_border: Color32::from_rgb(220, 223, 230),
                accent: Color32::from_rgb(168, 123, 36),
                brand_text: Color32::from_rgb(20, 21, 24),
                side_panel_bg: Color32::from_rgb(249, 250, 251),
                side_panel_border: Color32::from_rgb(220, 223, 230),
                rail_hover_bg: Color32::from_rgb(234, 236, 241),
                rail_active_bg: Color32::from_rgb(224, 227, 234),
                rail_icon: Color32::from_rgb(106, 112, 126),
                rail_text: Color32::from_rgb(56, 61, 72),
                rail_text_hover: Color32::from_rgb(17, 18, 20),
                section_rule: Color32::from_rgb(226, 228, 234),
                statusbar_bg: Color32::from_rgb(250, 251, 252),
                statusbar_border: Color32::from_rgb(220, 223, 230),
                status_dot: Color32::from_rgb(168, 123, 36),
                status_text: Color32::from_rgb(72, 78, 90),
                pill_bg: Color32::from_rgb(238, 240, 244),
                pill_border: Color32::from_rgb(214, 217, 224),
                pill_text: Color32::from_rgb(66, 72, 84),
                changed_pill_bg: Color32::from_rgb(251, 247, 236),
                changed_pill_border: Color32::from_rgb(214, 190, 134),
                changed_pill_text: Color32::from_rgb(142, 96, 14),
                table_bg: Color32::WHITE,
                table_border: Color32::from_rgb(214, 217, 224),
                header_bg: Color32::from_rgb(243, 244, 247),
                header_text: Color32::from_rgb(78, 84, 96),
                header_border: Color32::from_rgb(214, 217, 224),
                col_divider_header: Color32::from_rgb(206, 210, 218),
                col_divider_body: Color32::from_rgb(232, 234, 238),
                col_divider_hover: Color32::from_rgb(168, 123, 36),
                row_even_bg: Color32::WHITE,
                row_odd_bg: Color32::from_rgb(249, 250, 251),
                row_hover_bg: Color32::from_rgb(240, 242, 246),
                row_sel_bg: Color32::from_rgb(236, 233, 225),
                row_sel_accent: Color32::from_rgb(168, 123, 36),
                row_h_line: Color32::from_rgb(232, 234, 238),
                text_normal: Color32::from_rgb(24, 26, 31),
                text_muted: Color32::from_rgb(112, 118, 130),
                text_changed: Color32::from_rgb(150, 100, 16),
                changed_cell_bg: Color32::from_rgb(252, 248, 238),
                drop_card_bg: Color32::from_rgb(250, 251, 252),
                drop_card_border: Color32::from_rgb(206, 210, 218),
                drop_icon: Color32::from_rgb(168, 123, 36),
                drop_overlay_bg: Color32::from_rgba_unmultiplied(168, 123, 36, 20),
                drop_overlay_border: Color32::from_rgb(168, 123, 36),
                sig_bg: Color32::from_rgb(251, 248, 240),
                sig_border: Color32::from_rgb(212, 188, 132),
                sig_shadow: Color32::from_rgba_unmultiplied(0, 0, 0, 16),
                sig_bell: Color32::from_rgb(168, 123, 36),
                sig_prefix: Color32::from_rgb(118, 112, 98),
                sig_name: Color32::from_rgb(38, 34, 26),
                sig_name_shadow: Color32::from_rgba_unmultiplied(212, 188, 132, 48),
                theme_toggle_bg: Color32::from_rgb(244, 245, 248),
                theme_toggle_hover: Color32::from_rgb(234, 236, 241),
                theme_toggle_border: Color32::from_rgb(214, 217, 224),
                theme_toggle_icon: Color32::from_rgb(80, 86, 98),
                theme_toggle_text: Color32::from_rgb(48, 52, 62),
                folder_icon: Color32::from_rgb(168, 123, 36),
                file_icon: Color32::from_rgb(118, 124, 136),
                modal_backdrop: Color32::from_rgba_unmultiplied(17, 18, 22, 96),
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
        Color32::from_rgb(22, 23, 27)
    } else {
        Color32::WHITE
    };
    v.window_stroke = Stroke::new(1.0_f32, pal.table_border);
    v.window_rounding = Rounding::same(10.0);
    v.window_shadow = egui::epaint::Shadow {
        offset: Vec2::new(0.0, 8.0),
        blur: 22.0,
        spread: 0.0,
        color: Color32::from_rgba_unmultiplied(0, 0, 0, if dark_mode { 140 } else { 34 }),
    };
    v.menu_rounding = Rounding::same(8.0);
    v.popup_shadow = egui::epaint::Shadow {
        offset: Vec2::new(0.0, 4.0),
        blur: 14.0,
        spread: 0.0,
        color: Color32::from_rgba_unmultiplied(0, 0, 0, if dark_mode { 120 } else { 24 }),
    };
    v.faint_bg_color = pal.row_odd_bg;
    v.extreme_bg_color = if dark_mode {
        Color32::from_rgb(14, 15, 17)
    } else {
        Color32::from_rgb(246, 247, 249)
    };
    v.selection.bg_fill = if dark_mode {
        Color32::from_rgb(236, 238, 242)
    } else {
        Color32::from_rgb(20, 21, 24)
    };
    v.selection.stroke = Stroke::new(
        1.0_f32,
        if dark_mode {
            Color32::from_rgb(17, 18, 20)
        } else {
            Color32::WHITE
        },
    );
    v.hyperlink_color = pal.accent;

    let wr = Rounding::same(6.0);
    v.widgets.noninteractive.bg_fill = pal.canvas_bg;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, pal.topbar_border);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, pal.text_normal);
    v.widgets.noninteractive.rounding = wr;

    v.widgets.inactive.bg_fill = if dark_mode {
        Color32::from_rgb(30, 32, 38)
    } else {
        Color32::from_rgb(240, 242, 246)
    };
    v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, pal.table_border);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, pal.rail_text);
    v.widgets.inactive.rounding = wr;

    v.widgets.hovered.bg_fill = pal.rail_hover_bg;
    v.widgets.hovered.weak_bg_fill = pal.rail_hover_bg;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, pal.accent);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, pal.text_normal);
    v.widgets.hovered.rounding = wr;

    v.widgets.active.bg_fill = pal.rail_active_bg;
    v.widgets.active.bg_stroke = Stroke::new(1.2_f32, pal.accent);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, pal.text_normal);
    v.widgets.active.rounding = wr;

    v
}

pub fn apply_theme(ctx: &egui::Context, dark_mode: bool) {
    ctx.set_visuals_of(egui::Theme::Light, build_visuals(false));
    ctx.set_visuals_of(egui::Theme::Dark, build_visuals(true));

    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        ctx.style_mut_of(theme, |style| {
            style.spacing.button_padding = Vec2::new(10.0, 5.0);
            style.spacing.item_spacing = Vec2::new(6.0, 4.0);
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
