use eframe::egui::{self, pos2, vec2, Color32, Painter, Pos2, Rect, Rounding, Shape, Stroke};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    // 좌측 패널
    Apply,
    Replace,
    MoveText,
    AddPrefix,
    AddSuffix,
    InsertAt,
    ClearName,
    DeletePos,
    DeleteEnclosed,
    NumbersOnly,
    PadDigits,
    Numbering,
    // 우측 패널
    Undo,
    ClearList,
    DirectEdit,
    SortList,
    FolderFront,
    FolderBack,
    UnifyPath,
    ExtDelete,
    ExtAdd,
    ExtChange,
    // 크롬 / 배지 / 빈 상태 / 항목 유형
    AddFiles,
    Sun,
    Moon,
    BellSparkle,
    DropUpload,
    Folder,
    FileDoc,
}

pub fn paint_icon(painter: &Painter, rect: Rect, kind: IconKind, color: Color32) {
    let s = rect.width().min(rect.height());
    let ox = rect.center().x - s * 0.5;
    let oy = rect.center().y - s * 0.5;
    let p = |x: f32, y: f32| -> Pos2 { pos2(ox + x * s, oy + y * s) };
    let sw = (s * 0.105).clamp(1.3, 2.2);
    let st = Stroke::new(sw, color);
    let st_thin = Stroke::new((sw * 0.85).max(1.1), color);

    match kind {
        IconKind::Apply => {
            // 굵은 체크마크 + 원형 강조
            painter.circle_stroke(p(0.50, 0.50), s * 0.42, Stroke::new(sw * 0.9, color));
            painter.add(Shape::line(
                vec![p(0.30, 0.52), p(0.45, 0.67), p(0.72, 0.36)],
                Stroke::new(sw * 1.15, color),
            ));
        }
        IconKind::Replace => {
            // 양방향 교체 화살표
            painter.line_segment([p(0.16, 0.34), p(0.80, 0.34)], st);
            painter.add(Shape::line(
                vec![p(0.62, 0.18), p(0.82, 0.34), p(0.62, 0.50)],
                st,
            ));
            painter.line_segment([p(0.84, 0.68), p(0.20, 0.68)], st);
            painter.add(Shape::line(
                vec![p(0.38, 0.52), p(0.18, 0.68), p(0.38, 0.84)],
                st,
            ));
        }
        IconKind::MoveText => {
            // 텍스트 바 + 이동 화살표
            painter.rect_filled(
                Rect::from_min_max(p(0.12, 0.24), p(0.40, 0.48)),
                Rounding::same(s * 0.08),
                color,
            );
            painter.add(Shape::line(
                vec![p(0.28, 0.68), p(0.82, 0.68)],
                st,
            ));
            painter.add(Shape::line(
                vec![p(0.64, 0.52), p(0.84, 0.68), p(0.64, 0.84)],
                st,
            ));
            painter.line_segment([p(0.26, 0.52), p(0.26, 0.68)], st_thin);
        }
        IconKind::AddPrefix => {
            // 왼쪽 '+' 표시 + 오른쪽 텍스트 라인
            painter.line_segment([p(0.24, 0.28), p(0.24, 0.72)], st);
            painter.line_segment([p(0.08, 0.50), p(0.40, 0.50)], st);
            painter.line_segment([p(0.52, 0.34), p(0.90, 0.34)], st_thin);
            painter.line_segment([p(0.52, 0.52), p(0.82, 0.52)], st_thin);
            painter.line_segment([p(0.52, 0.70), p(0.88, 0.70)], st_thin);
        }
        IconKind::AddSuffix => {
            // 왼쪽 텍스트 라인 + 오른쪽 '+' 표시
            painter.line_segment([p(0.10, 0.34), p(0.48, 0.34)], st_thin);
            painter.line_segment([p(0.18, 0.52), p(0.48, 0.52)], st_thin);
            painter.line_segment([p(0.12, 0.70), p(0.48, 0.70)], st_thin);
            painter.line_segment([p(0.76, 0.28), p(0.76, 0.72)], st);
            painter.line_segment([p(0.60, 0.50), p(0.92, 0.50)], st);
        }
        IconKind::InsertAt => {
            // 커서(I-beam) + 상단 삼각 마커
            painter.line_segment([p(0.12, 0.42), p(0.32, 0.42)], st_thin);
            painter.line_segment([p(0.12, 0.64), p(0.30, 0.64)], st_thin);
            painter.line_segment([p(0.70, 0.42), p(0.88, 0.42)], st_thin);
            painter.line_segment([p(0.68, 0.64), p(0.88, 0.64)], st_thin);
            painter.line_segment([p(0.50, 0.26), p(0.50, 0.84)], st);
            painter.line_segment([p(0.38, 0.84), p(0.62, 0.84)], st_thin);
            painter.add(Shape::convex_polygon(
                vec![p(0.36, 0.14), p(0.64, 0.14), p(0.50, 0.30)],
                color,
                Stroke::NONE,
            ));
        }
        IconKind::ClearName => {
            // 지우개 형태
            let body = vec![
                p(0.24, 0.60),
                p(0.56, 0.20),
                p(0.84, 0.44),
                p(0.52, 0.84),
                p(0.24, 0.84),
            ];
            painter.add(Shape::closed_line(body, st));
            painter.line_segment([p(0.42, 0.38), p(0.68, 0.60)], st_thin);
            painter.line_segment([p(0.18, 0.84), p(0.86, 0.84)], st);
        }
        IconKind::DeletePos => {
            // 잘라내기/구간 삭제 (점선 박스 + X)
            let box_rect = Rect::from_min_max(p(0.14, 0.24), p(0.86, 0.78));
            painter.rect_stroke(box_rect, Rounding::same(s * 0.12), st_thin);
            painter.line_segment([p(0.36, 0.38), p(0.64, 0.64)], st);
            painter.line_segment([p(0.64, 0.38), p(0.36, 0.64)], st);
        }
        IconKind::DeleteEnclosed => {
            // 대괄호 [ ] + 가운데 슬래시
            painter.add(Shape::line(
                vec![p(0.32, 0.20), p(0.16, 0.20), p(0.16, 0.80), p(0.32, 0.80)],
                st,
            ));
            painter.add(Shape::line(
                vec![p(0.68, 0.20), p(0.84, 0.20), p(0.84, 0.80), p(0.68, 0.80)],
                st,
            ));
            painter.line_segment([p(0.38, 0.66), p(0.62, 0.34)], st);
            painter.line_segment([p(0.38, 0.34), p(0.62, 0.66)], st_thin);
        }
        IconKind::NumbersOnly => {
            // 해시(#) 기호
            painter.line_segment([p(0.38, 0.16), p(0.30, 0.84)], st);
            painter.line_segment([p(0.70, 0.16), p(0.62, 0.84)], st);
            painter.line_segment([p(0.16, 0.38), p(0.86, 0.38)], st);
            painter.line_segment([p(0.14, 0.64), p(0.84, 0.64)], st);
        }
        IconKind::PadDigits => {
            // "00" 두 개의 균일한 알약/숫자 0 모양
            let r1 = Rect::from_min_max(p(0.14, 0.26), p(0.44, 0.76));
            let r2 = Rect::from_min_max(p(0.56, 0.26), p(0.86, 0.76));
            painter.rect_stroke(r1, Rounding::same(s * 0.15), st);
            painter.rect_stroke(r2, Rounding::same(s * 0.15), st);
            painter.line_segment([p(0.29, 0.26), p(0.29, 0.76)], Stroke::new(sw * 0.45, color));
            painter.line_segment([p(0.71, 0.26), p(0.71, 0.76)], Stroke::new(sw * 0.45, color));
        }
        IconKind::Numbering => {
            // 번호 목록 (점/숫자 + 3줄)
            for y in [0.28_f32, 0.52, 0.76] {
                painter.circle_filled(p(0.22, y), s * 0.075, color);
                painter.line_segment([p(0.40, y), p(0.88, y)], st);
            }
        }
        IconKind::Undo => {
            // 되돌리기 화살표
            painter.add(Shape::line(
                vec![p(0.36, 0.18), p(0.16, 0.38), p(0.36, 0.58)],
                Stroke::new(sw * 1.15, color),
            ));
            painter.add(Shape::line(
                vec![
                    p(0.18, 0.38),
                    p(0.60, 0.38),
                    p(0.76, 0.44),
                    p(0.84, 0.58),
                    p(0.78, 0.74),
                    p(0.62, 0.80),
                    p(0.32, 0.80),
                ],
                Stroke::new(sw * 1.1, color),
            ));
        }
        IconKind::ClearList => {
            // 휴지통
            painter.line_segment([p(0.18, 0.28), p(0.82, 0.28)], st);
            painter.line_segment([p(0.38, 0.16), p(0.62, 0.16)], st);
            painter.add(Shape::line(
                vec![p(0.26, 0.28), p(0.30, 0.84), p(0.70, 0.84), p(0.74, 0.28)],
                st,
            ));
            painter.line_segment([p(0.43, 0.42), p(0.44, 0.70)], st_thin);
            painter.line_segment([p(0.57, 0.42), p(0.56, 0.70)], st_thin);
        }
        IconKind::DirectEdit => {
            // 연필 아이콘
            let pencil = vec![
                p(0.18, 0.82),
                p(0.24, 0.58),
                p(0.68, 0.14),
                p(0.86, 0.32),
                p(0.42, 0.76),
            ];
            painter.add(Shape::closed_line(pencil, st));
            painter.line_segment([p(0.58, 0.24), p(0.76, 0.42)], st_thin);
        }
        IconKind::SortList => {
            // 상하 정렬 화살표
            painter.line_segment([p(0.32, 0.80), p(0.32, 0.22)], st);
            painter.add(Shape::line(
                vec![p(0.16, 0.38), p(0.32, 0.20), p(0.48, 0.38)],
                st,
            ));
            painter.line_segment([p(0.68, 0.20), p(0.68, 0.78)], st);
            painter.add(Shape::line(
                vec![p(0.52, 0.62), p(0.68, 0.80), p(0.84, 0.62)],
                st,
            ));
        }
        IconKind::FolderFront => {
            // 폴더 + 앞쪽(좌) 강조 바
            let folder = vec![
                p(0.14, 0.26),
                p(0.40, 0.26),
                p(0.48, 0.36),
                p(0.86, 0.36),
                p(0.86, 0.80),
                p(0.14, 0.80),
            ];
            painter.add(Shape::closed_line(folder, st_thin));
            painter.rect_filled(
                Rect::from_min_max(p(0.18, 0.46), p(0.34, 0.74)),
                Rounding::same(s * 0.05),
                color,
            );
            painter.line_segment([p(0.44, 0.60), p(0.76, 0.60)], st_thin);
        }
        IconKind::FolderBack => {
            // 폴더 + 뒤쪽(우) 강조 바
            let folder = vec![
                p(0.14, 0.26),
                p(0.40, 0.26),
                p(0.48, 0.36),
                p(0.86, 0.36),
                p(0.86, 0.80),
                p(0.14, 0.80),
            ];
            painter.add(Shape::closed_line(folder, st_thin));
            painter.line_segment([p(0.24, 0.60), p(0.56, 0.60)], st_thin);
            painter.rect_filled(
                Rect::from_min_max(p(0.66, 0.46), p(0.82, 0.74)),
                Rounding::same(s * 0.05),
                color,
            );
        }
        IconKind::UnifyPath => {
            // 폴더로 모이는 수렴 아이콘
            let folder = vec![
                p(0.14, 0.22),
                p(0.40, 0.22),
                p(0.48, 0.32),
                p(0.86, 0.32),
                p(0.86, 0.82),
                p(0.14, 0.82),
            ];
            painter.add(Shape::closed_line(folder, st_thin));
            painter.line_segment([p(0.50, 0.44), p(0.50, 0.72)], st);
            painter.add(Shape::line(
                vec![p(0.35, 0.58), p(0.50, 0.72), p(0.65, 0.58)],
                st,
            ));
        }
        IconKind::ExtDelete => {
            // 파일 + 우하단 빼기(-) 배지
            let doc = vec![
                p(0.18, 0.14),
                p(0.56, 0.14),
                p(0.74, 0.32),
                p(0.74, 0.54),
            ];
            painter.add(Shape::line(doc, st_thin));
            painter.add(Shape::line(
                vec![p(0.18, 0.14), p(0.18, 0.84), p(0.48, 0.84)],
                st_thin,
            ));
            painter.line_segment([p(0.54, 0.72), p(0.88, 0.72)], st);
        }
        IconKind::ExtAdd => {
            // 파일 + 우하단 더하기(+) 배지
            let doc = vec![
                p(0.18, 0.14),
                p(0.56, 0.14),
                p(0.74, 0.32),
                p(0.74, 0.50),
            ];
            painter.add(Shape::line(doc, st_thin));
            painter.add(Shape::line(
                vec![p(0.18, 0.14), p(0.18, 0.84), p(0.48, 0.84)],
                st_thin,
            ));
            painter.line_segment([p(0.72, 0.54), p(0.72, 0.88)], st);
            painter.line_segment([p(0.55, 0.71), p(0.89, 0.71)], st);
        }
        IconKind::ExtChange => {
            // 파일 + 하단 태그 점(.) + 화살표
            let doc = vec![
                p(0.18, 0.14),
                p(0.56, 0.14),
                p(0.72, 0.30),
                p(0.72, 0.50),
            ];
            painter.add(Shape::line(doc, st_thin));
            painter.add(Shape::line(
                vec![p(0.18, 0.14), p(0.18, 0.84), p(0.46, 0.84)],
                st_thin,
            ));
            painter.circle_filled(p(0.32, 0.64), s * 0.06, color);
            painter.line_segment([p(0.50, 0.70), p(0.86, 0.70)], st);
            painter.add(Shape::line(
                vec![p(0.72, 0.56), p(0.86, 0.70), p(0.72, 0.84)],
                st,
            ));
        }
        IconKind::AddFiles => {
            // 문서 + '+' (상단 버튼용)
            painter.add(Shape::line(
                vec![p(0.20, 0.14), p(0.58, 0.14), p(0.76, 0.32), p(0.76, 0.48)],
                st,
            ));
            painter.add(Shape::line(
                vec![p(0.20, 0.14), p(0.20, 0.86), p(0.48, 0.86)],
                st,
            ));
            painter.line_segment([p(0.72, 0.52), p(0.72, 0.88)], st);
            painter.line_segment([p(0.54, 0.70), p(0.90, 0.70)], st);
        }
        IconKind::Sun => {
            // 태양 아이콘
            painter.circle_filled(p(0.50, 0.50), s * 0.20, color);
            for i in 0..8 {
                let angle = (i as f32) * std::f32::consts::FRAC_PI_4;
                let dir = vec2(angle.cos(), angle.sin());
                let a = p(0.50, 0.50) + dir * (s * 0.29);
                let b = p(0.50, 0.50) + dir * (s * 0.43);
                painter.line_segment([a, b], st_thin);
            }
        }
        IconKind::Moon => {
            // 투명 배경에 깔끔하게 그려지는 초승달 (triangle strip mesh)
            let steps = 20_usize;
            let outer_c = p(0.50, 0.50);
            let outer_r = s * 0.36;
            let inner_c = p(0.64, 0.38);
            let inner_r = s * 0.31;
            let mut mesh = egui::epaint::Mesh::default();
            // 외곽 원과 내곽 원의 교차 영역을 따라 각도 샘플링
            let start_ang = 0.55_f32;
            let end_ang = 5.05_f32;
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let ang = start_ang + t * (end_ang - start_ang);
                let dir = vec2(ang.cos(), ang.sin());
                let po = outer_c + dir * outer_r;
                // 내곽 점은 po에서 inner_c 방향으로 내곽 경계에 맞게 클램프
                let to_po = po - inner_c;
                let dist = to_po.length();
                let pi = if dist > 0.001 && dist > inner_r {
                    inner_c + to_po * (inner_r / dist)
                } else {
                    po
                };
                mesh.colored_vertex(po, color);
                mesh.colored_vertex(pi, color);
                if i < steps {
                    let base = (i * 2) as u32;
                    mesh.add_triangle(base, base + 1, base + 2);
                    mesh.add_triangle(base + 1, base + 3, base + 2);
                }
            }
            painter.add(Shape::mesh(mesh));
            // 작은 별 포인트
            painter.circle_filled(p(0.76, 0.24), s * 0.06, color);
        }
        IconKind::BellSparkle => {
            // 황금 종 아이콘 (BellRenamer 시그니처용)
            painter.circle_filled(p(0.50, 0.16), s * 0.065, color);
            let bell = vec![
                p(0.18, 0.70),
                p(0.25, 0.62),
                p(0.27, 0.42),
                p(0.35, 0.26),
                p(0.50, 0.21),
                p(0.65, 0.26),
                p(0.73, 0.42),
                p(0.75, 0.62),
                p(0.82, 0.70),
            ];
            painter.add(Shape::convex_polygon(bell, color, Stroke::NONE));
            painter.line_segment([p(0.16, 0.72), p(0.84, 0.72)], Stroke::new(sw * 1.1, color));
            painter.circle_filled(p(0.50, 0.81), s * 0.095, color);
        }
        IconKind::DropUpload => {
            // 빈 화면 드래그 앤 드롭 업로드 트레이 + 상향 화살표
            painter.add(Shape::line(
                vec![p(0.14, 0.58), p(0.14, 0.84), p(0.86, 0.84), p(0.86, 0.58)],
                Stroke::new(sw * 1.15, color),
            ));
            painter.line_segment([p(0.50, 0.66), p(0.50, 0.18)], Stroke::new(sw * 1.2, color));
            painter.add(Shape::line(
                vec![p(0.30, 0.38), p(0.50, 0.16), p(0.70, 0.38)],
                Stroke::new(sw * 1.2, color),
            ));
        }
        IconKind::Folder => {
            // 깔끔한 폴더 윤곽 아이콘
            let folder = vec![
                p(0.12, 0.24),
                p(0.40, 0.24),
                p(0.49, 0.35),
                p(0.88, 0.35),
                p(0.88, 0.80),
                p(0.12, 0.80),
            ];
            painter.add(Shape::closed_line(folder, st));
            painter.line_segment([p(0.12, 0.44), p(0.88, 0.44)], st_thin);
        }
        IconKind::FileDoc => {
            // 접힌 모서리가 있는 문서 아이콘
            let doc = vec![
                p(0.20, 0.14),
                p(0.58, 0.14),
                p(0.80, 0.36),
                p(0.80, 0.86),
                p(0.20, 0.86),
            ];
            painter.add(Shape::closed_line(doc, st_thin));
            painter.add(Shape::line(
                vec![p(0.58, 0.14), p(0.58, 0.36), p(0.80, 0.36)],
                st_thin,
            ));
            painter.line_segment([p(0.32, 0.54), p(0.68, 0.54)], st_thin);
            painter.line_segment([p(0.32, 0.70), p(0.60, 0.70)], st_thin);
        }
    }
}
