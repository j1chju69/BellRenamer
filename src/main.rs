#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod icons;
mod theme;

use chrono::{DateTime, Local};
use eframe::egui;
use icons::IconKind;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use theme::{AppPalette, ButtonTone};

const APP_ICON_RGBA: &[u8] = include_bytes!("../assets/icon_64.rgba");

fn load_app_icon() -> Arc<egui::IconData> {
    Arc::new(egui::IconData {
        rgba: APP_ICON_RGBA.to_vec(),
        width: 64,
        height: 64,
    })
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("BellRenamer")
            .with_icon(load_app_icon())
            .with_inner_size([1080.0, 700.0])
            .with_min_inner_size([840.0, 560.0]),
        ..Default::default()
    };

    eframe::run_native(
        "BellRenamer",
        options,
        Box::new(|cc| {
            theme::setup_fonts(&cc.egui_ctx);
            let mut app = BellRenamerApp::default();
            theme::apply_theme(&cc.egui_ctx, app.dark_mode);
            let cli_paths: Vec<PathBuf> = std::env::args_os()
                .skip(1)
                .map(PathBuf::from)
                .collect();
            if !cli_paths.is_empty() {
                app.handle_incoming_paths(cli_paths);
            }
            Ok(Box::new(app))
        }),
    )
}

fn split_stem_ext(name: &str) -> (&str, &str) {
    match name.rfind('.') {
        Some(idx) if idx > 0 => (&name[..idx], &name[idx..]),
        _ => (name, ""),
    }
}

fn format_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.2} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{} B", bytes)
    }
}

fn format_system_time(st: Result<std::time::SystemTime, std::io::Error>) -> String {
    match st {
        Ok(t) => {
            let dt: DateTime<Local> = DateTime::from(t);
            dt.format("%Y-%m-%d %H:%M:%S").to_string()
        }
        Err(_) => "-".to_string(),
    }
}

#[derive(Clone)]
struct FileItem {
    orig_dir: PathBuf,
    orig_name: String,
    new_dir: PathBuf,
    new_name: String,
    is_dir: bool,
    file_size: u64,
    modified_str: String,
    created_str: String,
}

impl FileItem {
    fn from_path(path: PathBuf, allow_dir: bool) -> Option<Self> {
        let is_dir = path.is_dir();
        if is_dir && !allow_dir {
            return None;
        }
        if !is_dir && !path.is_file() {
            return None;
        }
        let orig_name = path.file_name()?.to_str()?.to_string();
        let orig_dir = path.parent().unwrap_or_else(|| Path::new("")).to_path_buf();
        let (file_size, modified_str, created_str) = match fs::metadata(&path) {
            Ok(meta) => (
                if is_dir { 0 } else { meta.len() },
                format_system_time(meta.modified()),
                format_system_time(meta.created()),
            ),
            Err(_) => (0, "-".to_string(), "-".to_string()),
        };

        Some(Self {
            new_dir: orig_dir.clone(),
            new_name: orig_name.clone(),
            orig_dir,
            orig_name,
            is_dir,
            file_size,
            modified_str,
            created_str,
        })
    }

    fn split_name(&self) -> (&str, &str) {
        if self.is_dir {
            (self.new_name.as_str(), "")
        } else {
            split_stem_ext(&self.new_name)
        }
    }

    fn orig_full_path(&self) -> PathBuf {
        self.orig_dir.join(&self.orig_name)
    }

    fn new_full_path(&self) -> PathBuf {
        self.new_dir.join(&self.new_name)
    }

    fn is_changed(&self) -> bool {
        self.orig_name != self.new_name || self.orig_dir != self.new_dir
    }
}

#[derive(PartialEq, Clone, Copy)]
enum PositionMode {
    Start,
    End,
    Index,
    BeforeAnchor,
    AfterAnchor,
}

#[derive(PartialEq, Clone, Copy)]
enum PadTarget {
    All,
    First,
    Last,
}

#[derive(PartialEq, Clone, Copy)]
enum ActiveDialog {
    None,
    Replace,
    MoveText,
    AddPrefix,
    AddSuffix,
    InsertAt,
    DeletePos,
    DeleteEnclosed,
    PadDigits,
    Numbering,
    FolderNameFront,
    FolderNameBack,
    AddExt,
    ChangeExt,
    DirectEdit,
    FolderDropChoice,
    About,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TableCol {
    OrigName = 0,
    NewName = 1,
    FilePath = 2,
    FileSize = 3,
    Modified = 4,
    Created = 5,
}

impl TableCol {
    fn title(self) -> &'static str {
        match self {
            TableCol::OrigName => "현재이름",
            TableCol::NewName => "바꿀이름",
            TableCol::FilePath => "파일위치",
            TableCol::FileSize => "파일크기",
            TableCol::Modified => "변경시각",
            TableCol::Created => "생성시각",
        }
    }

    fn min_width(self) -> f32 {
        match self {
            TableCol::FileSize => 70.0,
            TableCol::Modified | TableCol::Created => 110.0,
            _ => 80.0,
        }
    }
}

struct BellRenamerApp {
    items: Vec<FileItem>,
    selected_idx: Option<usize>,
    sort_asc: bool,
    dark_mode: bool,
    status_msg: String,

    // 보기(V) 옵션
    show_full_path: bool,
    show_file_size: bool,
    show_modified: bool,
    show_created: bool,

    // 각 열의 너비 [현재이름, 바꿀이름, 파일위치, 파일크기, 변경시각, 생성시각]
    col_widths: [f32; 6],

    // 현재 열린 팝업 대화상자
    dialog: ActiveDialog,

    // 대화상자 공통/개별 입력 상태
    preserve_ext: bool,
    pos_mode: PositionMode,
    pos_index: usize,
    anchor_text: String,

    // 문자열 바꾸기
    find_text: String,
    replace_text: String,
    replace_all: bool,

    // 문자열 이동
    move_target: String,

    // 앞/뒤/특정위치 삽입
    affix_text: String,

    // 위치 지우기
    del_start: usize,
    del_count: usize,
    del_to_end: bool,

    // 묶인곳 지우기
    enclose_start: String,
    enclose_end: String,
    enclose_all: bool,

    // 자리수 맞추기
    pad_digits: usize,
    pad_target: PadTarget,

    // 번호 붙이기
    num_start: i64,
    num_step: i64,
    num_digits: usize,
    num_prefix: String,
    num_suffix: String,

    // 경로명 앞/뒤 구분자
    folder_sep: String,

    // 확장자 추가/변경
    ext_input: String,

    // 직접 바꾸기
    direct_edit_text: String,

    // 폴더 드래그 앤 드롭 선택 상태
    pending_dropped_dirs: Vec<PathBuf>,
    include_subfolders: bool,

    // 앱 아이콘 텍스처 캐시
    app_icon_tex: Option<egui::TextureHandle>,
}

impl Default for BellRenamerApp {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            selected_idx: None,
            sort_asc: true,
            dark_mode: false,
            status_msg: "파일을 추가하거나 창으로 드래그 앤 드롭하세요.".to_string(),

            show_full_path: true,
            show_file_size: false,
            show_modified: false,
            show_created: false,

            col_widths: [230.0, 230.0, 260.0, 95.0, 150.0, 150.0],

            dialog: ActiveDialog::None,

            preserve_ext: true,
            pos_mode: PositionMode::Start,
            pos_index: 0,
            anchor_text: String::new(),

            find_text: String::new(),
            replace_text: String::new(),
            replace_all: true,

            move_target: String::new(),
            affix_text: String::new(),

            del_start: 1,
            del_count: 1,
            del_to_end: false,

            enclose_start: "[".to_string(),
            enclose_end: "]".to_string(),
            enclose_all: true,

            pad_digits: 3,
            pad_target: PadTarget::All,

            num_start: 1,
            num_step: 1,
            num_digits: 3,
            num_prefix: String::new(),
            num_suffix: "_".to_string(),

            folder_sep: "_".to_string(),
            ext_input: String::new(),
            direct_edit_text: String::new(),
            pending_dropped_dirs: Vec::new(),
            include_subfolders: true,
            app_icon_tex: None,
        }
    }
}

fn insert_at_pos(
    base: &str,
    text_to_insert: &str,
    pos_mode: PositionMode,
    pos_index: usize,
    anchor_text: &str,
) -> Option<String> {
    match pos_mode {
        PositionMode::Start => Some(format!("{}{}", text_to_insert, base)),
        PositionMode::End => Some(format!("{}{}", base, text_to_insert)),
        PositionMode::Index => {
            let chars: Vec<char> = base.chars().collect();
            let idx = pos_index.min(chars.len());
            let left: String = chars[..idx].iter().collect();
            let right: String = chars[idx..].iter().collect();
            Some(format!("{}{}{}", left, text_to_insert, right))
        }
        PositionMode::BeforeAnchor => {
            if anchor_text.is_empty() {
                return None;
            }
            let pos = base.find(anchor_text)?;
            Some(format!("{}{}{}", &base[..pos], text_to_insert, &base[pos..]))
        }
        PositionMode::AfterAnchor => {
            if anchor_text.is_empty() {
                return None;
            }
            let pos = base.find(anchor_text)?;
            let split = pos + anchor_text.len();
            Some(format!(
                "{}{}{}",
                &base[..split],
                text_to_insert,
                &base[split..]
            ))
        }
    }
}

fn pad_numbers_in_str(s: &str, digits: usize, target: PadTarget) -> String {
    let mut spans: Vec<(usize, usize)> = Vec::new();
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            spans.push((start, i));
        } else {
            i += 1;
        }
    }

    if spans.is_empty() {
        return s.to_string();
    }

    let selected_spans: Vec<(usize, usize)> = match target {
        PadTarget::All => spans,
        PadTarget::First => vec![spans[0]],
        PadTarget::Last => vec![*spans.last().unwrap()],
    };

    let mut out = String::with_capacity(s.len() + 16);
    let mut last = 0;
    for (start, end) in selected_spans {
        out.push_str(&s[last..start]);
        let num_slice = &s[start..end];
        if num_slice.len() < digits {
            for _ in 0..(digits - num_slice.len()) {
                out.push('0');
            }
        }
        out.push_str(num_slice);
        last = end;
    }
    out.push_str(&s[last..]);
    out
}

fn remove_enclosed_str(s: &str, start_delim: &str, end_delim: &str, all: bool) -> String {
    if start_delim.is_empty() || end_delim.is_empty() {
        return s.to_string();
    }
    let mut current = s.to_string();
    loop {
        let Some(s_idx) = current.find(start_delim) else {
            break;
        };
        let search_from = s_idx + start_delim.len();
        let Some(rel_e_idx) = current[search_from..].find(end_delim) else {
            break;
        };
        let e_end = search_from + rel_e_idx + end_delim.len();
        let mut next = String::with_capacity(current.len());
        next.push_str(&current[..s_idx]);
        next.push_str(&current[e_end..]);
        current = next;
        if !all {
            break;
        }
    }
    current
}

fn collect_files_in_dir(dir: &Path, recursive: bool, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
    entries.sort();
    for path in entries {
        if path.is_file() {
            out.push(path);
        } else if recursive && path.is_dir() {
            collect_files_in_dir(&path, true, out);
        }
    }
}

impl BellRenamerApp {
    fn active_columns(&self) -> Vec<TableCol> {
        let mut cols = vec![TableCol::OrigName, TableCol::NewName, TableCol::FilePath];
        if self.show_file_size {
            cols.push(TableCol::FileSize);
        }
        if self.show_modified {
            cols.push(TableCol::Modified);
        }
        if self.show_created {
            cols.push(TableCol::Created);
        }
        cols
    }

    fn add_paths(&mut self, paths: Vec<PathBuf>, allow_dir: bool) -> usize {
        let mut added = 0;
        for p in paths {
            let exists = self.items.iter().any(|it| it.orig_full_path() == p);
            if !exists {
                if let Some(item) = FileItem::from_path(p, allow_dir) {
                    self.items.push(item);
                    added += 1;
                }
            }
        }
        added
    }

    fn handle_incoming_paths(&mut self, paths: Vec<PathBuf>) {
        let mut files = Vec::new();
        let mut dirs = Vec::new();
        for p in paths {
            if p.is_dir() {
                dirs.push(p);
            } else if p.is_file() {
                files.push(p);
            }
        }

        if !files.is_empty() {
            let added = self.add_paths(files, false);
            if added > 0 {
                self.status_msg = format!("{}개 파일 추가됨 (총 {}개)", added, self.items.len());
            }
        }

        if !dirs.is_empty() {
            for d in dirs {
                if !self.pending_dropped_dirs.contains(&d) {
                    self.pending_dropped_dirs.push(d);
                }
            }
            if !self.pending_dropped_dirs.is_empty() {
                self.dialog = ActiveDialog::FolderDropChoice;
            }
        }
    }

