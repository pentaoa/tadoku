use std::{
    env, fs, io,
    path::PathBuf,
    time::{Duration, Instant},
};

use crossterm::{
    event::{self, Event as CEvent, KeyCode, KeyEvent},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use rand::{seq::SliceRandom, thread_rng, Rng};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Margin, Rect},
    prelude::{CrosstermBackend, Frame, Terminal},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap},
};
use serde::{Deserialize, Serialize};

const TITLE_ART: &[&str] = &[
    " _____         _       _          ",
    "|_   _|_ _  __| | ___ | | ___   _ ",
    "  | |/ _` |/ _` |/ _ \\| |/ / | | |",
    "  | | (_| | (_| | (_) |   <| |_| |",
    "  |_|\\__,_|\\__,_|\\___/|_|\\_\\\\__,_|",
];

const DIFFICULTIES: &[Difficulty] = &[
    Difficulty::Easy,
    Difficulty::Normal,
    Difficulty::Hard,
    Difficulty::Expert,
];
const LANGUAGES: &[Language] = &[Language::Zh, Language::En, Language::Ja];

type Grid = [[u8; 9]; 9];
type Notes = [[u16; 9]; 9];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Difficulty {
    Easy,
    Normal,
    Hard,
    Expert,
}

impl Difficulty {
    fn label(self, lang: Language) -> &'static str {
        match (lang, self) {
            (Language::Zh, Difficulty::Easy) => "简单",
            (Language::Zh, Difficulty::Normal) => "普通",
            (Language::Zh, Difficulty::Hard) => "困难",
            (Language::Zh, Difficulty::Expert) => "专家",
            (Language::En, Difficulty::Easy) => "Easy",
            (Language::En, Difficulty::Normal) => "Normal",
            (Language::En, Difficulty::Hard) => "Hard",
            (Language::En, Difficulty::Expert) => "Expert",
            (Language::Ja, Difficulty::Easy) => "やさしい",
            (Language::Ja, Difficulty::Normal) => "普通",
            (Language::Ja, Difficulty::Hard) => "難しい",
            (Language::Ja, Difficulty::Expert) => "上級",
        }
    }

    fn givens(self) -> usize {
        match self {
            Difficulty::Easy => 42,
            Difficulty::Normal => 36,
            Difficulty::Hard => 30,
            Difficulty::Expert => 26,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Language {
    Zh,
    En,
    Ja,
}

impl Language {
    fn label(self) -> &'static str {
        match self {
            Language::Zh => "中文",
            Language::En => "English",
            Language::Ja => "日本語",
        }
    }
}

fn default_language() -> Language {
    Language::Zh
}

fn tr<'a>(lang: Language, key: &'a str) -> &'a str {
    match (lang, key) {
        (Language::Zh, "menu_new") => "新游戏",
        (Language::Zh, "menu_continue") => "继续游戏",
        (Language::Zh, "menu_settings") => "设置",
        (Language::Zh, "menu_help") => "帮助",
        (Language::Zh, "menu_quit") => "退出",
        (Language::Zh, "menu_footer") => "↑/↓ 选择 · Enter 确认 · q 退出",
        (Language::Zh, "no_saved") => "还没有保存的局面，请先开始新游戏。",
        (Language::Zh, "current") => "当前",
        (Language::Zh, "elapsed") => "用时",
        (Language::Zh, "mistakes") => "错误",
        (Language::Zh, "hints") => "提示",
        (Language::Zh, "no_save") => "当前没有保存局面",
        (Language::Zh, "default_difficulty") => "默认难度",
        (Language::Zh, "new_game") => "新游戏",
        (Language::Zh, "choose_difficulty") => "选择难度。题目会保证唯一解。",
        (Language::Zh, "difficulty_footer") => "Enter 开始 · Esc 返回",
        (Language::Zh, "started") => "已开始数独。",
        (Language::Zh, "saved") => "已保存。",
        (Language::Zh, "fixed_change") => "这是题目给定数字，不能修改。",
        (Language::Zh, "fixed_clear") => "这是题目给定数字，不能清空。",
        (Language::Zh, "wrong_value") => "这个数字和答案不一致。可继续尝试，或按 H 获取提示。",
        (Language::Zh, "complete") => "完成。",
        (Language::Zh, "no_errors") => "当前没有发现错误。",
        (Language::Zh, "hint_filled") => "已填入一个提示。",
        (Language::Zh, "no_hint") => "没有需要提示的空格。",
        (Language::Zh, "note") => "笔记",
        (Language::Zh, "entry") => "填数",
        (Language::Zh, "empty") => "空",
        (Language::Zh, "difficulty") => "难度",
        (Language::Zh, "progress") => "进度",
        (Language::Zh, "mode") => "模式",
        (Language::Zh, "position") => "位置",
        (Language::Zh, "move_help") => "↑↓←→ / hjkl  移动",
        (Language::Zh, "input_help") => "1-9            填数/笔记",
        (Language::Zh, "clear_help") => "0/Backspace    清空",
        (Language::Zh, "note_help") => "Space          笔记模式",
        (Language::Zh, "check_help") => "c              检查",
        (Language::Zh, "hint_help") => "H              提示",
        (Language::Zh, "pause_help") => "p              暂停",
        (Language::Zh, "help_help") => "?              帮助",
        (Language::Zh, "save_help") => "s              保存",
        (Language::Zh, "menu_help_line") => "m/Esc          主菜单",
        (Language::Zh, "autosave") => "自动保存已开启。",
        (Language::Zh, "status") => "状态",
        (Language::Zh, "settings") => "设置",
        (Language::Zh, "highlight_errors") => "错误高亮",
        (Language::Zh, "auto_clear_notes") => "自动清理相关笔记",
        (Language::Zh, "language") => "语言",
        (Language::Zh, "on") => "开",
        (Language::Zh, "off") => "关",
        (Language::Zh, "settings_footer") => "↑/↓ 选择 · ←/→/Enter 修改 · q/Esc 返回",
        (Language::Zh, "help_title") => "帮助",
        (Language::Zh, "help_heading") => "Tadoku 操作说明",
        (Language::Zh, "help_goal") => {
            "目标是在每一行、每一列、每一个 3x3 宫内填入 1-9，且不重复。"
        }
        (Language::Zh, "help_move") => "移动: 方向键或 hjkl",
        (Language::Zh, "help_input") => "填数: 1-9；清空: 0、Backspace 或 Delete",
        (Language::Zh, "help_note") => "笔记: 按空格切换笔记模式，再按 1-9 增删候选数",
        (Language::Zh, "help_check") => "检查: c 会统计错误和冲突；错误高亮可在设置中关闭",
        (Language::Zh, "help_hint") => "提示: Shift+h，也就是 H，会填入当前格或下一个未解格",
        (Language::Zh, "help_flow") => "暂停: p；保存: s；主菜单: m 或 Esc；退出: q",
        (Language::Zh, "help_back") => "Enter / Esc / q 返回",
        (Language::Zh, "paused") => "已暂停",
        (Language::Zh, "paused_elapsed") => "当前用时",
        (Language::Zh, "paused_footer") => "Enter/p 继续 · m/Esc 主菜单 · q 退出",
        (Language::Zh, "win_footer") => "Enter 新游戏 · m/Esc 主菜单 · q 退出",

        (Language::En, "menu_new") => "New game",
        (Language::En, "menu_continue") => "Continue",
        (Language::En, "menu_settings") => "Settings",
        (Language::En, "menu_help") => "Help",
        (Language::En, "menu_quit") => "Quit",
        (Language::En, "menu_footer") => "↑/↓ select · Enter confirm · q quit",
        (Language::En, "no_saved") => "No saved game yet. Start a new game first.",
        (Language::En, "current") => "Current",
        (Language::En, "elapsed") => "Time",
        (Language::En, "mistakes") => "Mistakes",
        (Language::En, "hints") => "Hints",
        (Language::En, "no_save") => "No saved game",
        (Language::En, "default_difficulty") => "Default difficulty",
        (Language::En, "new_game") => "New game",
        (Language::En, "choose_difficulty") => {
            "Choose a difficulty. Each puzzle has a unique solution."
        }
        (Language::En, "difficulty_footer") => "Enter start · Esc back",
        (Language::En, "started") => "Sudoku started.",
        (Language::En, "saved") => "Saved.",
        (Language::En, "fixed_change") => "This is a given cell and cannot be changed.",
        (Language::En, "fixed_clear") => "This is a given cell and cannot be cleared.",
        (Language::En, "wrong_value") => {
            "That number does not match the solution. Keep trying, or press H for a hint."
        }
        (Language::En, "complete") => "Complete.",
        (Language::En, "no_errors") => "No errors found.",
        (Language::En, "hint_filled") => "Filled one hint.",
        (Language::En, "no_hint") => "No unresolved cell needs a hint.",
        (Language::En, "note") => "Notes",
        (Language::En, "entry") => "Entry",
        (Language::En, "empty") => "Empty",
        (Language::En, "difficulty") => "Difficulty",
        (Language::En, "progress") => "Progress",
        (Language::En, "mode") => "Mode",
        (Language::En, "position") => "Position",
        (Language::En, "move_help") => "↑↓←→ / hjkl  Move",
        (Language::En, "input_help") => "1-9            Entry/notes",
        (Language::En, "clear_help") => "0/Backspace    Clear",
        (Language::En, "note_help") => "Space          Notes mode",
        (Language::En, "check_help") => "c              Check",
        (Language::En, "hint_help") => "H              Hint",
        (Language::En, "pause_help") => "p              Pause",
        (Language::En, "help_help") => "?              Help",
        (Language::En, "save_help") => "s              Save",
        (Language::En, "menu_help_line") => "m/Esc          Menu",
        (Language::En, "autosave") => "Autosave is on.",
        (Language::En, "status") => "Status",
        (Language::En, "settings") => "Settings",
        (Language::En, "highlight_errors") => "Highlight errors",
        (Language::En, "auto_clear_notes") => "Auto-clear related notes",
        (Language::En, "language") => "Language",
        (Language::En, "on") => "On",
        (Language::En, "off") => "Off",
        (Language::En, "settings_footer") => "↑/↓ select · ←/→/Enter change · q/Esc back",
        (Language::En, "help_title") => "Help",
        (Language::En, "help_heading") => "Tadoku controls",
        (Language::En, "help_goal") => {
            "Fill every row, column, and 3x3 box with 1-9 without repeats."
        }
        (Language::En, "help_move") => "Move: arrow keys or hjkl",
        (Language::En, "help_input") => "Enter: 1-9; clear: 0, Backspace, or Delete",
        (Language::En, "help_note") => "Notes: press Space to toggle notes mode, then press 1-9",
        (Language::En, "help_check") => {
            "Check: c counts errors and conflicts; highlighting can be disabled in Settings"
        }
        (Language::En, "help_hint") => {
            "Hint: Shift+h, or H, fills the current cell or next unresolved cell"
        }
        (Language::En, "help_flow") => "Pause: p; save: s; menu: m or Esc; quit: q",
        (Language::En, "help_back") => "Enter / Esc / q back",
        (Language::En, "paused") => "Paused",
        (Language::En, "paused_elapsed") => "Elapsed",
        (Language::En, "paused_footer") => "Enter/p resume · m/Esc menu · q quit",
        (Language::En, "win_footer") => "Enter new game · m/Esc menu · q quit",

        (Language::Ja, "menu_new") => "新しいゲーム",
        (Language::Ja, "menu_continue") => "続きから",
        (Language::Ja, "menu_settings") => "設定",
        (Language::Ja, "menu_help") => "ヘルプ",
        (Language::Ja, "menu_quit") => "終了",
        (Language::Ja, "menu_footer") => "↑/↓ 選択 · Enter 決定 · q 終了",
        (Language::Ja, "no_saved") => {
            "保存された盤面がありません。先に新しいゲームを始めてください。"
        }
        (Language::Ja, "current") => "現在",
        (Language::Ja, "elapsed") => "時間",
        (Language::Ja, "mistakes") => "ミス",
        (Language::Ja, "hints") => "ヒント",
        (Language::Ja, "no_save") => "保存された盤面はありません",
        (Language::Ja, "default_difficulty") => "既定の難易度",
        (Language::Ja, "new_game") => "新しいゲーム",
        (Language::Ja, "choose_difficulty") => "難易度を選んでください。パズルは一意解です。",
        (Language::Ja, "difficulty_footer") => "Enter 開始 · Esc 戻る",
        (Language::Ja, "started") => "数独を開始しました。",
        (Language::Ja, "saved") => "保存しました。",
        (Language::Ja, "fixed_change") => "最初からある数字は変更できません。",
        (Language::Ja, "fixed_clear") => "最初からある数字は消せません。",
        (Language::Ja, "wrong_value") => {
            "その数字は答えと一致しません。続けるか、H でヒントを使えます。"
        }
        (Language::Ja, "complete") => "完成。",
        (Language::Ja, "no_errors") => "エラーは見つかりません。",
        (Language::Ja, "hint_filled") => "ヒントを 1 つ入れました。",
        (Language::Ja, "no_hint") => "ヒントが必要なマスはありません。",
        (Language::Ja, "note") => "メモ",
        (Language::Ja, "entry") => "入力",
        (Language::Ja, "empty") => "空",
        (Language::Ja, "difficulty") => "難易度",
        (Language::Ja, "progress") => "進捗",
        (Language::Ja, "mode") => "モード",
        (Language::Ja, "position") => "位置",
        (Language::Ja, "move_help") => "↑↓←→ / hjkl  移動",
        (Language::Ja, "input_help") => "1-9            入力/メモ",
        (Language::Ja, "clear_help") => "0/Backspace    消去",
        (Language::Ja, "note_help") => "Space          メモモード",
        (Language::Ja, "check_help") => "c              チェック",
        (Language::Ja, "hint_help") => "H              ヒント",
        (Language::Ja, "pause_help") => "p              一時停止",
        (Language::Ja, "help_help") => "?              ヘルプ",
        (Language::Ja, "save_help") => "s              保存",
        (Language::Ja, "menu_help_line") => "m/Esc          メニュー",
        (Language::Ja, "autosave") => "自動保存は有効です。",
        (Language::Ja, "status") => "状態",
        (Language::Ja, "settings") => "設定",
        (Language::Ja, "highlight_errors") => "エラー強調",
        (Language::Ja, "auto_clear_notes") => "関連メモを自動削除",
        (Language::Ja, "language") => "言語",
        (Language::Ja, "on") => "オン",
        (Language::Ja, "off") => "オフ",
        (Language::Ja, "settings_footer") => "↑/↓ 選択 · ←/→/Enter 変更 · q/Esc 戻る",
        (Language::Ja, "help_title") => "ヘルプ",
        (Language::Ja, "help_heading") => "Tadoku 操作説明",
        (Language::Ja, "help_goal") => "各行、各列、各 3x3 ブロックに 1-9 を重複なく入れます。",
        (Language::Ja, "help_move") => "移動: 方向キーまたは hjkl",
        (Language::Ja, "help_input") => "入力: 1-9；消去: 0、Backspace、Delete",
        (Language::Ja, "help_note") => "メモ: Space でメモモードを切り替え、1-9 で候補を増減",
        (Language::Ja, "help_check") => {
            "チェック: c でミスと衝突を数えます。強調表示は設定で無効化できます"
        }
        (Language::Ja, "help_hint") => {
            "ヒント: Shift+h、つまり H で現在のマスまたは次の未解決マスを埋めます"
        }
        (Language::Ja, "help_flow") => "一時停止: p；保存: s；メニュー: m または Esc；終了: q",
        (Language::Ja, "help_back") => "Enter / Esc / q 戻る",
        (Language::Ja, "paused") => "一時停止",
        (Language::Ja, "paused_elapsed") => "経過時間",
        (Language::Ja, "paused_footer") => "Enter/p 再開 · m/Esc メニュー · q 終了",
        (Language::Ja, "win_footer") => "Enter 新しいゲーム · m/Esc メニュー · q 終了",
        _ => key,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Settings {
    highlight_errors: bool,
    auto_clear_notes: bool,
    default_difficulty: Difficulty,
    #[serde(default = "default_language")]
    language: Language,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            highlight_errors: true,
            auto_clear_notes: true,
            default_difficulty: Difficulty::Normal,
            language: Language::Zh,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SaveFile {
    settings: Settings,
    game: Option<Game>,
}

impl Default for SaveFile {
    fn default() -> Self {
        Self {
            settings: Settings::default(),
            game: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Game {
    puzzle: Grid,
    solution: Grid,
    board: Grid,
    notes: Notes,
    fixed: [[bool; 9]; 9],
    difficulty: Difficulty,
    mistakes: u32,
    hints: u32,
    elapsed_secs: u64,
}

impl Game {
    fn new(difficulty: Difficulty) -> Self {
        let (puzzle, solution) = generate_puzzle(difficulty);
        let fixed = puzzle.map(|row| row.map(|value| value != 0));
        Self {
            puzzle,
            solution,
            board: puzzle,
            notes: [[0; 9]; 9],
            fixed,
            difficulty,
            mistakes: 0,
            hints: 0,
            elapsed_secs: 0,
        }
    }

    fn is_complete(&self) -> bool {
        self.board == self.solution
    }

    fn filled_count(&self) -> usize {
        self.board
            .iter()
            .flatten()
            .filter(|value| **value != 0)
            .count()
    }

    fn conflicts_at(&self, row: usize, col: usize) -> bool {
        let value = self.board[row][col];
        if value == 0 {
            return false;
        }
        for index in 0..9 {
            if index != col && self.board[row][index] == value {
                return true;
            }
            if index != row && self.board[index][col] == value {
                return true;
            }
        }
        let box_row = row / 3 * 3;
        let box_col = col / 3 * 3;
        for r in box_row..box_row + 3 {
            for c in box_col..box_col + 3 {
                if (r != row || c != col) && self.board[r][c] == value {
                    return true;
                }
            }
        }
        false
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Screen {
    Menu,
    Difficulty,
    Game,
    Settings,
    Help,
    Paused,
    Win,
}

struct App {
    save: SaveFile,
    screen: Screen,
    previous_screen: Screen,
    menu_index: usize,
    difficulty_index: usize,
    settings_index: usize,
    selected_row: usize,
    selected_col: usize,
    note_mode: bool,
    message: String,
    should_quit: bool,
    last_started: Instant,
}

impl App {
    fn new(save: SaveFile) -> Self {
        let difficulty_index = DIFFICULTIES
            .iter()
            .position(|difficulty| *difficulty == save.settings.default_difficulty)
            .unwrap_or(1);
        Self {
            save,
            screen: Screen::Menu,
            previous_screen: Screen::Menu,
            menu_index: 0,
            difficulty_index,
            settings_index: 0,
            selected_row: 0,
            selected_col: 0,
            note_mode: false,
            message: String::new(),
            should_quit: false,
            last_started: Instant::now(),
        }
    }

    fn game(&self) -> Option<&Game> {
        self.save.game.as_ref()
    }

    fn game_mut(&mut self) -> Option<&mut Game> {
        self.save.game.as_mut()
    }

    fn status_elapsed(&self) -> u64 {
        self.game()
            .map(|game| {
                game.elapsed_secs
                    + if self.screen == Screen::Game {
                        self.last_started.elapsed().as_secs()
                    } else {
                        0
                    }
            })
            .unwrap_or(0)
    }

    fn settle_elapsed(&mut self) {
        if self.screen == Screen::Game {
            let elapsed = self.last_started.elapsed().as_secs();
            if elapsed > 0 {
                if let Some(game) = self.game_mut() {
                    game.elapsed_secs += elapsed;
                }
                self.last_started = Instant::now();
            }
        }
    }

    fn enter_game(&mut self) {
        self.screen = Screen::Game;
        self.last_started = Instant::now();
    }

    fn lang(&self) -> Language {
        self.save.settings.language
    }
}

fn main() -> io::Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    if matches!(args.first().map(String::as_str), Some("init")) {
        save_file(&SaveFile::default())?;
        println!("已初始化配置: {}", config_path().display());
        return Ok(());
    }
    if matches!(args.first().map(String::as_str), Some("config")) {
        ensure_save_file()?;
        println!("{}", config_path().display());
        return Ok(());
    }
    if matches!(
        args.first().map(String::as_str),
        Some("-h" | "--help" | "help")
    ) {
        println!(
            "tadoku\n\n用法:\n  tadoku        启动终端数独\n  tadoku init   初始化配置\n  tadoku config 输出配置路径"
        );
        return Ok(());
    }

    let save = ensure_save_file()?;
    run_tui(App::new(save))
}

fn run_tui(mut app: App) -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let result = app_loop(&mut terminal, &mut app);
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    result
}

fn app_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> io::Result<()> {
    while !app.should_quit {
        terminal.draw(|frame| draw(frame, app))?;
        if event::poll(Duration::from_millis(180))? {
            if let CEvent::Key(key) = event::read()? {
                handle_key(app, key)?;
            }
        }
        if app.screen == Screen::Game && app.last_started.elapsed() >= Duration::from_secs(5) {
            app.settle_elapsed();
            save_file(&app.save)?;
        }
    }
    app.settle_elapsed();
    save_file(&app.save)
}

fn handle_key(app: &mut App, key: KeyEvent) -> io::Result<()> {
    match app.screen {
        Screen::Menu => handle_menu_key(app, key),
        Screen::Difficulty => handle_difficulty_key(app, key),
        Screen::Game => handle_game_key(app, key),
        Screen::Settings => handle_settings_key(app, key),
        Screen::Help => handle_help_key(app, key),
        Screen::Paused => handle_paused_key(app, key),
        Screen::Win => handle_win_key(app, key),
    }
}

fn handle_menu_key(app: &mut App, key: KeyEvent) -> io::Result<()> {
    match key.code {
        KeyCode::Char('q') | KeyCode::Esc => app.should_quit = true,
        KeyCode::Up | KeyCode::Char('k') => app.menu_index = app.menu_index.saturating_sub(1),
        KeyCode::Down | KeyCode::Char('j') => app.menu_index = (app.menu_index + 1).min(4),
        KeyCode::Enter => match app.menu_index {
            0 => app.screen = Screen::Difficulty,
            1 => {
                if app.save.game.is_some() {
                    app.enter_game();
                } else {
                    app.message = tr(app.lang(), "no_saved").to_string();
                }
            }
            2 => app.screen = Screen::Settings,
            3 => {
                app.previous_screen = Screen::Menu;
                app.screen = Screen::Help;
            }
            4 => app.should_quit = true,
            _ => {}
        },
        _ => {}
    }
    Ok(())
}

fn handle_difficulty_key(app: &mut App, key: KeyEvent) -> io::Result<()> {
    match key.code {
        KeyCode::Esc | KeyCode::Char('q') => app.screen = Screen::Menu,
        KeyCode::Up | KeyCode::Char('k') => {
            app.difficulty_index = app.difficulty_index.saturating_sub(1)
        }
        KeyCode::Down | KeyCode::Char('j') => {
            app.difficulty_index = (app.difficulty_index + 1).min(DIFFICULTIES.len() - 1)
        }
        KeyCode::Enter => {
            let difficulty = DIFFICULTIES[app.difficulty_index];
            app.save.settings.default_difficulty = difficulty;
            app.save.game = Some(Game::new(difficulty));
            app.selected_row = 0;
            app.selected_col = 0;
            app.note_mode = false;
            app.message = tr(app.lang(), "started").to_string();
            app.enter_game();
            save_file(&app.save)?;
        }
        _ => {}
    }
    Ok(())
}

fn handle_game_key(app: &mut App, key: KeyEvent) -> io::Result<()> {
    match key.code {
        KeyCode::Esc | KeyCode::Char('m') => {
            app.settle_elapsed();
            app.screen = Screen::Menu;
        }
        KeyCode::Char('q') => app.should_quit = true,
        KeyCode::Char('?') => {
            app.settle_elapsed();
            app.previous_screen = Screen::Game;
            app.screen = Screen::Help;
        }
        KeyCode::Char('p') => {
            app.settle_elapsed();
            app.screen = Screen::Paused;
        }
        KeyCode::Char('s') => {
            app.settle_elapsed();
            save_file(&app.save)?;
            app.last_started = Instant::now();
            app.message = tr(app.lang(), "saved").to_string();
        }
        KeyCode::Char(' ') => app.note_mode = !app.note_mode,
        KeyCode::Char('c') => check_board(app),
        KeyCode::Char('H') => apply_hint(app)?,
        KeyCode::Left | KeyCode::Char('h') => app.selected_col = app.selected_col.saturating_sub(1),
        KeyCode::Right | KeyCode::Char('l') => app.selected_col = (app.selected_col + 1).min(8),
        KeyCode::Up | KeyCode::Char('k') => app.selected_row = app.selected_row.saturating_sub(1),
        KeyCode::Down | KeyCode::Char('j') => app.selected_row = (app.selected_row + 1).min(8),
        KeyCode::Backspace | KeyCode::Delete | KeyCode::Char('0') => clear_cell(app),
        KeyCode::Char(c) if ('1'..='9').contains(&c) => {
            let value = c as u8 - b'0';
            set_cell(app, value)?;
        }
        _ => {}
    }
    Ok(())
}

fn handle_settings_key(app: &mut App, key: KeyEvent) -> io::Result<()> {
    match key.code {
        KeyCode::Esc | KeyCode::Char('q') => {
            save_file(&app.save)?;
            app.screen = Screen::Menu;
        }
        KeyCode::Up | KeyCode::Char('k') => {
            app.settings_index = app.settings_index.saturating_sub(1)
        }
        KeyCode::Down | KeyCode::Char('j') => app.settings_index = (app.settings_index + 1).min(3),
        KeyCode::Left | KeyCode::Right | KeyCode::Enter => {
            match app.settings_index {
                0 => app.save.settings.highlight_errors = !app.save.settings.highlight_errors,
                1 => app.save.settings.auto_clear_notes = !app.save.settings.auto_clear_notes,
                2 => {
                    let current = DIFFICULTIES
                        .iter()
                        .position(|difficulty| *difficulty == app.save.settings.default_difficulty)
                        .unwrap_or(1);
                    let next = if matches!(key.code, KeyCode::Left) {
                        if current == 0 {
                            DIFFICULTIES.len() - 1
                        } else {
                            current - 1
                        }
                    } else {
                        (current + 1) % DIFFICULTIES.len()
                    };
                    app.save.settings.default_difficulty = DIFFICULTIES[next];
                    app.difficulty_index = next;
                }
                3 => {
                    let current = LANGUAGES
                        .iter()
                        .position(|language| *language == app.save.settings.language)
                        .unwrap_or(0);
                    let next = if matches!(key.code, KeyCode::Left) {
                        if current == 0 {
                            LANGUAGES.len() - 1
                        } else {
                            current - 1
                        }
                    } else {
                        (current + 1) % LANGUAGES.len()
                    };
                    app.save.settings.language = LANGUAGES[next];
                }
                _ => {}
            }
            save_file(&app.save)?;
        }
        _ => {}
    }
    Ok(())
}

fn handle_help_key(app: &mut App, key: KeyEvent) -> io::Result<()> {
    match key.code {
        KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q') | KeyCode::Char('?') => {
            if app.previous_screen == Screen::Game && app.save.game.is_some() {
                app.enter_game();
            } else {
                app.screen = Screen::Menu;
            }
        }
        _ => {}
    }
    Ok(())
}

fn handle_paused_key(app: &mut App, key: KeyEvent) -> io::Result<()> {
    match key.code {
        KeyCode::Esc | KeyCode::Char('m') => app.screen = Screen::Menu,
        KeyCode::Char('q') => app.should_quit = true,
        KeyCode::Enter | KeyCode::Char('p') => app.enter_game(),
        _ => {}
    }
    Ok(())
}

fn handle_win_key(app: &mut App, key: KeyEvent) -> io::Result<()> {
    match key.code {
        KeyCode::Enter => {
            app.screen = Screen::Difficulty;
            app.save.game = None;
            save_file(&app.save)?;
        }
        KeyCode::Esc | KeyCode::Char('m') => {
            app.save.game = None;
            save_file(&app.save)?;
            app.screen = Screen::Menu;
        }
        KeyCode::Char('q') => app.should_quit = true,
        _ => {}
    }
    Ok(())
}

fn set_cell(app: &mut App, value: u8) -> io::Result<()> {
    let row = app.selected_row;
    let col = app.selected_col;
    let note_mode = app.note_mode;
    let auto_clear_notes = app.save.settings.auto_clear_notes;
    let lang = app.lang();
    let mut message = None;
    let mut won = false;

    if let Some(game) = app.game_mut() {
        if game.fixed[row][col] {
            message = Some(tr(lang, "fixed_change").to_string());
        } else if note_mode {
            let bit = 1_u16 << value;
            game.notes[row][col] ^= bit;
        } else {
            game.board[row][col] = value;
            game.notes[row][col] = 0;
            if value != game.solution[row][col] {
                game.mistakes += 1;
                message = Some(tr(lang, "wrong_value").to_string());
            } else if auto_clear_notes {
                clear_related_notes(game, row, col, value);
            }
            won = game.is_complete();
        }
    }

    if let Some(message) = message {
        app.message = message;
    }
    if won {
        app.settle_elapsed();
        app.screen = Screen::Win;
        app.message = tr(lang, "complete").to_string();
    }
    save_file(&app.save)
}

fn clear_cell(app: &mut App) {
    let row = app.selected_row;
    let col = app.selected_col;
    let lang = app.lang();
    if let Some(game) = app.game_mut() {
        if game.fixed[row][col] {
            app.message = tr(lang, "fixed_clear").to_string();
            return;
        }
        game.board[row][col] = 0;
        game.notes[row][col] = 0;
    }
}

fn check_board(app: &mut App) {
    let lang = app.lang();
    let Some(game) = app.game() else {
        return;
    };
    let wrong = (0..9)
        .flat_map(|row| (0..9).map(move |col| (row, col)))
        .filter(|(row, col)| {
            let value = game.board[*row][*col];
            value != 0 && value != game.solution[*row][*col]
        })
        .count();
    let conflicts = (0..9)
        .flat_map(|row| (0..9).map(move |col| (row, col)))
        .filter(|(row, col)| game.conflicts_at(*row, *col))
        .count();
    app.message = if wrong == 0 && conflicts == 0 {
        tr(lang, "no_errors").to_string()
    } else {
        match lang {
            Language::Zh => format!("发现 {wrong} 个错误、{conflicts} 个冲突格。"),
            Language::En => format!("Found {wrong} wrong cells and {conflicts} conflict cells."),
            Language::Ja => format!("{wrong} 個のミス、{conflicts} 個の衝突マスがあります。"),
        }
    };
}

fn apply_hint(app: &mut App) -> io::Result<()> {
    let lang = app.lang();
    let selected_row = app.selected_row;
    let selected_col = app.selected_col;
    let mut hinted = false;
    let mut won = false;
    let mut hint_position = None;
    if let Some(game) = app.game_mut() {
        let mut target = if game.board[selected_row][selected_col] == 0
            || game.board[selected_row][selected_col] != game.solution[selected_row][selected_col]
        {
            Some((selected_row, selected_col))
        } else {
            None
        };
        if target.is_none() {
            target = (0..9)
                .flat_map(|row| (0..9).map(move |col| (row, col)))
                .find(|(row, col)| game.board[*row][*col] != game.solution[*row][*col]);
        }
        if let Some((row, col)) = target {
            game.board[row][col] = game.solution[row][col];
            game.notes[row][col] = 0;
            game.hints += 1;
            clear_related_notes(game, row, col, game.solution[row][col]);
            hint_position = Some((row, col));
            hinted = true;
            won = game.is_complete();
        }
    }
    if let Some((row, col)) = hint_position {
        app.selected_row = row;
        app.selected_col = col;
    }
    if hinted {
        app.message = tr(lang, "hint_filled").to_string();
    } else {
        app.message = tr(lang, "no_hint").to_string();
    }
    if won {
        app.settle_elapsed();
        app.screen = Screen::Win;
    }
    save_file(&app.save)
}

fn clear_related_notes(game: &mut Game, row: usize, col: usize, value: u8) {
    let mask = !(1_u16 << value);
    for index in 0..9 {
        game.notes[row][index] &= mask;
        game.notes[index][col] &= mask;
    }
    let box_row = row / 3 * 3;
    let box_col = col / 3 * 3;
    for r in box_row..box_row + 3 {
        for c in box_col..box_col + 3 {
            game.notes[r][c] &= mask;
        }
    }
}

fn draw(frame: &mut Frame, app: &App) {
    match app.screen {
        Screen::Menu => draw_menu(frame, app),
        Screen::Difficulty => draw_difficulty(frame, app),
        Screen::Game => draw_game(frame, app),
        Screen::Settings => draw_settings(frame, app),
        Screen::Help => draw_help(frame, app),
        Screen::Paused => draw_paused(frame, app),
        Screen::Win => draw_win(frame, app),
    }
}

fn centered_rect(area: Rect, width: u16, height: u16) -> Rect {
    if area.width < 24 || area.height < 10 {
        return area;
    }
    let w = width.min(area.width.saturating_sub(4)).max(24);
    let h = height.min(area.height.saturating_sub(2)).max(10);
    Rect {
        x: area.x + area.width.saturating_sub(w) / 2,
        y: area.y + area.height.saturating_sub(h) / 2,
        width: w.min(area.width),
        height: h.min(area.height),
    }
}

fn title_lines() -> Vec<Line<'static>> {
    TITLE_ART
        .iter()
        .map(|line| Line::from(*line).alignment(Alignment::Center))
        .collect()
}

fn draw_menu(frame: &mut Frame, app: &App) {
    let lang = app.lang();
    let area = centered_rect(frame.area(), 66, 24);
    frame.render_widget(Clear, area);
    frame.render_widget(Block::default().borders(Borders::ALL), area);
    let inner = area.inner(Margin {
        vertical: 1,
        horizontal: 3,
    });
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(6),
            Constraint::Length(4),
            Constraint::Min(7),
            Constraint::Length(2),
        ])
        .split(inner);

    frame.render_widget(Paragraph::new(title_lines()), rows[0]);
    let summary = if let Some(game) = app.game() {
        format!(
            "{}: {} · {}/81 · {} {} · {} {} · {} {}",
            tr(lang, "current"),
            game.difficulty.label(lang),
            game.filled_count(),
            tr(lang, "elapsed"),
            format_time(app.status_elapsed()),
            tr(lang, "mistakes"),
            game.mistakes,
            tr(lang, "hints"),
            game.hints
        )
    } else {
        format!(
            "{} · {}: {}",
            tr(lang, "no_save"),
            tr(lang, "default_difficulty"),
            app.save.settings.default_difficulty.label(lang)
        )
    };
    frame.render_widget(
        Paragraph::new(summary).alignment(Alignment::Center),
        rows[1],
    );
    let menu_items = [
        tr(lang, "menu_new"),
        tr(lang, "menu_continue"),
        tr(lang, "menu_settings"),
        tr(lang, "menu_help"),
        tr(lang, "menu_quit"),
    ];
    draw_select_list(frame, rows[2], &menu_items, app.menu_index);
    let footer = if app.message.is_empty() {
        tr(lang, "menu_footer")
    } else {
        app.message.as_str()
    };
    frame.render_widget(Paragraph::new(footer).alignment(Alignment::Center), rows[3]);
}

fn draw_difficulty(frame: &mut Frame, app: &App) {
    let lang = app.lang();
    let area = centered_rect(frame.area(), 54, 18);
    frame.render_widget(Clear, area);
    frame.render_widget(
        Block::default()
            .title(format!(" {} ", tr(lang, "new_game")))
            .borders(Borders::ALL),
        area,
    );
    let inner = area.inner(Margin {
        vertical: 1,
        horizontal: 3,
    });
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Min(6),
            Constraint::Length(2),
        ])
        .split(inner);
    frame.render_widget(
        Paragraph::new(tr(lang, "choose_difficulty")).alignment(Alignment::Center),
        rows[0],
    );
    let labels = DIFFICULTIES
        .iter()
        .map(|difficulty| difficulty.label(lang))
        .collect::<Vec<_>>();
    draw_select_list(frame, rows[1], &labels, app.difficulty_index);
    frame.render_widget(
        Paragraph::new(tr(lang, "difficulty_footer")).alignment(Alignment::Center),
        rows[2],
    );
}

