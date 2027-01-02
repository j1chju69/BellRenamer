# BellRenamer

Windows multi-feature batch file renamer built with **Rust** (`eframe` / `egui` 0.29).  
여러 개의 파일을 드래그 앤 드롭하거나 선택하여 파일 이름의 위치·내용·번호·경로·확장자를 원하는 방식으로 한 번에 변경할 수 있는 데스크톱 앱입니다.

## 소개 및 사용 안내

- computer를 사용하다 보면 여러 개의 파일들을 한꺼번에 이름을 고쳐야 할 일들이 생깁니다. 이 때에 이름 중간에 들어가 있는 특정한 단어를 다른 단어로 바꾸거나, 단어들의 순서를 바꾸거나, 숫자들을 일렬로 붙이는 등의 일을 하고 싶을 때가 있습니다. 이 프로그램은 그런 여러 경우에 일일이 손으로 하던 파일 이름의 수정을 쉽게 할 수 있도록 만든 것입니다.
- 기존에 ‘DarkRenamer’, ‘BatchRenamer’ 등의 비슷한 프로그램들이 있기는 하였지만, 프로그램의 사이즈가 크거나, 제가 원하는 기능이 없는 등 미흡한 점이 있어서 RUST를 배운 김에 작은 파일로 만들어 보았습니다. 디자인도 기존의 프로그램들이 좀 산만하였던 것 같아서 minimalistic하게 간소화하였습니다.
- 메뉴나 단추들이 직관적으로 되어 있어서 따로 사용방법에 대한 설명은 하지 않겠습니다.

## 다운로드 (Download)

최신 Windows x64 실행 파일(`BellRenamer.exe`)은 [GitHub Releases](https://github.com/j1chju69/BellRenamer/releases/latest)에서 바로 내려받아 실행할 수 있습니다.

## 미리보기 (Screenshots)

### 다크 모드 · 기본 (Obsidian Mono)
![BellRenamer Dark Mode](docs/preview_dark.png)

### 폴더 드래그 앤 드롭 선택 모달 (Folder Drop Choice)
![BellRenamer Folder Drop Modal](docs/folder_drop_dialog_dark.png)

### 라이트 모드 (Warm-Paper Mono)
![BellRenamer Light Mode](docs/preview_light.png)

## 주요 기능 (Features)

- **파일/폴더 추가 및 드래그 앤 드롭**: 파일·폴더 선택 창, 드래그 앤 드롭(폴더 다중 드롭 시 **폴더 이름 변경(`Y`) / 폴더 내 파일 추가(`N`)** 선택 모달 및 하위 폴더 포함 옵션 제공), 클립보드/문서파일 불러오기 및 내보내기
- **문자열 편집**: 문자열 바꾸기, 문자열 이동, 앞이름/뒷이름 붙이기, 지정 위치에 삽입
- **삭제 기능**: 이름 지우기(확장자 유지), 위치/구간 지우기, 괄호 등 묶인곳 지우기
- **숫자 · 번호**: 숫자만 남기기, 자리수 맞추기(0 채움), 순차 번호 붙이기
- **경로 · 폴더**: 폴더명을 파일명 앞/뒤에 붙이기, 전체 경로 통일
- **확장자 관리**: 확장자 삭제, 추가, 변경
- **목록 관리 및 편의 기능**: 직접 바꾸기(더블클릭 지원), 오름차순/내림차순 정렬, 순서 이동, 열 너비 드래그 조절, 변경 취소(원래대로)
- **미니멀 다크모드 UI (Obsidian Mono)**: 다크모드를 기본으로 채택하고, 좌측 단일 통합 도구 레일(20개 기능 한눈에 노출) + 상단 액션바(`파일 추가`, `변경 취소`, `변경 적용`) + 모노크롬/브래스 골드 단일 포인트 팔레트 적용 (상단 토글로 라이트 모드 전환 지원)

## 빌드 방법 (Build)

```powershell
cargo build --release
```

빌드된 실행 파일은 `target\release\BellRenamer.exe`에 생성됩니다.

## 프로젝트 구조

- `src/main.rs`: 앱 상태, 일괄 변경 로직, 단축키, 테이블 및 다이얼로그 UI
- `src/theme.rs`: 라이트/다크 컬러 팔레트, 버튼 톤, 폰트 설정
- `src/icons.rs`: 커스텀 벡터 아이콘 렌더러
- `assets/`: 앱 아이콘 (`icon.ico`, `icon_64.rgba`)
- `build.rs`: Windows 실행 파일 아이콘 리소스 빌드 스크립트

## Credit

**Produced by Chun Jong-Un** (v0.4.3)