    fn exec_folder_drop_as_dirs(&mut self) {
        let dirs = std::mem::take(&mut self.pending_dropped_dirs);
        let added = self.add_paths(dirs, true);
        if added > 0 {
            self.status_msg = format!("{}개 폴더 추가됨 (총 {}개)", added, self.items.len());
        } else {
            self.status_msg = "추가할 새 폴더가 없습니다.".to_string();
        }
        self.dialog = ActiveDialog::None;
    }

    fn exec_folder_drop_as_files(&mut self) {
        let dirs = std::mem::take(&mut self.pending_dropped_dirs);
        let recursive = self.include_subfolders;
        let mut files = Vec::new();
        for d in &dirs {
            collect_files_in_dir(d, recursive, &mut files);
        }
        let added = self.add_paths(files, false);
        if added > 0 {
            self.status_msg = format!(
                "{}개 폴더에서 {}개 파일 추가됨 (총 {}개)",
                dirs.len(),
                added,
                self.items.len()
            );
        } else {
            self.status_msg = format!("선택한 {}개 폴더에 추가할 파일이 없습니다.", dirs.len());
        }
        self.dialog = ActiveDialog::None;
    }

    fn open_add_files_dialog(&mut self) {
        if let Some(paths) = rfd::FileDialog::new().pick_files() {
            self.handle_incoming_paths(paths);
        }
    }

    fn open_add_folders_dialog(&mut self) {
        if let Some(dirs) = rfd::FileDialog::new().pick_folders() {
            self.handle_incoming_paths(dirs);
        }
    }

    fn clear_list(&mut self) {
        self.items.clear();
        self.selected_idx = None;
        self.status_msg = "목록을 비웠습니다.".to_string();
    }

    fn revert_names(&mut self) {
        for item in &mut self.items {
            item.new_name = item.orig_name.clone();
            item.new_dir = item.orig_dir.clone();
        }
        self.status_msg = "바꿀이름과 경로를 원래대로 되돌렸습니다.".to_string();
    }

    fn sort_list(&mut self) {
        if self.sort_asc {
            self.items.sort_by(|a, b| a.orig_name.cmp(&b.orig_name));
            self.status_msg = "목록을 오름차순 정렬했습니다.".to_string();
        } else {
            self.items.sort_by(|a, b| b.orig_name.cmp(&a.orig_name));
            self.status_msg = "목록을 내림차순 정렬했습니다.".to_string();
        }
        self.sort_asc = !self.sort_asc;
        self.selected_idx = None;
    }

    fn move_selected_up(&mut self) {
        if let Some(idx) = self.selected_idx {
            if idx > 0 && idx < self.items.len() {
                self.items.swap(idx, idx - 1);
                self.selected_idx = Some(idx - 1);
            }
        }
    }

    fn move_selected_down(&mut self) {
        if let Some(idx) = self.selected_idx {
            if idx + 1 < self.items.len() {
                self.items.swap(idx, idx + 1);
                self.selected_idx = Some(idx + 1);
            }
        }
    }

    fn open_direct_edit(&mut self) {
        if let Some(idx) = self.selected_idx {
            if let Some(item) = self.items.get(idx) {
                self.direct_edit_text = item.new_name.clone();
                self.dialog = ActiveDialog::DirectEdit;
                return;
            }
        }
        self.status_msg = "직접 바꿀 파일을 목록에서 먼저 선택하세요.".to_string();
    }

    fn apply_actual_rename(&mut self) {
        // 중첩 경로가 있을 때 하위 항목이 상위 폴더보다 먼저 변경되도록 경로 깊이 내림차순으로 정렬
        let mut order: Vec<usize> = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.is_changed())
            .map(|(idx, _)| idx)
            .collect();
        order.sort_by_key(|&idx| {
            std::cmp::Reverse(self.items[idx].orig_full_path().components().count())
        });

        let mut success = 0;
        let mut failed = 0;

        for idx in order {
            let item = &mut self.items[idx];
            let old_path = item.orig_full_path();
            let new_path = item.new_full_path();

            let is_case_only = old_path
                .to_string_lossy()
                .eq_ignore_ascii_case(&new_path.to_string_lossy());

            if !is_case_only && new_path.exists() {
                failed += 1;
                continue;
            }

            if fs::rename(&old_path, &new_path).is_ok() {
                item.orig_name = item.new_name.clone();
                item.orig_dir = item.new_dir.clone();
                success += 1;
            } else {
                failed += 1;
            }
        }