fn draw_select_list(frame: &mut Frame, area: Rect, labels: &[&str], selected: usize) {
    let items = labels
        .iter()
        .enumerate()
        .map(|(index, label)| {
            if index == selected {
                ListItem::new(Line::from(vec![
                    Span::raw("> "),
                    Span::styled(*label, Style::default().add_modifier(Modifier::BOLD)),
                ]))
            } else {
                ListItem::new(format!("  {label}"))
            }
        })
        .collect::<Vec<_>>();
    let mut state = ListState::default();
    state.select(Some(selected));
    frame.render_stateful_widget(List::new(items).highlight_symbol(""), area, &mut state);
}

fn draw_game(frame: &mut Frame, app: &App) {
    let Some(game) = app.game() else {
        draw_menu(frame, app);
        return;
    };
    let area = frame.area();
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Min(37),
            Constraint::Length(2),
            Constraint::Length(34),
        ])
        .split(area);
    let left = columns[0].inner(Margin {
        vertical: 1,
        horizontal: 2,
    });
    let board_area = fit_board(left);
    draw_board(frame, board_area, app, game);

    let side = columns[2].inner(Margin {
        vertical: 1,
        horizontal: 1,
    });
    draw_side_panel(frame, side, app, game);
}

fn fit_board(area: Rect) -> Rect {
    let width = 37.min(area.width);
    let height = 13.min(area.height);
    Rect {
        x: area.x + area.width.saturating_sub(width) / 2,
        y: area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    }
}

fn draw_board(frame: &mut Frame, area: Rect, app: &App, game: &Game) {
    let mut lines = Vec::new();
    lines.push(Line::from("+-----------+-----------+-----------+"));
    for row in 0..9 {
        let mut spans = Vec::new();
        for col in 0..9 {
            if col % 3 == 0 {
                spans.push(Span::raw("|"));
            }
            let value = game.board[row][col];
            let text = if value == 0 {
                note_preview(game.notes[row][col])
            } else {
                format!(" {value} ")
            };
            let style = cell_style(app, game, row, col);
            spans.push(Span::styled(text, style));
            if col % 3 != 2 {
                spans.push(Span::raw(" "));
            }
        }
        spans.push(Span::raw("|"));
        lines.push(Line::from(spans));
        if row % 3 == 2 && row != 8 {
            lines.push(Line::from("+-----------+-----------+-----------+"));
        }
    }
    lines.push(Line::from("+-----------+-----------+-----------+"));
    frame.render_widget(Paragraph::new(lines).alignment(Alignment::Center), area);
}

fn cell_style(app: &App, game: &Game, row: usize, col: usize) -> Style {
    let mut style = Style::default();
    let selected = row == app.selected_row && col == app.selected_col;
    let same_unit = row == app.selected_row
        || col == app.selected_col
        || (row / 3 == app.selected_row / 3 && col / 3 == app.selected_col / 3);
    let same_number = game.board[row][col] != 0
        && game.board[row][col] == game.board[app.selected_row][app.selected_col];

    if same_unit {
        style = style.bg(Color::DarkGray);
    }
    if same_number {
        style = style.bg(Color::Blue);
    }
    if game.fixed[row][col] {
        style = style.fg(Color::White).add_modifier(Modifier::BOLD);
    } else if game.board[row][col] != 0 {
        style = style.fg(Color::Cyan);
    } else {
        style = style.fg(Color::Gray);
    }
    if app.save.settings.highlight_errors
        && game.board[row][col] != 0
        && game.board[row][col] != game.solution[row][col]
    {
        style = style.fg(Color::Red).add_modifier(Modifier::BOLD);
    } else if app.save.settings.highlight_errors && game.conflicts_at(row, col) {
        style = style.fg(Color::Yellow).add_modifier(Modifier::BOLD);
    }
    if selected {
        style = if app.note_mode {
            style
                .bg(Color::LightBlue)
                .fg(Color::Black)
                .add_modifier(Modifier::BOLD)
        } else {
            style
                .bg(Color::White)
                .fg(Color::Black)
                .add_modifier(Modifier::BOLD)
        };
    }
    style
}