        self.status_msg = if failed == 0 {
            format!("변경 적용 완료: {}개 항목 변경됨", success)
        } else {
            format!(
                "변경 적용 완료: {}개 성공, {}개 실패 (중복 이름 또는 권한 오류)",
                success, failed
            )
        };
    }

    fn copy_new_names_to_clipboard(&mut self) {
        let text = self
            .items
            .iter()
            .map(|i| i.new_name.as_str())
            .collect::<Vec<_>>()
            .join("\r\n");
        if let Ok(mut cb) = arboard::Clipboard::new() {
            if cb.set_text(text).is_ok() {
                self.status_msg = "바꿀이름 목록을 클립보드에 복사했습니다.".to_string();
                return;
            }
        }
        self.status_msg = "클립보드 복사에 실패했습니다.".to_string();
    }

    fn copy_paths_to_clipboard(&mut self) {
        let text = self
            .items
            .iter()
            .map(|i| i.orig_full_path().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("\r\n");
        if let Ok(mut cb) = arboard::Clipboard::new() {
            if cb.set_text(text).is_ok() {
                self.status_msg = "경로목록을 클립보드에 복사했습니다.".to_string();
                return;
            }
        }
        self.status_msg = "클립보드 복사에 실패했습니다.".to_string();
    }

    fn save_new_names_to_file(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name("new_names.txt")
            .add_filter("Text", &["txt"])
            .save_file()
        {
            let text = self
                .items
                .iter()
                .map(|i| i.new_name.as_str())
                .collect::<Vec<_>>()
                .join("\r\n");
            match fs::write(&path, text) {
                Ok(_) => self.status_msg = format!("바꿀이름을 저장했습니다: {}", path.display()),
                Err(_) => self.status_msg = "파일 저장에 실패했습니다.".to_string(),
            }
        }
    }

    fn save_paths_to_file(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name("file_paths.txt")
            .add_filter("Text", &["txt"])
            .save_file()
        {
            let text = self
                .items
                .iter()
                .map(|i| i.orig_full_path().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("\r\n");
            match fs::write(&path, text) {
                Ok(_) => self.status_msg = format!("경로목록을 저장했습니다: {}", path.display()),
                Err(_) => self.status_msg = "파일 저장에 실패했습니다.".to_string(),
            }
        }
    }

    fn load_new_names_from_clipboard(&mut self) {
        if let Ok(mut cb) = arboard::Clipboard::new() {
            if let Ok(text) = cb.get_text() {
                let lines: Vec<&str> = text
                    .lines()
                    .map(|l| l.trim())
                    .filter(|l| !l.is_empty())
                    .collect();
                let count = lines.len().min(self.items.len());
                for i in 0..count {
                    self.items[i].new_name = lines[i].to_string();
                }
                self.status_msg = format!("클립보드에서 {}개의 바꿀이름을 불러왔습니다.", count);
                return;
            }
        }
        self.status_msg = "클립보드에서 텍스트를 읽을 수 없습니다.".to_string();
    }

    fn load_paths_from_clipboard_or_file(&mut self) {
        if let Ok(mut cb) = arboard::Clipboard::new() {
            if let Ok(text) = cb.get_text() {
                let valid_paths: Vec<PathBuf> = text
                    .lines()
                    .map(|l| PathBuf::from(l.trim().trim_matches('"')))
                    .filter(|p| p.is_file() || p.is_dir())
                    .collect();
                if !valid_paths.is_empty() {
                    self.handle_incoming_paths(valid_paths);
                    return;
                }
            }
        }

        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Text", &["txt"])
            .pick_file()
        {
            if let Ok(text) = fs::read_to_string(path) {
                let valid_paths: Vec<PathBuf> = text
                    .lines()
                    .map(|l| PathBuf::from(l.trim().trim_matches('"')))
                    .filter(|p| p.is_file() || p.is_dir())
                    .collect();
                self.handle_incoming_paths(valid_paths);
            }
        }
    }

    // 즉시 실행 기능들
    fn op_clear_names(&mut self) {
        for item in &mut self.items {
            let (_, ext) = item.split_name();
            item.new_name = ext.to_string();
        }
        self.status_msg = "모든 항목의 이름(파일은 확장자 제외)을 지웠습니다.".to_string();
    }

    fn op_keep_numbers_only(&mut self) {
        for item in &mut self.items {
            let (stem, ext) = item.split_name();
            let digits: String = stem.chars().filter(|c| c.is_ascii_digit()).collect();
            item.new_name = format!("{}{}", digits, ext);
        }
        self.status_msg = "이름에서 숫자만 남겼습니다.".to_string();
    }

    fn op_remove_extension(&mut self) {
        for item in &mut self.items {
            if item.is_dir {
                continue;
            }
            let (stem, _) = split_stem_ext(&item.new_name);
            item.new_name = stem.to_string();
        }
        self.status_msg = "모든 파일의 확장자를 삭제했습니다.".to_string();
    }

    fn op_unify_path(&mut self) {
        if let Some(dir) = rfd::FileDialog::new().pick_folder() {
            for item in &mut self.items {
                item.new_dir = dir.clone();
            }
            self.status_msg = format!("모든 항목의 경로를 통일했습니다: {}", dir.display());
        }
    }

    // 팝업 확인 시 실행되는 변환 로직들
    fn exec_replace(&mut self) {
        if self.find_text.is_empty() {
            return;
        }
        for item in &mut self.items {
            if self.preserve_ext {
                let (stem, ext) = item.split_name();
                let new_stem = if self.replace_all {
                    stem.replace(&self.find_text, &self.replace_text)
                } else {
                    stem.replacen(&self.find_text, &self.replace_text, 1)
                };
                item.new_name = format!("{}{}", new_stem, ext);
            } else if self.replace_all {
                item.new_name = item.new_name.replace(&self.find_text, &self.replace_text);
            } else {
                item.new_name = item
                    .new_name
                    .replacen(&self.find_text, &self.replace_text, 1);
            }
        }
        self.status_msg = "문자열 바꾸기를 적용했습니다.".to_string();
    }

    fn exec_move_text(&mut self) {
        if self.move_target.is_empty() {
            return;
        }
        for item in &mut self.items {
            let (stem, ext) = if self.preserve_ext {
                item.split_name()
            } else {
                (item.new_name.as_str(), "")
            };
            if let Some(pos) = stem.find(&self.move_target) {
                let mut remaining = String::with_capacity(stem.len());
                remaining.push_str(&stem[..pos]);
                remaining.push_str(&stem[pos + self.move_target.len()..]);
                if let Some(new_stem) = insert_at_pos(
                    &remaining,
                    &self.move_target,
                    self.pos_mode,
                    self.pos_index,
                    &self.anchor_text,
                ) {
                    item.new_name = format!("{}{}", new_stem, ext);
                }
            }
        }
        self.status_msg = "문자열 이동을 적용했습니다.".to_string();
    }

    fn exec_add_prefix(&mut self) {
        if self.affix_text.is_empty() {
            return;
        }
        for item in &mut self.items {
            item.new_name = format!("{}{}", self.affix_text, item.new_name);
        }
        self.status_msg = "앞이름 붙이기를 적용했습니다.".to_string();
    }

    fn exec_add_suffix(&mut self) {
        if self.affix_text.is_empty() {
            return;
        }
        for item in &mut self.items {
            let (stem, ext) = item.split_name();
            item.new_name = format!("{}{}{}", stem, self.affix_text, ext);
        }
        self.status_msg = "뒷이름 붙이기를 적용했습니다.".to_string();
    }

    fn exec_insert_at(&mut self) {
        if self.affix_text.is_empty() {
            return;
        }
        for item in &mut self.items {
            let (stem, ext) = if self.preserve_ext {
                item.split_name()
            } else {
                (item.new_name.as_str(), "")
            };
            if let Some(new_stem) = insert_at_pos(
                stem,
                &self.affix_text,
                self.pos_mode,
                self.pos_index,
                &self.anchor_text,
            ) {
                item.new_name = format!("{}{}", new_stem, ext);
            }
        }
        self.status_msg = "위치에 문자열 삽입을 적용했습니다.".to_string();
    }

    fn exec_delete_pos(&mut self) {
        let start_zero = self.del_start.saturating_sub(1);
        for item in &mut self.items {
            let (stem, ext) = if self.preserve_ext {
                item.split_name()
            } else {
                (item.new_name.as_str(), "")
            };
            let chars: Vec<char> = stem.chars().collect();
            if start_zero < chars.len() {
                let end_zero = if self.del_to_end {
                    chars.len()
                } else {
                    (start_zero + self.del_count).min(chars.len())
                };
                let mut new_stem = String::new();
                for ch in &chars[..start_zero] {
                    new_stem.push(*ch);
                }
                for ch in &chars[end_zero..] {
                    new_stem.push(*ch);
                }
                item.new_name = format!("{}{}", new_stem, ext);
            }
        }
        self.status_msg = "위치 지우기를 적용했습니다.".to_string();
    }

    fn exec_delete_enclosed(&mut self) {
        if self.enclose_start.is_empty() || self.enclose_end.is_empty() {
            return;
        }
        for item in &mut self.items {
            let (stem, ext) = item.split_name();
            let new_stem =
                remove_enclosed_str(stem, &self.enclose_start, &self.enclose_end, self.enclose_all);
            item.new_name = format!("{}{}", new_stem, ext);
        }
        self.status_msg = "묶인곳 지우기를 적용했습니다.".to_string();
    }

    fn exec_pad_digits(&mut self) {
        for item in &mut self.items {
            let (stem, ext) = item.split_name();
            let new_stem = pad_numbers_in_str(stem, self.pad_digits, self.pad_target);
            item.new_name = format!("{}{}", new_stem, ext);
        }
        self.status_msg = "자리수 맞추기를 적용했습니다.".to_string();
    }

    fn exec_numbering(&mut self) {
        for (i, item) in self.items.iter_mut().enumerate() {
            let (stem, ext) = if self.preserve_ext {
                item.split_name()
            } else {
                (item.new_name.as_str(), "")
            };
            let val = self
                .num_start
                .saturating_add((i as i64).saturating_mul(self.num_step));
            let num_str = if val < 0 {
                format!("-{:0width$}", val.unsigned_abs(), width = self.num_digits)
            } else {
                format!("{:0width$}", val, width = self.num_digits)
            };
            let formatted = format!("{}{}{}", self.num_prefix, num_str, self.num_suffix);
            if let Some(new_stem) = insert_at_pos(
                stem,
                &formatted,
                self.pos_mode,
                self.pos_index,
                &self.anchor_text,
            ) {
                item.new_name = format!("{}{}", new_stem, ext);
            }
        }
        self.status_msg = "번호 붙이기를 적용했습니다.".to_string();
    }

    fn exec_folder_name(&mut self, front: bool) {
        for item in &mut self.items {
            let folder_name = item
                .new_dir
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("");
            if folder_name.is_empty() {
                continue;
            }
            let (stem, ext) = item.split_name();
            item.new_name = if front {
                format!("{}{}{}{}", folder_name, self.folder_sep, stem, ext)
            } else {
                format!("{}{}{}{}", stem, self.folder_sep, folder_name, ext)
            };
        }
        self.status_msg = if front {
            "경로명을 이름 앞에 붙였습니다.".to_string()
        } else {
            "경로명을 이름 뒤에 붙였습니다.".to_string()
        };
    }

    fn exec_add_ext(&mut self) {
        let clean = self.ext_input.trim().trim_start_matches('.');
        if clean.is_empty() {
            return;
        }
        for item in &mut self.items {
            if item.is_dir {
                continue;
            }
            item.new_name = format!("{}.{}", item.new_name, clean);
        }
        self.status_msg = format!("확장자(.{})를 추가했습니다.", clean);
    }

    fn exec_change_ext(&mut self) {
        let clean = self.ext_input.trim().trim_start_matches('.');
        if clean.is_empty() {
            return;
        }
        for item in &mut self.items {
            if item.is_dir {
                continue;
            }
            let (stem, _) = split_stem_ext(&item.new_name);
            item.new_name = format!("{}.{}", stem, clean);
        }
        self.status_msg = format!("확장자를 .{}로 변경했습니다.", clean);
    }

    fn render_position_selector(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label("위치:");
            ui.radio_value(&mut self.pos_mode, PositionMode::Start, "맨 앞");
            ui.radio_value(&mut self.pos_mode, PositionMode::End, "맨 뒤");
            ui.radio_value(&mut self.pos_mode, PositionMode::Index, "글자 위치");
            ui.radio_value(&mut self.pos_mode, PositionMode::BeforeAnchor, "기준문자 앞");
            ui.radio_value(&mut self.pos_mode, PositionMode::AfterAnchor, "기준문자 뒤");
        });

        match self.pos_mode {
            PositionMode::Index => {
                ui.horizontal(|ui| {
                    ui.label("삽입 위치 (0 = 맨 앞):");
                    ui.add(egui::DragValue::new(&mut self.pos_index).speed(0.2));
                });
            }
            PositionMode::BeforeAnchor | PositionMode::AfterAnchor => {
                ui.horizontal(|ui| {
                    ui.label("기준 문자열:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.anchor_text)
                            .hint_text("기준이 될 문자열")
                            .desired_width(200.0),
                    );
                });
            }
            _ => {}
        }
    }

    fn ensure_icon_texture(&mut self, ctx: &egui::Context) -> egui::TextureId {
        if let Some(tex) = &self.app_icon_tex {
            return tex.id();
        }
        let img = egui::ColorImage::from_rgba_unmultiplied([64, 64], APP_ICON_RGBA);
        let tex = ctx.load_texture("app_icon_tex", img, egui::TextureOptions::LINEAR);
        let id = tex.id();
        self.app_icon_tex = Some(tex);
        id
    }

    #[allow(clippy::too_many_arguments)]
    fn render_styled_button(
        ui: &mut egui::Ui,
        label: &str,
        icon: Option<IconKind>,
        tone: ButtonTone,
        dark_mode: bool,
        size: egui::Vec2,
        bold: bool,
    ) -> egui::Response {
        let pal = tone.palette(dark_mode);
        let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);

        if ui.is_rect_visible(rect) {
            let is_pressed = resp.is_pointer_button_down_on();
            let is_hovered = resp.hovered();

            let fill = if is_pressed {
                pal.bg_active
            } else if is_hovered {
                pal.bg_hover
            } else {
                pal.bg
            };
            let border_color = if is_hovered || is_pressed {
                pal.border_hover
            } else {
                pal.border
            };
            let border_w = if is_hovered || is_pressed { 1.4_f32 } else { 1.0_f32 };
            let rounding = egui::Rounding::same(8.0);

            // 솔리드 CTA 버튼은 하단 은은한 그림자로 입체감 강조
            if pal.is_solid && !is_pressed {
                let shadow_rect = rect.translate(egui::vec2(0.0, 1.5));
                let shadow_col = egui::Color32::from_rgba_unmultiplied(
                    0,
                    0,
                    0,
                    if dark_mode { 85 } else { 32 },
                );
                ui.painter().rect_filled(shadow_rect, rounding, shadow_col);
            }

            ui.painter().rect(
                rect,
                rounding,
                fill,
                egui::Stroke::new(border_w, border_color),
            );

            // 솔리드 CTA 상단 얇은 하이라이트 라인
            if pal.is_solid && !is_pressed {
                let hl = egui::Color32::from_rgba_unmultiplied(255, 255, 255, 58);
                ui.painter().line_segment(
                    [
                        egui::pos2(rect.left() + 8.0, rect.top() + 1.5),
                        egui::pos2(rect.right() - 8.0, rect.top() + 1.5),
                    ],
                    egui::Stroke::new(1.0_f32, hl),
                );
            }

            let font_id = if bold {
                theme::font_bold(13.0)
            } else {
                theme::font_regular(12.5)
            };
            let galley = ui
                .painter()
                .layout_no_wrap(label.to_owned(), font_id, pal.text);

            let icon_size = if icon.is_some() { 15.0 } else { 0.0 };
            let gap = if icon.is_some() { 6.0 } else { 0.0 };
            let total_w = icon_size + gap + galley.size().x;
            let start_x = rect.center().x - total_w * 0.5;
            let cy = rect.center().y;

            if let Some(kind) = icon {
                let icon_rect = egui::Rect::from_center_size(
                    egui::pos2(start_x + icon_size * 0.5, cy),
                    egui::vec2(icon_size, icon_size),
                );
                icons::paint_icon(ui.painter(), icon_rect, kind, pal.icon);
            }

            let text_pos = egui::pos2(start_x + icon_size + gap, cy - galley.size().y * 0.5);
            ui.painter().galley(text_pos, galley, pal.text);
        }

        resp
    }

    fn render_theme_toggle(ui: &mut egui::Ui, dark_mode: bool, palette: &AppPalette) -> egui::Response {
        let label = if dark_mode { "라이트" } else { "다크" };
        let icon = if dark_mode {
            IconKind::Sun
        } else {
            IconKind::Moon
        };
        let size = egui::vec2(78.0, 28.0);
        let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);

        if ui.is_rect_visible(rect) {
            let fill = if resp.hovered() {
                palette.theme_toggle_hover
            } else {
                palette.theme_toggle_bg
            };
            ui.painter().rect(
                rect,
                egui::Rounding::same(14.0),
                fill,
                egui::Stroke::new(1.0_f32, palette.theme_toggle_border),
            );
            let galley = ui.painter().layout_no_wrap(
                label.to_owned(),
                theme::font_bold(12.0),
                palette.theme_toggle_text,
            );
            let icon_size = 14.0;
            let gap = 5.0;
            let total_w = icon_size + gap + galley.size().x;
            let start_x = rect.center().x - total_w * 0.5;
            let cy = rect.center().y;
            let icon_rect = egui::Rect::from_center_size(
                egui::pos2(start_x + icon_size * 0.5, cy),
                egui::vec2(icon_size, icon_size),
            );
            icons::paint_icon(ui.painter(), icon_rect, icon, palette.theme_toggle_icon);
            ui.painter().galley(
                egui::pos2(start_x + icon_size + gap, cy - galley.size().y * 0.5),
                galley,
                palette.theme_toggle_text,
            );
        }

        resp
    }

    fn render_section_header(
        ui: &mut egui::Ui,
        title: &str,
        accent: egui::Color32,
        palette: &AppPalette,
    ) {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 20.0), egui::Sense::hover());
        let galley = ui.painter().layout_no_wrap(
            title.to_owned(),
            theme::font_bold(11.0),
            palette.section_text,
        );
        let dot_r = 3.0;
        let gap = 5.0;
        let inner_w = dot_r * 2.0 + gap + galley.size().x;
        let start_x = rect.center().x - inner_w * 0.5;
        let cy = rect.center().y;

        // 좌우 은은한 구분선
        let line_stroke = egui::Stroke::new(1.0_f32, palette.section_rule);
        if start_x - 6.0 > rect.left() + 2.0 {
            ui.painter().line_segment(
                [
                    egui::pos2(rect.left() + 2.0, cy),
                    egui::pos2(start_x - 6.0, cy),
                ],
                line_stroke,
            );
        }
        let end_x = start_x + inner_w;
        if end_x + 6.0 < rect.right() - 2.0 {
            ui.painter().line_segment(
                [
                    egui::pos2(end_x + 6.0, cy),
                    egui::pos2(rect.right() - 2.0, cy),
                ],
                line_stroke,
            );
        }

        ui.painter()
            .circle_filled(egui::pos2(start_x + dot_r, cy), dot_r, accent);
        ui.painter().galley(
            egui::pos2(start_x + dot_r * 2.0 + gap, cy - galley.size().y * 0.5),
            galley,
            palette.section_text,
        );
    }

    fn render_signature_badge(ui: &mut egui::Ui, palette: &AppPalette, large: bool) {
        let prefix_size = if large { 13.5 } else { 12.5 };
        let name_size = if large { 17.5 } else { 15.5 };
        let icon_size = if large { 17.0 } else { 15.0 };
        let pad_x = if large { 14.0 } else { 11.0 };
        let badge_h = if large { 32.0 } else { 28.0 };

        let prefix_galley = ui.painter().layout_no_wrap(
            "Produced by ".to_owned(),
            theme::font_regular(prefix_size),
            palette.sig_prefix,
        );
        let name_galley = ui.painter().layout_no_wrap(
            "Chun Jong-Un".to_owned(),
            theme::font_signature(name_size),
            palette.sig_name,
        );
        let shadow_galley = ui.painter().layout_no_wrap(
            "Chun Jong-Un".to_owned(),
            theme::font_signature(name_size),
            palette.sig_name_shadow,
        );

        let gap_icon = 7.0;
        let total_w = pad_x * 2.0 + icon_size + gap_icon + prefix_galley.size().x + name_galley.size().x;
        let (rect, _) = ui.allocate_exact_size(egui::vec2(total_w, badge_h), egui::Sense::hover());
        let rounding = egui::Rounding::same(badge_h * 0.5);

        // 은은한 배지 그림자
        ui.painter()
            .rect_filled(rect.translate(egui::vec2(0.0, 1.5)), rounding, palette.sig_shadow);
        // 배지 본체 및 골드 테두리
        ui.painter().rect(
            rect,
            rounding,
            palette.sig_bg,
            egui::Stroke::new(1.3_f32, palette.sig_border),
        );

        let cy = rect.center().y;
        let mut cx = rect.left() + pad_x;

        let icon_rect = egui::Rect::from_center_size(
            egui::pos2(cx + icon_size * 0.5, cy),
            egui::vec2(icon_size, icon_size),
        );
        icons::paint_icon(ui.painter(), icon_rect, IconKind::BellSparkle, palette.sig_bell);
        cx += icon_size + gap_icon;

        let prefix_w = prefix_galley.size().x;
        ui.painter().galley(
            egui::pos2(cx, cy - prefix_galley.size().y * 0.5 + 1.0),
            prefix_galley,
            palette.sig_prefix,
        );
        cx += prefix_w;

        let name_pos = egui::pos2(cx, cy - name_galley.size().y * 0.5 - 0.5);
        ui.painter().galley(
            name_pos + egui::vec2(1.0, 1.0),
            shadow_galley,
            palette.sig_name_shadow,
        );
        ui.painter().galley(name_pos, name_galley, palette.sig_name);
    }

    fn render_status_pill(
        ui: &mut egui::Ui,
        text: &str,
        bg: egui::Color32,
        border: egui::Color32,
        fg: egui::Color32,
    ) {
        let galley = ui
            .painter()
            .layout_no_wrap(text.to_owned(), theme::font_bold(11.5), fg);
        let size = egui::vec2(galley.size().x + 16.0, 22.0);
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        ui.painter().rect(
            rect,
            egui::Rounding::same(11.0),
            bg,
            egui::Stroke::new(1.0_f32, border),
        );
        ui.painter().galley(
            egui::pos2(
                rect.center().x - galley.size().x * 0.5,
                rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            fg,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn render_choice_card(
        ui: &mut egui::Ui,
        title: &str,
        subtitle: &str,
        icon: IconKind,
        tone: ButtonTone,
        dark_mode: bool,
        size: egui::Vec2,
    ) -> egui::Response {
        let pal = tone.palette(dark_mode);
        let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);

        if ui.is_rect_visible(rect) {
            let is_pressed = resp.is_pointer_button_down_on();
            let is_hovered = resp.hovered();
            let fill = if is_pressed {
                pal.bg_active
            } else if is_hovered {
                pal.bg_hover
            } else {
                pal.bg
            };
            let border_color = if is_hovered || is_pressed {
                pal.border_hover
            } else {
                pal.border
            };
            let border_w = if is_hovered || is_pressed {
                1.8_f32
            } else {
                1.2_f32
            };
            let rounding = egui::Rounding::same(10.0);

            if !is_pressed {
                let shadow_col = egui::Color32::from_rgba_unmultiplied(
                    0,
                    0,
                    0,
                    if dark_mode { 65 } else { 20 },
                );
                ui.painter()
                    .rect_filled(rect.translate(egui::vec2(0.0, 1.5)), rounding, shadow_col);
            }

            ui.painter().rect(
                rect,
                rounding,
                fill,
                egui::Stroke::new(border_w, border_color),
            );

            let title_galley = ui
                .painter()
                .layout_no_wrap(title.to_owned(), theme::font_bold(13.5), pal.text);
            let sub_color = if dark_mode {
                egui::Color32::from_rgb(186, 198, 220)
            } else {
                egui::Color32::from_rgb(71, 85, 105)
            };
            let sub_galley = ui
                .painter()
                .layout_no_wrap(subtitle.to_owned(), theme::font_regular(11.0), sub_color);

            let icon_size = 16.0;
            let gap = 6.0;
            let top_w = icon_size + gap + title_galley.size().x;
            let top_start_x = rect.center().x - top_w * 0.5;
            let top_cy = rect.center().y - 10.0;

            let icon_rect = egui::Rect::from_center_size(
                egui::pos2(top_start_x + icon_size * 0.5, top_cy),
                egui::vec2(icon_size, icon_size),
            );
            icons::paint_icon(ui.painter(), icon_rect, icon, pal.icon);

            ui.painter().galley(
                egui::pos2(
                    top_start_x + icon_size + gap,
                    top_cy - title_galley.size().y * 0.5,
                ),
                title_galley,
                pal.text,
            );

            let sub_cy = rect.center().y + 12.0;
            ui.painter().galley(
                egui::pos2(
                    rect.center().x - sub_galley.size().x * 0.5,
                    sub_cy - sub_galley.size().y * 0.5,
                ),
                sub_galley,
                sub_color,
            );
        }

        resp
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.wants_keyboard_input() {
            return;
        }

        let (ctrl_o, ctrl_s, ctrl_z, ctrl_l, ctrl_a, ctrl_c, ctrl_x, ctrl_shift_c, ctrl_shift_x, ctrl_v, ctrl_shift_v, esc, up_key, down_key, del_key) =
            ctx.input(|i| {
                let m = i.modifiers;
                (
                    m.ctrl && !m.shift && i.key_pressed(egui::Key::O),
                    m.ctrl && !m.shift && i.key_pressed(egui::Key::S),
                    m.ctrl && !m.shift && i.key_pressed(egui::Key::Z),
                    m.ctrl && !m.shift && i.key_pressed(egui::Key::L),
                    m.ctrl && !m.shift && i.key_pressed(egui::Key::A),
                    m.ctrl && !m.shift && i.key_pressed(egui::Key::C),
                    m.ctrl && !m.shift && i.key_pressed(egui::Key::X),
                    m.ctrl && m.shift && i.key_pressed(egui::Key::C),
                    m.ctrl && m.shift && i.key_pressed(egui::Key::X),
                    m.ctrl && !m.shift && i.key_pressed(egui::Key::V),
                    m.ctrl && m.shift && i.key_pressed(egui::Key::V),
                    i.key_pressed(egui::Key::Escape),
                    i.key_pressed(egui::Key::Comma),
                    i.key_pressed(egui::Key::Period),
                    i.key_pressed(egui::Key::Delete),
                )
            });

        if esc {
            if self.dialog == ActiveDialog::FolderDropChoice {
                self.pending_dropped_dirs.clear();
                self.dialog = ActiveDialog::None;
                self.status_msg = "폴더 추가를 취소했습니다.".to_string();
            } else if self.dialog != ActiveDialog::None {
                self.dialog = ActiveDialog::None;
            } else {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            return;
        }

        if self.dialog == ActiveDialog::FolderDropChoice {
            let (y_key, n_key) = ctx.input(|i| {
                let m = i.modifiers;
                (
                    !m.ctrl && !m.alt && i.key_pressed(egui::Key::Y),
                    !m.ctrl && !m.alt && i.key_pressed(egui::Key::N),
                )
            });
            if y_key {
                self.exec_folder_drop_as_dirs();
            } else if n_key {
                self.exec_folder_drop_as_files();
            }
            return;
        }

        if self.dialog != ActiveDialog::None {
            return;
        }

        if ctrl_o {
            self.open_add_files_dialog();
        } else if ctrl_s {
            self.apply_actual_rename();
        } else if ctrl_z {
            self.revert_names();
        } else if ctrl_l {
            self.clear_list();
        } else if ctrl_a {
            self.sort_list();
        } else if ctrl_shift_c {
            self.copy_paths_to_clipboard();
        } else if ctrl_c {
            self.copy_new_names_to_clipboard();
        } else if ctrl_shift_x {
            self.save_paths_to_file();
        } else if ctrl_x {
            self.save_new_names_to_file();
        } else if ctrl_shift_v {
            self.load_paths_from_clipboard_or_file();
        } else if ctrl_v {
            self.load_new_names_from_clipboard();
        } else if up_key {
            self.move_selected_up();
        } else if down_key {
            self.move_selected_down();
        } else if del_key {
            if let Some(idx) = self.selected_idx {
                if idx < self.items.len() {
                    self.items.remove(idx);
                    self.selected_idx = if self.items.is_empty() {
                        None
                    } else {
                        Some(idx.min(self.items.len() - 1))
                    };
                }
            }
        }
    }

    fn render_resizable_table(&mut self, ui: &mut egui::Ui, palette: &AppPalette) {
        let active_cols = self.active_columns();
        let header_height = 32.0_f32;
        let row_height = 27.0_f32;
        let is_drag_hovering = ui.ctx().input(|i| !i.raw.hovered_files.is_empty());

        let mut open_direct_for: Option<usize> = None;
        let mut active_resize_col: Option<TableCol> = None;
        let mut request_add_files = false;
        let card_rounding = egui::Rounding::same(8.0);
        let dark_mode = self.dark_mode;

        let table_resp = egui::Frame::none()
            .rounding(card_rounding)
            .stroke(egui::Stroke::new(1.0_f32, palette.table_border))
            .fill(palette.table_bg)
            .show(ui, |ui| {
                let avail_size = ui.available_size();
                let sum_col_width: f32 = active_cols
                    .iter()
                    .map(|c| self.col_widths[*c as usize])
                    .sum();
                let table_width = sum_col_width.max(avail_size.x);

                egui::ScrollArea::horizontal()
                    .id_salt("table_h_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);

                        // 1. 고정 헤더 영역 (마우스 드래그로 열 폭 조정 가능)
                        let (header_rect, _) = ui.allocate_exact_size(
                            egui::vec2(table_width, header_height),
                            egui::Sense::hover(),
                        );

                        ui.painter().rect_filled(
                            header_rect,
                            egui::Rounding {
                                nw: 8.0,
                                ne: 8.0,
                                sw: 0.0,
                                se: 0.0,
                            },
                            palette.header_bg,
                        );

                        let mut x = header_rect.left();
                        let header_font = theme::font_bold(12.5);

                        for &col in &active_cols {
                            let w = self.col_widths[col as usize];
                            let cell_rect = egui::Rect::from_min_size(
                                egui::pos2(x, header_rect.top()),
                                egui::vec2(w, header_height),
                            );

                            // 헤더 텍스트 (클리핑 적용)
                            let text_clip = cell_rect
                                .shrink2(egui::vec2(8.0, 0.0))
                                .intersect(ui.clip_rect());
                            ui.painter().with_clip_rect(text_clip).text(
                                egui::pos2(cell_rect.left() + 10.0, cell_rect.center().y),
                                egui::Align2::LEFT_CENTER,
                                col.title(),
                                header_font.clone(),
                                palette.header_text,
                            );

                            let divider_x = x + w;

                            // 마우스 드래그용 리사이즈 핸들 (구분선 양쪽 5px)
                            let handle_rect = egui::Rect::from_min_max(
                                egui::pos2(divider_x - 5.0, header_rect.top()),
                                egui::pos2(divider_x + 5.0, header_rect.bottom()),
                            );
                            let handle_id = ui.id().with(("col_resize_handle", col as usize));
                            let handle_resp =
                                ui.interact(handle_rect, handle_id, egui::Sense::drag());

                            let is_resizing = handle_resp.hovered() || handle_resp.dragged();
                            if is_resizing {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                                active_resize_col = Some(col);
                            }

                            if handle_resp.dragged() {
                                let delta_x = handle_resp.drag_delta().x;
                                let new_w = (self.col_widths[col as usize] + delta_x)
                                    .clamp(col.min_width(), 1200.0);
                                self.col_widths[col as usize] = new_w;
                            }

                            // 헤더 세로 구분선
                            let (line_w, line_color) = if is_resizing {
                                (2.5_f32, palette.col_divider_hover)
                            } else {
                                (1.2_f32, palette.col_divider_header)
                            };
                            ui.painter().line_segment(
                                [
                                    egui::pos2(divider_x, header_rect.top() + 5.0),
                                    egui::pos2(divider_x, header_rect.bottom() - 5.0),
                                ],
                                egui::Stroke::new(line_w, line_color),
                            );

                            x += w;
                        }

                        // 헤더 하단 구분선
                        ui.painter().line_segment(
                            [
                                egui::pos2(header_rect.left(), header_rect.bottom()),
                                egui::pos2(header_rect.right(), header_rect.bottom()),
                            ],
                            egui::Stroke::new(1.5_f32, palette.header_border),
                        );

                        // 2. 본문 데이터 영역 (세로 스크롤)
                        let body_avail_h = ui.available_height().max(100.0);
                        egui::ScrollArea::vertical()
                            .id_salt("table_v_scroll")
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                let content_h =
                                    (self.items.len() as f32 * row_height).max(body_avail_h);
                                let (body_rect, _) = ui.allocate_exact_size(
                                    egui::vec2(table_width, content_h),
                                    egui::Sense::hover(),
                                );

                                // 빈 상태 드래그 앤 드롭 안내 카드
                                if self.items.is_empty() {
                                    let visible_w = avail_size.x.min(table_width);
                                    let center = egui::pos2(
                                        body_rect.left() + visible_w * 0.5,
                                        body_rect.top() + body_avail_h * 0.46,
                                    );
                                    let card_size = egui::vec2(
                                        (visible_w - 48.0).clamp(280.0, 420.0),
                                        210.0,
                                    );
                                    let card_rect = egui::Rect::from_center_size(center, card_size);

                                    ui.painter().rect(
                                        card_rect,
                                        egui::Rounding::same(14.0),
                                        palette.drop_card_bg,
                                        egui::Stroke::new(1.5_f32, palette.drop_card_border),
                                    );

                                    let icon_bg = egui::Rect::from_center_size(
                                        egui::pos2(center.x, card_rect.top() + 56.0),
                                        egui::vec2(60.0, 60.0),
                                    );
                                    ui.painter().circle_filled(
                                        icon_bg.center(),
                                        30.0,
                                        palette.pill_bg,
                                    );
                                    icons::paint_icon(
                                        ui.painter(),
                                        egui::Rect::from_center_size(
                                            icon_bg.center(),
                                            egui::vec2(34.0, 34.0),
                                        ),
                                        IconKind::DropUpload,
                                        palette.drop_icon,
                                    );

                                    ui.painter().text(
                                        egui::pos2(center.x, card_rect.top() + 108.0),
                                        egui::Align2::CENTER_CENTER,
                                        "여기에 파일이나 폴더를 드래그 앤 드롭하세요",
                                        theme::font_bold(15.0),
                                        palette.header_text,
                                    );
                                    ui.painter().text(
                                        egui::pos2(center.x, card_rect.top() + 132.0),
                                        egui::Align2::CENTER_CENTER,
                                        "여러 파일 또는 폴더를 한 번에 추가해 이름을 일괄 변경할 수 있습니다",
                                        theme::font_regular(12.0),
                                        palette.text_muted,
                                    );

                                    let btn_rect = egui::Rect::from_center_size(
                                        egui::pos2(center.x, card_rect.top() + 172.0),
                                        egui::vec2(146.0, 36.0),
                                    );
                                    ui.allocate_new_ui(
                                        egui::UiBuilder::new().max_rect(btn_rect),
                                        |ui| {
                                            if Self::render_styled_button(
                                                ui,
                                                "파일 선택하기",
                                                Some(IconKind::AddFiles),
                                                ButtonTone::AccentBlue,
                                                dark_mode,
                                                egui::vec2(146.0, 36.0),
                                                true,
                                            )
                                            .clicked()
                                            {
                                                request_add_files = true;
                                            }
                                        },
                                    );
                                    return;
                                }

                                let cell_font = theme::font_regular(12.5);
                                let changed_font = theme::font_bold(12.5);

                                // 행 렌더링
                                for (idx, item) in self.items.iter().enumerate() {
                                    let row_top = body_rect.top() + idx as f32 * row_height;
                                    let row_rect = egui::Rect::from_min_size(
                                        egui::pos2(body_rect.left(), row_top),
                                        egui::vec2(table_width, row_height),
                                    );

                                    if !ui.is_rect_visible(row_rect) {
                                        continue;
                                    }

                                    let row_id = ui.id().with(("file_row", idx));
                                    let row_resp =
                                        ui.interact(row_rect, row_id, egui::Sense::click());
                                    if row_resp.clicked() {
                                        self.selected_idx = Some(idx);
                                    }
                                    if row_resp.double_clicked() {
                                        self.selected_idx = Some(idx);
                                        open_direct_for = Some(idx);
                                    }

                                    let is_selected = self.selected_idx == Some(idx);
                                    let is_hovered = row_resp.hovered();
                                    let bg = if is_selected {
                                        palette.row_sel_bg
                                    } else if is_hovered {
                                        palette.row_hover_bg
                                    } else if idx % 2 == 1 {
                                        palette.row_odd_bg
                                    } else {
                                        palette.row_even_bg
                                    };
                                    ui.painter().rect_filled(row_rect, 0.0, bg);

                                    // 각 셀 텍스트 그리기
                                    let mut cx = body_rect.left();
                                    for &col in &active_cols {
                                        let w = self.col_widths[col as usize];
                                        let cell_rect = egui::Rect::from_min_size(
                                            egui::pos2(cx, row_top),
                                            egui::vec2(w, row_height),
                                        );
                                        let clip = cell_rect
                                            .shrink2(egui::vec2(6.0, 0.0))
                                            .intersect(ui.clip_rect());

                                        match col {
                                            TableCol::OrigName => {
                                                let icon_rect = egui::Rect::from_center_size(
                                                    egui::pos2(
                                                        cell_rect.left() + 17.0,
                                                        cell_rect.center().y,
                                                    ),
                                                    egui::vec2(14.0, 14.0),
                                                );
                                                let (icon_kind, icon_color) = if item.is_dir {
                                                    (IconKind::Folder, palette.folder_icon)
                                                } else {
                                                    (IconKind::FileDoc, palette.file_icon)
                                                };
                                                icons::paint_icon(
                                                    &ui.painter().with_clip_rect(clip),
                                                    icon_rect,
                                                    icon_kind,
                                                    icon_color,
                                                );
                                                ui.painter().with_clip_rect(clip).text(
                                                    egui::pos2(
                                                        cell_rect.left() + 30.0,
                                                        cell_rect.center().y,
                                                    ),
                                                    egui::Align2::LEFT_CENTER,
                                                    item.orig_name.as_str(),
                                                    cell_font.clone(),
                                                    palette.text_normal,
                                                );
                                            }
                                            TableCol::NewName => {
                                                let changed = item.is_changed();
                                                if changed && !is_selected {
                                                    ui.painter().rect_filled(
                                                        cell_rect,
                                                        0.0,
                                                        palette.changed_cell_bg,
                                                    );
                                                }
                                                let text_x = if changed {
                                                    ui.painter().with_clip_rect(clip).circle_filled(
                                                        egui::pos2(
                                                            cell_rect.left() + 12.0,
                                                            cell_rect.center().y,
                                                        ),
                                                        3.0,
                                                        palette.text_changed,
                                                    );
                                                    cell_rect.left() + 20.0
                                                } else {
                                                    cell_rect.left() + 10.0
                                                };
                                                let (font, color) = if changed {
                                                    (changed_font.clone(), palette.text_changed)
                                                } else {
                                                    (cell_font.clone(), palette.text_normal)
                                                };
                                                ui.painter().with_clip_rect(clip).text(
                                                    egui::pos2(text_x, cell_rect.center().y),
                                                    egui::Align2::LEFT_CENTER,
                                                    item.new_name.as_str(),
                                                    font,
                                                    color,
                                                );
                                            }
                                            TableCol::FilePath => {
                                                let dir_str = if self.show_full_path {
                                                    item.new_dir.to_string_lossy().into_owned()
                                                } else {
                                                    item.new_dir
                                                        .file_name()
                                                        .and_then(|n| n.to_str())
                                                        .unwrap_or("")
                                                        .to_string()
                                                };
                                                ui.painter().with_clip_rect(clip).text(
                                                    egui::pos2(
                                                        cell_rect.left() + 10.0,
                                                        cell_rect.center().y,
                                                    ),
                                                    egui::Align2::LEFT_CENTER,
                                                    dir_str,
                                                    cell_font.clone(),
                                                    palette.text_muted,
                                                );
                                            }
                                            TableCol::FileSize => {
                                                let (size_text, size_color) = if item.is_dir {
                                                    ("<폴더>".to_string(), palette.folder_icon)
                                                } else {
                                                    (
                                                        format_size(item.file_size),
                                                        palette.text_normal,
                                                    )
                                                };
                                                ui.painter().with_clip_rect(clip).text(
                                                    egui::pos2(
                                                        cell_rect.right() - 10.0,
                                                        cell_rect.center().y,
                                                    ),
                                                    egui::Align2::RIGHT_CENTER,
                                                    size_text,
                                                    cell_font.clone(),
                                                    size_color,
                                                );
                                            }
                                            TableCol::Modified => {
                                                ui.painter().with_clip_rect(clip).text(
                                                    egui::pos2(
                                                        cell_rect.left() + 10.0,
                                                        cell_rect.center().y,
                                                    ),
                                                    egui::Align2::LEFT_CENTER,
                                                    item.modified_str.as_str(),
                                                    cell_font.clone(),
                                                    palette.text_muted,
                                                );
                                            }
                                            TableCol::Created => {
                                                ui.painter().with_clip_rect(clip).text(
                                                    egui::pos2(
                                                        cell_rect.left() + 10.0,
                                                        cell_rect.center().y,
                                                    ),
                                                    egui::Align2::LEFT_CENTER,
                                                    item.created_str.as_str(),
                                                    cell_font.clone(),
                                                    palette.text_muted,
                                                );
                                            }
                                        }

                                        cx += w;
                                    }

                                    // 선택된 행 좌측 블루 액센트 바
                                    if is_selected {
                                        let bar_rect = egui::Rect::from_min_size(
                                            egui::pos2(row_rect.left(), row_rect.top()),
                                            egui::vec2(3.5, row_height),
                                        );
                                        ui.painter().rect_filled(
                                            bar_rect,
                                            0.0,
                                            palette.row_sel_accent,
                                        );
                                    }

                                    // 행 하단 얇은 가로선
                                    ui.painter().line_segment(
                                        [
                                            egui::pos2(row_rect.left(), row_rect.bottom()),
                                            egui::pos2(row_rect.right(), row_rect.bottom()),
                                        ],
                                        egui::Stroke::new(0.75_f32, palette.row_h_line),
                                    );
                                }

                                // 본문 전체 높이를 관통하는 세로 열 구분선 (빈 영역 포함)
                                let mut vx = body_rect.left();
                                for &col in &active_cols {
                                    vx += self.col_widths[col as usize];
                                    let is_active = active_resize_col == Some(col);
                                    let (line_w, line_color) = if is_active {
                                        (2.0_f32, palette.col_divider_hover)
                                    } else {
                                        (1.0_f32, palette.col_divider_body)
                                    };
                                    ui.painter().line_segment(
                                        [
                                            egui::pos2(vx, body_rect.top()),
                                            egui::pos2(vx, body_rect.bottom()),
                                        ],
                                        egui::Stroke::new(line_w, line_color),
                                    );
                                }
                            });
                    });
            });

        // 파일 드래그 오버 시 반투명 블루 드롭 안내 오버레이
        if is_drag_hovering {
            let rect = table_resp.response.rect;
            let painter = ui.painter();
            painter.rect(
                rect.shrink(3.0),
                card_rounding,
                palette.drop_overlay_bg,
                egui::Stroke::new(2.5_f32, palette.drop_overlay_border),
            );
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "여기에 놓아서 파일 또는 폴더 추가",
                theme::font_bold(20.0),
                palette.drop_overlay_border,
            );
        }

        if request_add_files {
            self.open_add_files_dialog();
        }

        if let Some(idx) = open_direct_for {
            if let Some(item) = self.items.get(idx) {
                self.direct_edit_text = item.new_name.clone();
                self.dialog = ActiveDialog::DirectEdit;
            }
        }
    }

    fn render_dialogs(&mut self, ctx: &egui::Context) {
        if self.dialog == ActiveDialog::None {
            return;
        }

        let current_dialog = self.dialog;
        let palette = AppPalette::for_mode(self.dark_mode);
        let dark_mode = self.dark_mode;

        // 모달 뒤 반투명 딤 배경 (배경 클릭 차단)
        let screen_rect = ctx.screen_rect();
        egui::Area::new(egui::Id::new("modal_backdrop_area"))
            .order(egui::Order::Middle)
            .fixed_pos(screen_rect.min)
            .interactable(true)
            .show(ctx, |ui| {
                let (rect, _) = ui.allocate_exact_size(screen_rect.size(), egui::Sense::click());
                ui.painter().rect_filled(rect, 0.0, palette.modal_backdrop);
            });

        let title = match current_dialog {
            ActiveDialog::None => "",
            ActiveDialog::Replace => "문자열 바꾸기",
            ActiveDialog::MoveText => "문자열 이동",
            ActiveDialog::AddPrefix => "앞이름 붙이기",
            ActiveDialog::AddSuffix => "뒷이름 붙이기",
            ActiveDialog::InsertAt => "위치에 문자열 삽입",
            ActiveDialog::DeletePos => "위치 지우기",
            ActiveDialog::DeleteEnclosed => "묶인곳 지우기",
            ActiveDialog::PadDigits => "자리수 맞추기",
            ActiveDialog::Numbering => "번호 붙이기",
            ActiveDialog::FolderNameFront => "경로명 앞에 붙이기",
            ActiveDialog::FolderNameBack => "경로명 뒤에 붙이기",
            ActiveDialog::AddExt => "확장자 추가",
            ActiveDialog::ChangeExt => "확장자 변경",
            ActiveDialog::DirectEdit => "직접 바꾸기",
            ActiveDialog::FolderDropChoice => "폴더 추가 방식 선택",
            ActiveDialog::About => "BellRenamer 정보",
        };

        let mut open = true;
        let mut confirmed = false;
        let mut cancelled = false;
        let mut drop_choice: Option<bool> = None; // Some(true) = 폴더 이름 변경, Some(false) = 폴더 내 파일 추가

        let min_w = if current_dialog == ActiveDialog::FolderDropChoice {
            490.0
        } else {
            360.0
        };

        egui::Window::new(title)
            .order(egui::Order::Foreground)
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.set_min_width(min_w);
                if current_dialog == ActiveDialog::FolderDropChoice {
                    ui.set_max_width(490.0);
                }
                ui.add_space(4.0);

                match current_dialog {
                    ActiveDialog::Replace => {
                        egui::Grid::new("dlg_replace")
                            .num_columns(2)
                            .spacing([8.0, 8.0])
                            .show(ui, |ui| {
                                ui.label("찾을 문자열:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.find_text)
                                        .desired_width(230.0),
                                );
                                ui.end_row();
                                ui.label("바꿀 문자열:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.replace_text)
                                        .hint_text("비워두면 삭제")
                                        .desired_width(230.0),
                                );
                                ui.end_row();
                            });
                        ui.add_space(6.0);
                        ui.checkbox(&mut self.replace_all, "일치하는 모든 문자열 바꾸기");
                        ui.checkbox(&mut self.preserve_ext, "확장자 유지");
                    }
                    ActiveDialog::MoveText => {
                        ui.horizontal(|ui| {
                            ui.label("이동할 문자열:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.move_target)
                                    .hint_text("예: [2026], _최종")
                                    .desired_width(220.0),
                            );
                        });
                        ui.add_space(6.0);
                        self.render_position_selector(ui);
                        ui.add_space(4.0);
                        ui.checkbox(&mut self.preserve_ext, "확장자 유지");
                    }
                    ActiveDialog::AddPrefix => {
                        ui.horizontal(|ui| {
                            ui.label("앞에 붙일 문자열:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.affix_text)
                                    .desired_width(220.0),
                            );
                        });
                    }
                    ActiveDialog::AddSuffix => {
                        ui.horizontal(|ui| {
                            ui.label("뒤에 붙일 문자열 (확장자 앞):");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.affix_text)
                                    .desired_width(200.0),
                            );
                        });
                    }
                    ActiveDialog::InsertAt => {
                        ui.horizontal(|ui| {
                            ui.label("삽입할 문자열:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.affix_text)
                                    .desired_width(220.0),
                            );
                        });
                        ui.add_space(6.0);
                        self.render_position_selector(ui);
                        ui.add_space(4.0);
                        ui.checkbox(&mut self.preserve_ext, "확장자 유지");
                    }
                    ActiveDialog::DeletePos => {
                        ui.horizontal(|ui| {
                            ui.label("시작 위치 (1부터):");
                            ui.add(egui::DragValue::new(&mut self.del_start).range(1..=999));
                            ui.add_space(12.0);
                            ui.label("지울 글자 수:");
                            ui.add_enabled(
                                !self.del_to_end,
                                egui::DragValue::new(&mut self.del_count).range(1..=999),
                            );
                        });
                        ui.add_space(6.0);
                        ui.checkbox(&mut self.del_to_end, "시작 위치부터 끝까지 모두 지우기");
                        ui.checkbox(&mut self.preserve_ext, "확장자 유지");
                    }
                    ActiveDialog::DeleteEnclosed => {
                        ui.horizontal(|ui| {
                            ui.label("시작 문자:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.enclose_start)
                                    .desired_width(60.0),
                            );
                            ui.add_space(12.0);
                            ui.label("끝 문자:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.enclose_end)
                                    .desired_width(60.0),
                            );
                        });
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label("빠른 선택:");
                            if ui.button("[ ... ]").clicked() {
                                self.enclose_start = "[".into();
                                self.enclose_end = "]".into();
                            }
                            if ui.button("( ... )").clicked() {
                                self.enclose_start = "(".into();
                                self.enclose_end = ")".into();
                            }
                            if ui.button("{ ... }").clicked() {
                                self.enclose_start = "{".into();
                                self.enclose_end = "}".into();
                            }
                            if ui.button("< ... >").clicked() {
                                self.enclose_start = "<".into();
                                self.enclose_end = ">".into();
                            }
                        });
                        ui.add_space(6.0);
                        ui.checkbox(&mut self.enclose_all, "모든 묶인 구간 지우기");
                    }
                    ActiveDialog::PadDigits => {
                        ui.horizontal(|ui| {
                            ui.label("맞출 자리수 (0 채움):");
                            ui.add(egui::DragValue::new(&mut self.pad_digits).range(1..=12));
                        });
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label("대상:");
                            ui.radio_value(&mut self.pad_target, PadTarget::All, "모든 숫자");
                            ui.radio_value(&mut self.pad_target, PadTarget::First, "첫 번째 숫자");
                            ui.radio_value(&mut self.pad_target, PadTarget::Last, "마지막 숫자");
                        });
                    }
                    ActiveDialog::Numbering => {
                        egui::Grid::new("dlg_num")
                            .num_columns(4)
                            .spacing([8.0, 6.0])
                            .show(ui, |ui| {
                                ui.label("시작 번호:");
                                ui.add(egui::DragValue::new(&mut self.num_start).speed(0.2));
                                ui.label("증가폭:");
                                ui.add(egui::DragValue::new(&mut self.num_step).speed(0.2));
                                ui.end_row();

                                ui.label("자리수:");
                                ui.add(egui::DragValue::new(&mut self.num_digits).range(1..=10));
                                ui.label("");
                                ui.label("");
                                ui.end_row();

                                ui.label("앞 문자:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.num_prefix)
                                        .desired_width(70.0),
                                );
                                ui.label("뒤 문자:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.num_suffix)
                                        .desired_width(70.0),
                                );
                                ui.end_row();
                            });
                        ui.add_space(6.0);
                        self.render_position_selector(ui);
                        ui.add_space(4.0);
                        ui.checkbox(&mut self.preserve_ext, "확장자 유지");
                    }
                    ActiveDialog::FolderNameFront | ActiveDialog::FolderNameBack => {
                        ui.horizontal(|ui| {
                            ui.label("폴더명과 파일명 사이 구분자:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.folder_sep)
                                    .hint_text("예: _ 또는 공백")
                                    .desired_width(120.0),
                            );
                        });
                    }
                    ActiveDialog::AddExt => {
                        ui.horizontal(|ui| {
                            ui.label("추가할 확장자:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.ext_input)
                                    .hint_text("예: jpg, mp4")
                                    .desired_width(160.0),
                            );
                        });
                    }
                    ActiveDialog::ChangeExt => {
                        ui.horizontal(|ui| {
                            ui.label("변경할 확장자:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.ext_input)
                                    .hint_text("예: png, mkv")
                                    .desired_width(160.0),
                            );
                        });
                    }
                    ActiveDialog::DirectEdit => {
                        ui.label("선택한 파일의 바꿀이름을 직접 입력하세요:");
                        ui.add_space(4.0);
                        ui.add(
                            egui::TextEdit::singleline(&mut self.direct_edit_text)
                                .desired_width(340.0),
                        );
                    }
                    ActiveDialog::FolderDropChoice => {
                        let count = self.pending_dropped_dirs.len();
                        let hero_bg = ButtonTone::PathOp.palette(dark_mode).bg;
                        let hero_border = ButtonTone::PathOp.palette(dark_mode).border;

                        // 상단 안내 헤더
                        ui.horizontal(|ui| {
                            let (badge_rect, _) =
                                ui.allocate_exact_size(egui::vec2(44.0, 44.0), egui::Sense::hover());
                            ui.painter().circle(
                                badge_rect.center(),
                                22.0,
                                hero_bg,
                                egui::Stroke::new(1.2_f32, hero_border),
                            );
                            icons::paint_icon(
                                ui.painter(),
                                egui::Rect::from_center_size(
                                    badge_rect.center(),
                                    egui::vec2(24.0, 24.0),
                                ),
                                IconKind::Folder,
                                palette.folder_icon,
                            );
                            ui.add_space(8.0);
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "폴더 {}개가 드래그되었습니다",
                                        count
                                    ))
                                    .font(theme::font_bold(16.0))
                                    .color(palette.header_text),
                                );
                                ui.add_space(2.0);
                                ui.label(
                                    egui::RichText::new(
                                        "폴더 자체의 이름을 바꿀지, 폴더 안의 파일들을 추가할지 선택하세요.",
                                    )
                                    .font(theme::font_regular(12.0))
                                    .color(palette.text_muted),
                                );
                            });
                        });

                        ui.add_space(10.0);

                        // 드래그된 폴더 목록 미리보기 카드
                        let content_w = 490.0_f32;
                        let list_frame = egui::Frame::none()
                            .rounding(egui::Rounding::same(8.0))
                            .fill(palette.row_odd_bg)
                            .stroke(egui::Stroke::new(1.0_f32, palette.table_border))
                            .inner_margin(egui::Margin::symmetric(10.0, 8.0));
                        list_frame.show(ui, |ui| {
                            ui.set_width(content_w - 22.0);
                            egui::ScrollArea::vertical()
                                .id_salt("folder_drop_preview_scroll")
                                .max_height(112.0)
                                .auto_shrink([false, true])
                                .show(ui, |ui| {
                                    for (i, dir) in self.pending_dropped_dirs.iter().enumerate() {
                                        let name = dir
                                            .file_name()
                                            .and_then(|n| n.to_str())
                                            .unwrap_or("")
                                            .to_string();
                                        let parent = dir
                                            .parent()
                                            .map(|p| p.to_string_lossy().into_owned())
                                            .unwrap_or_default();

                                        ui.horizontal(|ui| {
                                            let (ic_rect, _) = ui.allocate_exact_size(
                                                egui::vec2(16.0, 16.0),
                                                egui::Sense::hover(),
                                            );
                                            icons::paint_icon(
                                                ui.painter(),
                                                egui::Rect::from_center_size(
                                                    ic_rect.center(),
                                                    egui::vec2(14.0, 14.0),
                                                ),
                                                IconKind::Folder,
                                                palette.folder_icon,
                                            );
                                            ui.label(
                                                egui::RichText::new(name)
                                                    .font(theme::font_bold(12.5))
                                                    .color(palette.text_normal),
                                            );
                                            if !parent.is_empty() {
                                                ui.add(
                                                    egui::Label::new(
                                                        egui::RichText::new(parent)
                                                            .font(theme::font_regular(11.0))
                                                            .color(palette.text_muted),
                                                    )
                                                    .truncate(),
                                                );
                                            }
                                        });
                                        if i + 1 < self.pending_dropped_dirs.len() {
                                            ui.add_space(4.0);
                                        }
                                    }
                                });
                        });

                        ui.add_space(8.0);
                        ui.checkbox(
                            &mut self.include_subfolders,
                            "하위 폴더 안의 파일도 모두 포함 (폴더 내 파일 추가 시 적용)",
                        );

                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 10.0;
                            let card_w = (content_w - 10.0) * 0.5;
                            if Self::render_choice_card(
                                ui,
                                "폴더 이름 변경 (Y)",
                                "드래그한 폴더 자체를 목록에 추가",
                                IconKind::Folder,
                                ButtonTone::PathOp,
                                dark_mode,
                                egui::vec2(card_w, 68.0),
                            )
                            .clicked()
                            {
                                drop_choice = Some(true);
                            }
                            if Self::render_choice_card(
                                ui,
                                "폴더 내 파일 추가 (N)",
                                "폴더 안의 파일들을 목록에 추가",
                                IconKind::AddFiles,
                                ButtonTone::TextEdit,
                                dark_mode,
                                egui::vec2(card_w, 68.0),
                            )
                            .clicked()
                            {
                                drop_choice = Some(false);
                            }
                        });
                    }
                    ActiveDialog::About => {
                        let icon_tex = self.ensure_icon_texture(ctx);
                        let palette = AppPalette::for_mode(self.dark_mode);
                        ui.vertical_centered(|ui| {
                            ui.add_space(4.0);
                            ui.image((icon_tex, egui::vec2(56.0, 56.0)));
                            ui.add_space(8.0);
                            ui.label(
                                egui::RichText::new("BellRenamer v0.4.2")
                                    .font(theme::font_bold(20.0))
                                    .color(palette.brand_text),
                            );
                            ui.add_space(2.0);
                            ui.label(
                                egui::RichText::new(
                                    "Rust (eframe / egui) 기반 다기능 일괄 파일 이름 변경기",
                                )
                                .color(palette.status_text),
                            );
                            ui.add_space(10.0);
                            Self::render_signature_badge(ui, &palette, true);
                            ui.add_space(10.0);
                            ui.label(
                                egui::RichText::new(
                                    "파일을 드래그 앤 드롭하거나 상단 [파일 추가]로 목록에 추가한 뒤\n좌/우 기능 버튼으로 이름을 편집하고 [변경 적용]을 누르세요.",
                                )
                                .size(12.0)
                                .color(palette.text_muted),
                            );
                        });
                    }
                    ActiveDialog::None => {}
                }

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if current_dialog == ActiveDialog::FolderDropChoice {
                            if Self::render_styled_button(
                                ui,
                                "취소 (Esc)",
                                None,
                                ButtonTone::Neutral,
                                dark_mode,
                                egui::vec2(96.0, 32.0),
                                false,
                            )
                            .clicked()
                            {
                                cancelled = true;
                            }
                        } else if current_dialog == ActiveDialog::About {
                            if Self::render_styled_button(
                                ui,
                                "닫기",
                                None,
                                ButtonTone::AccentBlue,
                                dark_mode,
                                egui::vec2(84.0, 32.0),
                                true,
                            )
                            .clicked()
                            {
                                cancelled = true;
                            }
                        } else {
                            if Self::render_styled_button(
                                ui,
                                "취소",
                                None,
                                ButtonTone::Neutral,
                                dark_mode,
                                egui::vec2(78.0, 32.0),
                                false,
                            )
                            .clicked()
                            {
                                cancelled = true;
                            }
                            if Self::render_styled_button(
                                ui,
                                "확인",
                                Some(IconKind::Apply),
                                ButtonTone::AccentBlue,
                                dark_mode,
                                egui::vec2(88.0, 32.0),
                                true,
                            )
                            .clicked()
                            {
                                confirmed = true;
                            }
                        }
                    });
                });
            });

        if let Some(as_dirs) = drop_choice {
            if as_dirs {
                self.exec_folder_drop_as_dirs();
            } else {
                self.exec_folder_drop_as_files();
            }
        } else if confirmed {
            match current_dialog {
                ActiveDialog::Replace => self.exec_replace(),
                ActiveDialog::MoveText => self.exec_move_text(),
                ActiveDialog::AddPrefix => self.exec_add_prefix(),
                ActiveDialog::AddSuffix => self.exec_add_suffix(),
                ActiveDialog::InsertAt => self.exec_insert_at(),
                ActiveDialog::DeletePos => self.exec_delete_pos(),
                ActiveDialog::DeleteEnclosed => self.exec_delete_enclosed(),
                ActiveDialog::PadDigits => self.exec_pad_digits(),
                ActiveDialog::Numbering => self.exec_numbering(),
                ActiveDialog::FolderNameFront => self.exec_folder_name(true),
                ActiveDialog::FolderNameBack => self.exec_folder_name(false),
                ActiveDialog::AddExt => self.exec_add_ext(),
                ActiveDialog::ChangeExt => self.exec_change_ext(),
                ActiveDialog::DirectEdit => {
                    if let Some(idx) = self.selected_idx {
                        if let Some(item) = self.items.get_mut(idx) {
                            if !self.direct_edit_text.trim().is_empty() {
                                item.new_name = self.direct_edit_text.trim().to_string();
                                self.status_msg =
                                    "선택한 항목의 바꿀이름을 수정했습니다.".to_string();
                            }
                        }
                    }
                }
                ActiveDialog::FolderDropChoice | ActiveDialog::About | ActiveDialog::None => {}
            }
            self.dialog = ActiveDialog::None;
        } else if !open || cancelled {
            if current_dialog == ActiveDialog::FolderDropChoice {
                self.pending_dropped_dirs.clear();
                self.status_msg = "폴더 추가를 취소했습니다.".to_string();
            }
            self.dialog = ActiveDialog::None;
        }
    }
}