fn note_preview(mask: u16) -> String {
    if mask == 0 {
        return " . ".to_string();
    }
    let notes = (1..=9)
        .filter(|value| mask & (1_u16 << value) != 0)
        .map(|value| char::from(b'0' + value as u8))
        .take(3)
        .collect::<String>();
    format!("{notes:<3}")
}

fn draw_side_panel(frame: &mut Frame, area: Rect, app: &App, game: &Game) {
    let lang = app.lang();
    let mode = if app.note_mode {
        tr(lang, "note")
    } else {
        tr(lang, "entry")
    };
    let selected_value = game.board[app.selected_row][app.selected_col];
    let selected = if selected_value == 0 {
        tr(lang, "empty").to_string()
    } else {
        selected_value.to_string()
    };
    let content = vec![
        Line::from(Span::styled(
            "Tadoku",
            Style::default().add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(format!(
            "{}: {}",
            tr(lang, "difficulty"),
            game.difficulty.label(lang)
        )),
        Line::from(format!(
            "{}: {}/81",
            tr(lang, "progress"),
            game.filled_count()
        )),
        Line::from(format!(
            "{}: {}",
            tr(lang, "elapsed"),
            format_time(app.status_elapsed())
        )),
        Line::from(format!("{}: {}", tr(lang, "mistakes"), game.mistakes)),
        Line::from(format!("{}: {}", tr(lang, "hints"), game.hints)),
        Line::from(format!("{}: {mode}", tr(lang, "mode"))),
        Line::from(format!(
            "{}: R{} C{} · {}",
            tr(lang, "position"),
            app.selected_row + 1,
            app.selected_col + 1,
            selected
        )),
        Line::from(""),
        Line::from(tr(lang, "move_help")),
        Line::from(tr(lang, "input_help")),
        Line::from(tr(lang, "clear_help")),
        Line::from(tr(lang, "note_help")),
        Line::from(tr(lang, "check_help")),
        Line::from(tr(lang, "hint_help")),
        Line::from(tr(lang, "pause_help")),
        Line::from(tr(lang, "help_help")),
        Line::from(tr(lang, "save_help")),
        Line::from(tr(lang, "menu_help_line")),
        Line::from(""),
        Line::from(if app.message.is_empty() {
            tr(lang, "autosave")
        } else {
            app.message.as_str()
        }),
    ];
    frame.render_widget(
        Paragraph::new(content)
            .block(
                Block::default()
                    .title(format!(" {} ", tr(lang, "status")))
                    .borders(Borders::ALL),
            )
            .wrap(Wrap { trim: true }),
        area,
    );
}

fn draw_settings(frame: &mut Frame, app: &App) {
    let lang = app.lang();
    let area = centered_rect(frame.area(), 64, 18);
    frame.render_widget(Clear, area);
    frame.render_widget(
        Block::default()
            .title(format!(" {} ", tr(lang, "settings")))
            .borders(Borders::ALL),
        area,
    );
    let inner = area.inner(Margin {
        vertical: 1,
        horizontal: 3,
    });
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(8), Constraint::Length(2)])
        .split(inner);
    let labels = [
        format!(
            "{}: {}",
            tr(lang, "highlight_errors"),
            yes_no(app.save.settings.highlight_errors, lang)
        ),
        format!(
            "{}: {}",
            tr(lang, "auto_clear_notes"),
            yes_no(app.save.settings.auto_clear_notes, lang)
        ),
        format!(
            "{}: {}",
            tr(lang, "default_difficulty"),
            app.save.settings.default_difficulty.label(lang)
        ),
        format!(
            "{}: {}",
            tr(lang, "language"),
            app.save.settings.language.label()
        ),
    ];
    let refs = labels.iter().map(String::as_str).collect::<Vec<_>>();
    draw_select_list(frame, rows[0], &refs, app.settings_index);
    frame.render_widget(
        Paragraph::new(tr(lang, "settings_footer")).alignment(Alignment::Center),
        rows[1],
    );
}

fn draw_help(frame: &mut Frame, app: &App) {
    let lang = app.lang();
    let area = centered_rect(frame.area(), 78, 24);
    frame.render_widget(Clear, area);
    let text = vec![
        Line::from(tr(lang, "help_heading")),
        Line::from(""),
        Line::from(tr(lang, "help_goal")),
        Line::from(""),
        Line::from(tr(lang, "help_move")),
        Line::from(tr(lang, "help_input")),
        Line::from(tr(lang, "help_note")),
        Line::from(tr(lang, "help_check")),
        Line::from(tr(lang, "help_hint")),
        Line::from(tr(lang, "help_flow")),
        Line::from(""),
        Line::from(tr(lang, "help_back")),
    ];
    frame.render_widget(
        Paragraph::new(text)
            .block(
                Block::default()
                    .title(format!(" {} ", tr(lang, "help_title")))
                    .borders(Borders::ALL),
            )
            .alignment(Alignment::Left)
            .wrap(Wrap { trim: true }),
        area,
    );
}

fn draw_paused(frame: &mut Frame, app: &App) {
    let lang = app.lang();
    let area = centered_rect(frame.area(), 48, 12);
    frame.render_widget(Clear, area);
    let text = vec![
        Line::from(tr(lang, "paused")).alignment(Alignment::Center),
        Line::from(""),
        Line::from(format!(
            "{}: {}",
            tr(lang, "paused_elapsed"),
            format_time(app.status_elapsed())
        ))
        .alignment(Alignment::Center),
        Line::from(""),
        Line::from(tr(lang, "paused_footer")).alignment(Alignment::Center),
    ];
    frame.render_widget(
        Paragraph::new(text).block(Block::default().borders(Borders::ALL)),
        area,
    );
}