impl eframe::App for BellRenamerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_shortcuts(ctx);

        let icon_tex = self.ensure_icon_texture(ctx);
        let dark_mode = self.dark_mode;
        let palette = AppPalette::for_mode(dark_mode);

        // 드래그 앤 드롭 처리
        let dropped_files = ctx.input(|i| i.raw.dropped_files.clone());
        if !dropped_files.is_empty() {
            let paths: Vec<PathBuf> = dropped_files.into_iter().filter_map(|f| f.path).collect();
            self.handle_incoming_paths(paths);
        }

        // 상단 헤더 & 풀다운 메뉴바
        let top_frame = egui::Frame::none()
            .fill(palette.topbar_bg)
            .inner_margin(egui::Margin::symmetric(12.0, 6.0));
        let top_panel = egui::TopBottomPanel::top("menu_bar_panel")
            .frame(top_frame)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    // 앱 아이콘 + 브랜드 타이틀
                    ui.image((icon_tex, egui::vec2(22.0, 22.0)));
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("BellRenamer")
                            .font(theme::font_bold(15.0))
                            .color(palette.brand_text),
                    );
                    ui.add_space(8.0);
                    let (div_rect, _) =
                        ui.allocate_exact_size(egui::vec2(1.0, 18.0), egui::Sense::hover());
                    ui.painter().line_segment(
                        [div_rect.center_top(), div_rect.center_bottom()],
                        egui::Stroke::new(1.0_f32, palette.topbar_border),
                    );
                    ui.add_space(6.0);

                    egui::menu::bar(ui, |ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        ui.menu_button("파일(F)", |ui| {
                            ui.set_min_width(240.0);
                            if ui
                                .add(
                                    egui::Button::new("경로목록에 파일 추가하기")
                                        .shortcut_text("Ctrl+O"),
                                )
                                .clicked()
                            {
                                self.open_add_files_dialog();
                                ui.close_menu();
                            }
                            if ui.button("경로목록에 폴더 추가하기").clicked() {
                                self.open_add_folders_dialog();
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui
                                .add(egui::Button::new("실제 파일 변경").shortcut_text("Ctrl+S"))
                                .clicked()
                            {
                                self.apply_actual_rename();
                                ui.close_menu();
                            }
                            if ui
                                .add(egui::Button::new("원래 이름으로").shortcut_text("Ctrl+Z"))
                                .clicked()
                            {
                                self.revert_names();
                                ui.close_menu();
                            }
                            if ui
                                .add(egui::Button::new("경로목록 지우기").shortcut_text("Ctrl+L"))
                                .clicked()
                            {
                                self.clear_list();
                                ui.close_menu();
                            }
                            if ui
                                .add(egui::Button::new("경로목록 정렬").shortcut_text("Ctrl+A"))
                                .clicked()
                            {
                                self.sort_list();
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui
                                .add(
                                    egui::Button::new("클립보드로 바꿀이름 복사")
                                        .shortcut_text("Ctrl+C"),
                                )
                                .clicked()
                            {
                                self.copy_new_names_to_clipboard();
                                ui.close_menu();
                            }
                            if ui
                                .add(
                                    egui::Button::new("문서파일로 바꿀이름 저장")
                                        .shortcut_text("Ctrl+X"),
                                )
                                .clicked()
                            {
                                self.save_new_names_to_file();
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui
                                .add(
                                    egui::Button::new("클립보드로 경로목록 복사")
                                        .shortcut_text("Ctrl+Shift+C"),
                                )
                                .clicked()
                            {
                                self.copy_paths_to_clipboard();
                                ui.close_menu();
                            }
                            if ui
                                .add(
                                    egui::Button::new("문서파일로 경로목록 저장")
                                        .shortcut_text("Ctrl+Shift+X"),
                                )
                                .clicked()
                            {
                                self.save_paths_to_file();
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui
                                .add(egui::Button::new("바꿀이름 불러오기").shortcut_text("Ctrl+V"))
                                .clicked()
                            {
                                self.load_new_names_from_clipboard();
                                ui.close_menu();
                            }
                            if ui
                                .add(
                                    egui::Button::new("경로목록 불러오기")
                                        .shortcut_text("Ctrl+Shift+V"),
                                )
                                .clicked()
                            {
                                self.load_paths_from_clipboard_or_file();
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui
                                .add(egui::Button::new("종료(X)").shortcut_text("Esc"))
                                .clicked()
                            {
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                ui.close_menu();
                            }
                        });

                        ui.menu_button("편집(E)", |ui| {
                            ui.set_min_width(160.0);
                            if ui
                                .add(egui::Button::new("위로 올림").shortcut_text("<"))
                                .clicked()
                            {
                                self.move_selected_up();
                                ui.close_menu();
                            }
                            if ui
                                .add(egui::Button::new("아래로 내림").shortcut_text(">"))
                                .clicked()
                            {
                                self.move_selected_down();
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("직접 바꾸기").clicked() {
                                self.open_direct_edit();
                                ui.close_menu();
                            }
                        });

                        ui.menu_button("보기(V)", |ui| {
                            ui.set_min_width(170.0);
                            ui.checkbox(&mut self.show_full_path, "전체 경로 표시");
                            ui.checkbox(&mut self.show_file_size, "파일 크기 표시");
                            ui.checkbox(&mut self.show_modified, "변경 시각 표시");
                            ui.checkbox(&mut self.show_created, "생성 시각 표시");
                        });

                        ui.menu_button("기능(T)", |ui| {
                            ui.set_min_width(170.0);
                            if ui.button("문자열 바꾸기").clicked() {
                                self.dialog = ActiveDialog::Replace;
                                ui.close_menu();
                            }
                            if ui.button("문자열 이동").clicked() {
                                self.dialog = ActiveDialog::MoveText;
                                ui.close_menu();
                            }
                            if ui.button("앞이름 붙이기").clicked() {
                                self.dialog = ActiveDialog::AddPrefix;
                                ui.close_menu();
                            }
                            if ui.button("뒷이름 붙이기").clicked() {
                                self.dialog = ActiveDialog::AddSuffix;
                                ui.close_menu();
                            }
                            if ui.button("위치에 삽입").clicked() {
                                self.dialog = ActiveDialog::InsertAt;
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("이름 지우기").clicked() {
                                self.op_clear_names();
                                ui.close_menu();
                            }
                            if ui.button("위치 지우기").clicked() {
                                self.dialog = ActiveDialog::DeletePos;
                                ui.close_menu();
                            }
                            if ui.button("묶인곳 지우기").clicked() {
                                self.dialog = ActiveDialog::DeleteEnclosed;
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("숫자만 남기기").clicked() {
                                self.op_keep_numbers_only();
                                ui.close_menu();
                            }
                            if ui.button("자리수 맞추기").clicked() {
                                self.dialog = ActiveDialog::PadDigits;
                                ui.close_menu();
                            }
                            if ui.button("번호 붙이기").clicked() {
                                self.dialog = ActiveDialog::Numbering;
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("확장자 삭제").clicked() {
                                self.op_remove_extension();
                                ui.close_menu();
                            }
                            if ui.button("확장자 추가").clicked() {
                                self.dialog = ActiveDialog::AddExt;
                                ui.close_menu();
                            }
                            if ui.button("확장자 변경").clicked() {
                                self.dialog = ActiveDialog::ChangeExt;
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("경로명 앞에").clicked() {
                                self.dialog = ActiveDialog::FolderNameFront;
                                ui.close_menu();
                            }
                            if ui.button("경로명 뒤에").clicked() {
                                self.dialog = ActiveDialog::FolderNameBack;
                                ui.close_menu();
                            }
                            if ui.button("경로 통일하기").clicked() {
                                self.op_unify_path();
                                ui.close_menu();
                            }
                        });

                        if ui.button("버전(H)").clicked() {
                            self.dialog = ActiveDialog::About;
                        }
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if Self::render_theme_toggle(ui, dark_mode, &palette).clicked() {
                            self.dark_mode = !self.dark_mode;
                            theme::apply_theme(ctx, self.dark_mode);
                        }
                        ui.add_space(6.0);
                        if Self::render_styled_button(
                            ui,
                            "파일 추가",
                            Some(IconKind::AddFiles),
                            ButtonTone::AccentBlue,
                            dark_mode,
                            egui::vec2(98.0, 28.0),
                            true,
                        )
                        .clicked()
                        {
                            self.open_add_files_dialog();
                        }
                    });
                });
            });

        // 상단바 하단 포인트 라인
        let top_rect = top_panel.response.rect;
        ctx.layer_painter(egui::LayerId::new(
            egui::Order::Middle,
            egui::Id::new("topbar_accent_line"),
        ))
        .line_segment(
            [top_rect.left_bottom(), top_rect.right_bottom()],
            egui::Stroke::new(1.5_f32, palette.topbar_border),
        );

        // 하단 상태바 + 시그니처 배지 ("Produced by Chun Jong-Un")
        let changed_count = self.items.iter().filter(|i| i.is_changed()).count();
        let dir_count = self.items.iter().filter(|i| i.is_dir).count();
        let file_count = self.items.len() - dir_count;
        let count_label = if dir_count > 0 {
            format!(
                "총 {}개 (폴더 {} · 파일 {})",
                self.items.len(),
                dir_count,
                file_count
            )
        } else {
            format!("총 {}개", self.items.len())
        };
        let bottom_frame = egui::Frame::none()
            .fill(palette.statusbar_bg)
            .inner_margin(egui::Margin::symmetric(12.0, 7.0));
        let bottom_panel = egui::TopBottomPanel::bottom("status_bar_panel")
            .frame(bottom_frame)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    // 상태 인디케이터 점 + 메시지
                    let (dot_rect, _) =
                        ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                    ui.painter()
                        .circle_filled(dot_rect.center(), 4.0, palette.status_dot);
                    ui.add_space(2.0);
                    ui.label(
                        egui::RichText::new(&self.status_msg)
                            .font(theme::font_regular(12.5))
                            .color(palette.status_text),
                    );
                    ui.add_space(8.0);
                    Self::render_status_pill(
                        ui,
                        &count_label,
                        palette.pill_bg,
                        palette.pill_border,
                        palette.pill_text,
                    );
                    if changed_count > 0 {
                        ui.add_space(4.0);
                        Self::render_status_pill(
                            ui,
                            &format!("{}개 변경 예정", changed_count),
                            palette.changed_pill_bg,
                            palette.changed_pill_border,
                            palette.changed_pill_text,
                        );
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        Self::render_signature_badge(ui, &palette, true);
                    });
                });
            });
        let bot_rect = bottom_panel.response.rect;
        ctx.layer_painter(egui::LayerId::new(
            egui::Order::Middle,
            egui::Id::new("statusbar_top_line"),
        ))
        .line_segment(
            [bot_rect.left_top(), bot_rect.right_top()],
            egui::Stroke::new(1.0_f32, palette.statusbar_border),
        );

        let side_btn_size = egui::vec2(122.0, 34.0);
        let cta_btn_size = egui::vec2(122.0, 40.0);

        // 좌측 기능 버튼 패널
        let left_frame = egui::Frame::none()
            .fill(palette.side_panel_bg)
            .inner_margin(egui::Margin::symmetric(8.0, 10.0))
            .stroke(egui::Stroke::new(1.0_f32, palette.side_panel_border));
        egui::SidePanel::left("left_buttons_panel")
            .resizable(false)
            .exact_width(138.0)
            .frame(left_frame)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("left_panel_scroll")
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 5.0;
                        if Self::render_styled_button(
                            ui,
                            "변경 적용",
                            Some(IconKind::Apply),
                            ButtonTone::PrimaryApply,
                            dark_mode,
                            cta_btn_size,
                            true,
                        )
                        .clicked()
                        {
                            self.apply_actual_rename();
                        }

                        ui.add_space(6.0);
                        Self::render_section_header(
                            ui,
                            "문자열 편집",
                            ButtonTone::TextEdit.accent_color(dark_mode),
                            &palette,
                        );
                        if Self::render_styled_button(
                            ui,
                            "문자열 바꾸기",
                            Some(IconKind::Replace),
                            ButtonTone::TextEdit,
                            dark_mode,
                            side_btn_size,
                            false,
                        )
                        .clicked()
                        {
                            self.dialog = ActiveDialog::Replace;
                        }
                        if Self::render_styled_button(
                            ui,
                            "문자열 이동",
                            Some(IconKind::MoveText),
                            ButtonTone::TextEdit,
                            dark_mode,
                            side_btn_size,
                            false,
                        )
                        .clicked()
                        {
                            self.dialog = ActiveDialog::MoveText;
                        }
                        if Self::render_styled_button(
                            ui,
                            "앞이름 붙이기",
                            Some(IconKind::AddPrefix),
                            ButtonTone::TextEdit,
                            dark_mode,
                            side_btn_size,
                            false,
                        )
                        .clicked()
                        {
                            self.dialog = ActiveDialog::AddPrefix;
                        }
                        if Self::render_styled_button(
                            ui,
                            "뒷이름 붙이기",
                            Some(IconKind::AddSuffix),
                            ButtonTone::TextEdit,
                            dark_mode,
                            side_btn_size,
                            false,
                        )
                        .clicked()
                        {
                            self.dialog = ActiveDialog::AddSuffix;
                        }
                        if Self::render_styled_button(
                            ui,
                            "위치에 삽입",
                            Some(IconKind::InsertAt),
                            ButtonTone::TextEdit,
                            dark_mode,
                            side_btn_size,
                            false,
                        )
                        .clicked()
                        {
                            self.dialog = ActiveDialog::InsertAt;
                        }

                        ui.add_space(6.0);
                        Self::render_section_header(
                            ui,
                            "삭제",
                            ButtonTone::DeleteOp.accent_color(dark_mode),
                            &palette,
                        );
                        if Self::render_styled_button(
                            ui,
                            "이름 지우기",
                            Some(IconKind::ClearName),
                            ButtonTone::DeleteOp,
                            dark_mode,
                            side_btn_size,
                            false,
                        )
                        .clicked()
                        {
                            self.op_clear_names();
                        }
                        if Self::render_styled_button(
                            ui,
                            "위치 지우기",
                            Some(IconKind::DeletePos),
                            ButtonTone::DeleteOp,
                            dark_mode,
                            side_btn_size,
                            false,
                        )
                        .clicked()
                        {
                            self.dialog = ActiveDialog::DeletePos;
                        }
                        if Self::render_styled_button(
                            ui,
                            "묶인곳 지우기",
                            Some(IconKind::DeleteEnclosed),
                            ButtonTone::DeleteOp,
                            dark_mode,
                            side_btn_size,
                            false,
                        )
                        .clicked()
                        {
                            self.dialog = ActiveDialog::DeleteEnclosed;
                        }

                        ui.add_space(6.0);
                        Self::render_section_header(
                            ui,
                            "숫자 · 번호",
                            ButtonTone::NumberOp.accent_color(dark_mode),
                            &palette,
                        );
                        if Self::render_styled_button(
                            ui,
                            "숫자만 남기기",
                            Some(IconKind::NumbersOnly),
                            ButtonTone::NumberOp,
                            dark_mode,
                            side_btn_size,
                            false,
                        )
                        .clicked()
                        {
                            self.op_keep_numbers_only();
                        }
                        if Self::render_styled_button(
                            ui,
                            "자리수 맞추기",
                            Some(IconKind::PadDigits),
                            ButtonTone::NumberOp,
                            dark_mode,
                            side_btn_size,
                            false,
                        )
                        .clicked()
                        {
                            self.dialog = ActiveDialog::PadDigits;
                        }
                        if Self::render_styled_button(
                            ui,
                            "번호 붙이기",
                            Some(IconKind::Numbering),
                            ButtonTone::NumberOp,
                            dark_mode,
                            side_btn_size,
                            false,
                        )
                        .clicked()
                        {
                            self.dialog = ActiveDialog::Numbering;
                        }
                        ui.add_space(4.0);
                    });
            });

        // 우측 기능 버튼 패널
        let right_frame = egui::Frame::none()
            .fill(palette.side_panel_bg)
            .inner_margin(egui::Margin::symmetric(8.0, 10.0))
            .stroke(egui::Stroke::new(1.0_f32, palette.side_panel_border));
        egui::SidePanel::right("right_buttons_panel")
            .resizable(false)
            .exact_width(138.0)
            .frame(right_frame)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("right_panel_scroll")
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 5.0;
                        if Self::render_styled_button(
                            ui,
                            "변경 취소",
                            Some(IconKind::Undo),
                            ButtonTone::UndoCancel,
                            dark_mode,
                            cta_btn_size,
                            true,
                        )
                        .clicked()
                        {
                            self.revert_names();
                        }

                        ui.add_space(6.0);
                        Self::render_section_header(
                            ui,
                            "목록 관리",
                            ButtonTone::ListManage.accent_color(dark_mode),
                            &palette,
                        );
                        if Self::render_styled_button(
                            ui,
                            "목록 지우기",
                            Some(IconKind::ClearList),
                            ButtonTone::ListManage,
                            dark_mode,
                            side_btn_size,
                            false,
                        )
                        .clicked()
                        {
                            self.clear_list();
                        }
                        if Self::render_styled_button(
                            ui,
                            "직접 바꾸기",
                            Some(IconKind::DirectEdit),
                            ButtonTone::ListManage,
                            dark_mode,
                            side_btn_size,
                            false,
                        )
                        .clicked()
                        {
                            self.open_direct_edit();
                        }
                        if Self::render_styled_button(
                            ui,
                            "목록 정렬",
                            Some(IconKind::SortList),
                            ButtonTone::ListManage,
                            dark_mode,
                            side_btn_size,
                            false,
                        )
                        .clicked()
                        {
                            self.sort_list();
                        }

                        ui.add_space(6.0);
                        Self::render_section_header(
                            ui,
                            "경로 · 폴더",
                            ButtonTone::PathOp.accent_color(dark_mode),
                            &palette,
                        );
                        if Self::render_styled_button(
                            ui,
                            "경로명 앞에",
                            Some(IconKind::FolderFront),
                            ButtonTone::PathOp,
                            dark_mode,
                            side_btn_size,
                            false,
                        )
                        .clicked()
                        {
                            self.dialog = ActiveDialog::FolderNameFront;
                        }
                        if Self::render_styled_button(
                            ui,
                            "경로명 뒤에",
                            Some(IconKind::FolderBack),
                            ButtonTone::PathOp,
                            dark_mode,
                            side_btn_size,
                            false,
                        )
                        .clicked()
                        {
                            self.dialog = ActiveDialog::FolderNameBack;
                        }
                        if Self::render_styled_button(
                            ui,
                            "경로 통일",
                            Some(IconKind::UnifyPath),
                            ButtonTone::PathOp,
                            dark_mode,
                            side_btn_size,
                            false,
                        )
                        .clicked()
                        {
                            self.op_unify_path();
                        }

                        ui.add_space(6.0);
                        Self::render_section_header(
                            ui,
                            "확장자",
                            ButtonTone::ExtOp.accent_color(dark_mode),
                            &palette,
                        );
                        if Self::render_styled_button(
                            ui,
                            "확장자 삭제",
                            Some(IconKind::ExtDelete),
                            ButtonTone::ExtOp,
                            dark_mode,
                            side_btn_size,
                            false,
                        )
                        .clicked()
                        {
                            self.op_remove_extension();
                        }
                        if Self::render_styled_button(
                            ui,
                            "확장자 추가",
                            Some(IconKind::ExtAdd),
                            ButtonTone::ExtOp,
                            dark_mode,
                            side_btn_size,
                            false,
                        )
                        .clicked()
                        {
                            self.dialog = ActiveDialog::AddExt;
                        }
                        if Self::render_styled_button(
                            ui,
                            "확장자 변경",
                            Some(IconKind::ExtChange),
                            ButtonTone::ExtOp,
                            dark_mode,
                            side_btn_size,
                            false,
                        )
                        .clicked()
                        {
                            self.dialog = ActiveDialog::ChangeExt;
                        }
                        ui.add_space(4.0);
                    });
            });

        // 중앙 파일 리스트 뷰
        let central_frame = egui::Frame::none()
            .fill(palette.canvas_bg)
            .inner_margin(egui::Margin::symmetric(10.0, 10.0));
        egui::CentralPanel::default()
            .frame(central_frame)
            .show(ctx, |ui| {
                self.render_resizable_table(ui, &palette);
            });

        self.render_dialogs(ctx);
    }
}