fn draw_win(frame: &mut Frame, app: &App) {
    let lang = app.lang();
    let area = centered_rect(frame.area(), 54, 14);
    frame.render_widget(Clear, area);
    let game = app.game();
    let stats = game
        .map(|game| {
            format!(
                "{} · {} {} · {} {} · {} {}",
                game.difficulty.label(lang),
                tr(lang, "elapsed"),
                format_time(app.status_elapsed()),
                tr(lang, "mistakes"),
                game.mistakes,
                tr(lang, "hints"),
                game.hints
            )
        })
        .unwrap_or_else(|| tr(lang, "complete").to_string());
    let text = vec![
        Line::from(tr(lang, "complete")).alignment(Alignment::Center),
        Line::from(""),
        Line::from(stats).alignment(Alignment::Center),
        Line::from(""),
        Line::from(tr(lang, "win_footer")).alignment(Alignment::Center),
    ];
    frame.render_widget(
        Paragraph::new(text).block(Block::default().borders(Borders::ALL)),
        area,
    );
}

fn yes_no(value: bool, lang: Language) -> &'static str {
    if value {
        tr(lang, "on")
    } else {
        tr(lang, "off")
    }
}

fn format_time(total: u64) -> String {
    let hours = total / 3600;
    let minutes = total % 3600 / 60;
    let seconds = total % 60;
    if hours > 0 {
        format!("{hours:02}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes:02}:{seconds:02}")
    }
}

fn config_path() -> PathBuf {
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("tadoku").join("save.json")
}

fn ensure_save_file() -> io::Result<SaveFile> {
    let path = config_path();
    if !path.exists() {
        let save = SaveFile::default();
        save_file(&save)?;
        return Ok(save);
    }
    let data = fs::read_to_string(&path)?;
    Ok(serde_json::from_str(&data).unwrap_or_default())
}

fn save_file(save: &SaveFile) -> io::Result<()> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let data = serde_json::to_string_pretty(save)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    fs::write(path, data)
}

fn generate_puzzle(difficulty: Difficulty) -> (Grid, Grid) {
    let mut solution = [[0; 9]; 9];
    fill_grid(&mut solution);
    let mut puzzle = solution;
    let mut cells = (0..81).collect::<Vec<_>>();
    cells.shuffle(&mut thread_rng());
    let target_givens = difficulty.givens();

    for cell in cells {
        if count_givens(&puzzle) <= target_givens {
            break;
        }
        let row = cell / 9;
        let col = cell % 9;
        let backup = puzzle[row][col];
        puzzle[row][col] = 0;
        let mut probe = puzzle;
        if count_solutions(&mut probe, 2) != 1 {
            puzzle[row][col] = backup;
        }
    }
    (puzzle, solution)
}

fn fill_grid(grid: &mut Grid) -> bool {
    let Some((row, col)) = find_empty(grid) else {
        return true;
    };
    let mut values = (1..=9).collect::<Vec<_>>();
    values.shuffle(&mut thread_rng());
    for value in values {
        if is_valid(grid, row, col, value) {
            grid[row][col] = value;
            if fill_grid(grid) {
                return true;
            }
            grid[row][col] = 0;
        }
    }
    false
}

fn count_solutions(grid: &mut Grid, limit: u8) -> u8 {
    let Some((row, col)) = find_empty_min_candidates(grid) else {
        return 1;
    };
    let mut count = 0;
    for value in 1..=9 {
        if is_valid(grid, row, col, value) {
            grid[row][col] = value;
            count += count_solutions(grid, limit);
            grid[row][col] = 0;
            if count >= limit {
                return count;
            }
        }
    }
    count
}

fn find_empty(grid: &Grid) -> Option<(usize, usize)> {
    for row in 0..9 {
        for col in 0..9 {
            if grid[row][col] == 0 {
                return Some((row, col));
            }
        }
    }
    None
}

fn find_empty_min_candidates(grid: &Grid) -> Option<(usize, usize)> {
    let mut best = None;
    let mut best_count = 10;
    for row in 0..9 {
        for col in 0..9 {
            if grid[row][col] == 0 {
                let count = (1..=9)
                    .filter(|value| is_valid(grid, row, col, *value))
                    .count();
                if count < best_count {
                    best = Some((row, col));
                    best_count = count;
                    if count == 0 {
                        return best;
                    }
                }
            }
        }
    }
    best
}

fn is_valid(grid: &Grid, row: usize, col: usize, value: u8) -> bool {
    for index in 0..9 {
        if grid[row][index] == value || grid[index][col] == value {
            return false;
        }
    }
    let box_row = row / 3 * 3;
    let box_col = col / 3 * 3;
    for r in box_row..box_row + 3 {
        for c in box_col..box_col + 3 {
            if grid[r][c] == value {
                return false;
            }
        }
    }
    true
}

fn count_givens(grid: &Grid) -> usize {
    grid.iter().flatten().filter(|value| **value != 0).count()
}

#[allow(dead_code)]
fn random_cell() -> (usize, usize) {
    let index = thread_rng().gen_range(0..81);
    (index / 9, index % 9)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_puzzles_have_unique_solution() {
        for difficulty in DIFFICULTIES {
            let (puzzle, solution) = generate_puzzle(*difficulty);
            assert_eq!(count_givens(&puzzle), difficulty.givens());
            let mut probe = puzzle;
            assert_eq!(count_solutions(&mut probe, 2), 1);
            assert!(solution
                .iter()
                .flatten()
                .all(|value| (1..=9).contains(value)));
        }
    }

    #[test]
    fn time_format_is_readable() {
        assert_eq!(format_time(59), "00:59");
        assert_eq!(format_time(61), "01:01");
        assert_eq!(format_time(3661), "01:01:01");
    }
}
