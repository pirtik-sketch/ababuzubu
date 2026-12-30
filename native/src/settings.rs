//! "Экономия памяти": what costs memory and traffic, each switchable. Kept in
//! `native-settings.json` next to the keys, but never inside `config.json`,
//! which holds the API keys and is not ours to rewrite.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ababuzubu_core::tr;
use serde::{Deserialize, Serialize};
use slint::{ModelRc, VecModel};

use crate::{AppWindow, SaverOption, menus, ui, with_app};

const FILE: &str = "native-settings.json";
/// How many chats from the top get their history fetched ahead of time.
pub const PREFETCH_CHATS: usize = 10;
/// Matches the first page a chat loads when opened.
pub const PREFETCH_PAGE: usize = 50;

static DIR: OnceLock<PathBuf> = OnceLock::new();

/// Remembers the config folder; call once at startup.
pub fn set_dir(dir: PathBuf) {
    let _ = DIR.set(dir);
}

/// The config folder, once `set_dir` has run.
pub fn dir() -> Option<&'static Path> {
    DIR.get().map(PathBuf::as_path)
}

/// Same keys and defaults as the WebView client's settings.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub avatars: bool,
    #[serde(rename = "autoloadImages")]
    pub autoload_images: bool,
    #[serde(rename = "autoplayGifs")]
    pub autoplay_gifs: bool,
    #[serde(rename = "loadStickers")]
    pub load_stickers: bool,
    #[serde(rename = "customEmoji")]
    pub custom_emoji: bool,
    #[serde(rename = "prefetchChats")]
    pub prefetch_chats: bool,
    /// OpenGL renderer instead of the software one; read once at start-up.
    #[serde(rename = "gpuRender")]
    pub gpu_render: bool,
    /// "Выключить все уведомления": no system notifications at all.
    #[serde(rename = "muteAll")]
    pub mute_all: bool,
    /// Start with the system, hidden in the tray.
    pub autostart: bool,
    /// The light look (as in the WebView build); dark by default.
    #[serde(rename = "lightTheme")]
    pub light_theme: bool,
    /// Telegram Web K look (graphite panels + lavender-purple accent).
    #[serde(rename = "webkTheme")]
    pub webk_theme: bool,
    /// Pure black instead of dark grey, for OLED screens.
    pub amoled: bool,
    /// The accent colour: 0 is the theme's own, then `Theme.accents`.
    pub accent: i32,
    /// How fast voice messages play.
    #[serde(rename = "voiceSpeed")]
    pub voice_speed: f32,
    /// "small", "normal" or "large" message text.
    #[serde(rename = "textSize")]
    pub text_size: String,
    /// Minutes of idle time before the passcode locks the app (0 = never).
    #[serde(rename = "autoLock")]
    pub auto_lock: u32,
    /// "" (the system's), "tr" or "en".
    pub language: String,
    /// Player volume (0.0..=1.0), remembered across runs.
    #[serde(rename = "playerVolume")]
    pub player_volume: f32,
    /// Player repeat mode: "off", "all", or "one".
    #[serde(rename = "playerRepeat")]
    pub player_repeat: String,
    /// Custom UI scale set by Ctrl+wheel; `None` uses `text_size`.
    #[serde(rename = "uiScale")]
    pub ui_scale: Option<f32>,
    /// Single-column compact layout for small screens and handhelds.
    #[serde(rename = "compactMode")]
    pub compact_mode: bool,
    /// User-dragged chat sidebar width in logical pixels (76..=480).
    #[serde(rename = "sidebarWidth")]
    pub sidebar_width: Option<i32>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            avatars: true,
            autoload_images: true,
            autoplay_gifs: true,
            load_stickers: true,
            custom_emoji: false,
            prefetch_chats: true,
            gpu_render: true,
            mute_all: false,
            autostart: false,
            light_theme: false,
            webk_theme: true,
            amoled: false,
            accent: 0,
            voice_speed: 1.0,
            text_size: "normal".to_owned(),
            auto_lock: 60,
            language: String::new(),
            player_volume: 1.0,
            player_repeat: "off".to_owned(),
            ui_scale: None,
            compact_mode: false,
            sidebar_width: None,
        }
    }
}

impl Settings {
    /// Defaults when the file is missing or unreadable.
    pub fn load_from(dir: &Path) -> Self {
        std::fs::read_to_string(dir.join(FILE))
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save_to(&self, dir: &Path) {
        if let Ok(text) = serde_json::to_string_pretty(self) {
            // Kept for this session only if the disk refuses.
            let _ = std::fs::write(dir.join(FILE), text);
        }
    }

    pub fn load() -> Self {
        DIR.get().map(|dir| Self::load_from(dir)).unwrap_or_default()
    }

    pub fn save(&self) {
        if let Some(dir) = DIR.get() {
            self.save_to(dir);
        }
    }

    fn flag(&mut self, key: &str) -> Option<&mut bool> {
        Some(match key {
            "avatars" => &mut self.avatars,
            "autoloadImages" => &mut self.autoload_images,
            "autoplayGifs" => &mut self.autoplay_gifs,
            "loadStickers" => &mut self.load_stickers,
            "customEmoji" => &mut self.custom_emoji,
            "prefetchChats" => &mut self.prefetch_chats,
            "gpuRender" => &mut self.gpu_render,
            "muteAll" => &mut self.mute_all,
            "autostart" => &mut self.autostart,
            "lightTheme" => &mut self.light_theme,
            "webkTheme" => &mut self.webk_theme,
            "amoled" => &mut self.amoled,
            "compactMode" => &mut self.compact_mode,
            _ => return None,
        })
    }

    /// The rows of the saver window.
    pub fn options(&self) -> Vec<SaverOption> {
        let mut copy = self.clone();
        let rows = [
            ("avatars", tr!("Profile pictures"), tr!("Without them, a coloured circle with a letter.")),
            ("autoloadImages", tr!("Load images automatically"), tr!("Without this, an image or a video preview loads on click. Works together with pictures.")),
            ("autoplayGifs", tr!("Play GIFs and stickers"), tr!("Without this, they stay still until you open them. Works together with pictures.")),
            ("loadStickers", tr!("Load stickers"), tr!("Without this, stickers are not downloaded and show as a text placeholder.")),
            ("customEmoji", tr!("Custom emoji in reactions"), tr!("The pictures of such reactions; click to add the same one. Without this, a single ✨ with the total count. Works together with reactions.")),
            ("prefetchChats", tr!("Preload top chats"), tr!("The top ten chats open at once, without waiting for the network.")),
            ("gpuRender", tr!("GPU rendering"), tr!("Smoother scrolling and colour emoji, but the OpenGL driver adds about 75 MB of RAM. Applies after a restart.")),
            ("muteAll", tr!("Turn off all notifications"), tr!("System notifications about new messages are not shown.")),
            ("autostart", tr!("Start with the system"), tr!("Ababuzubü starts when you sign in to the system and waits in the tray; the window does not open.")),
            ("lightTheme", tr!("Light theme"), tr!("A light look instead of the dark one.")),
            ("webkTheme", tr!("Telegram Web K theme"), tr!("Dark graphite look with purple accent inspired by Telegram Web K.")),
            ("amoled", tr!("Pure black theme"), tr!("Black instead of dark grey: saves power on OLED screens. Not with the light theme.")),
            ("compactMode", tr!("Compact mode"), tr!("Single-column layout: shows either the chat list or the open chat. Good for small screens and handhelds.")),
        ];
        rows.into_iter()
            .map(|(key, title, note)| SaverOption {
                on: copy.flag(key).is_some_and(|f| *f),
                key: key.into(),
                title: title.as_str().into(),
                group: group(key).into(),
                // About 34 characters fit a line of the settings column.
                note_lines: (note.chars().count() as i32 + 33) / 34,
                note: note.as_str().into(),
            })
            .collect()
    }
}

/// On disk while a window drawn by the GPU is opening. Still there at the
/// next start: the last one failed (a broken OpenGL driver).
const GPU_MARK: &str = "gpu-starting";

/// Whether to draw with the GPU this time. After a failed start the setting
/// is turned off, so the window opens with the software renderer.
pub fn gpu_begin() -> bool {
    DIR.get().map_or_else(|| Settings::load().gpu_render, |dir| gpu_begin_in(dir))
}

fn gpu_begin_in(dir: &Path) -> bool {
    let mut settings = Settings::load_from(dir);
    if !settings.gpu_render {
        return false;
    }
    let mark = dir.join(GPU_MARK);
    if mark.exists() {
        settings.gpu_render = false;
        settings.save_to(dir);
        let _ = std::fs::remove_file(mark);
        return false;
    }
    let _ = std::fs::create_dir_all(dir);
    let _ = std::fs::write(mark, b"");
    true
}

/// Whether the window that just failed was drawn by the GPU.
pub fn gpu_failed() -> bool {
    DIR.get().is_some_and(|dir| dir.join(GPU_MARK).exists())
}

/// The window works: the next start may use the GPU again.
pub fn gpu_worked() {
    if let Some(dir) = DIR.get() {
        let _ = std::fs::remove_file(dir.join(GPU_MARK));
    }
}

/// The settings page an option is on.
fn group(key: &str) -> &'static str {
    match key {
        "muteAll" => "notifications",
        "gpuRender" | "autostart" | "lightTheme" | "webkTheme" | "amoled" | "compactMode" => "general",
        _ => "data",
    }
}

/// "Как в системе" or the language's own name.
pub fn language_label(setting: &str) -> String {
    match crate::i18n::LANGUAGES.iter().find(|(code, _)| *code == setting) {
        Some((_, name)) => (*name).to_owned(),
        None => ababuzubu_core::tr!("As in the system"),
    }
}

/// "Язык": saves the chosen language code (`""` = system, or one of `i18n::LANGUAGES`).
fn select_language(code: slint::SharedString) {
    let valid = if crate::i18n::LANGUAGES.iter().any(|(c, _)| *c == code.as_str()) {
        code.as_str()
    } else {
        ""
    };
    let Some(setting) = with_app(|app| {
        if app.settings.language == valid {
            return None;
        }
        app.settings.language = valid.to_owned();
        app.settings.save();
        Some(app.settings.language.clone())
    })
    .flatten() else {
        return;
    };
    crate::i18n::set_language(&setting);
    if let Some(ui) = ui() {
        ui.set_language_label(language_label(&setting).into());
        ui.set_language_code(setting.into());
    }
    crate::relabel();
}

/// "Accent colour" in the settings and in the command palette.
fn pick_accent(index: i32) {
    with_app(|app| {
        app.settings.accent = index;
        app.settings.save();
    });
    if let Some(ui) = ui() {
        apply_look(&ui);
    }
}

pub fn wire(window: &AppWindow) {
    slint::ComponentHandle::global::<crate::Theme>(window).on_pick_accent(pick_accent);
    window.on_cycle_text_size(cycle_text_size);
    window.on_zoom_ui(zoom_ui);
    window.on_save_sidebar_width(|width| {
        let clamped = (width.round() as i32).clamp(76, 480);
        with_app(|app| {
            app.settings.sidebar_width = Some(clamped);
            app.settings.save();
        });
    });
    let lang = Settings::load().language;
    window.on_select_language(select_language);
    window.set_language_label(language_label(&lang).into());
    window.set_language_code(lang.into());
    apply_look(window);
    // "Экономия памяти" in the burger menu opens the settings on that page.
    window.on_open_saver(|| {
        if let Some(ui) = ui() {
            fill(&ui);
            ui.set_cache_text(crate::menus::format_size(crate::tg().cache_size()).into());
            ui.set_settings_page("data".into());
            ui.set_settings_open(true);
        }
    });
    window.on_saver_toggle(|key| {
        let Some(Some(on)) = with_app(|app| {
            let flag = app.settings.flag(&key)?;
            *flag = !*flag;
            let on = *flag;
            app.settings.save();
            Some(on)
        }) else {
            return;
        };
        if let Some(ui) = ui() {
            fill(&ui);
        }
        match key.as_str() {
            "avatars" => apply_avatars(on),
            "muteAll" => crate::notify::set_mute_all(on),
            "autostart" => crate::autostart::set(on),
            "prefetchChats" if on => crate::prefetch_top(),
            "lightTheme" | "webkTheme" | "amoled" => {
                if let Some(ui) = ui() {
                    apply_look(&ui);
                }
            }
            "compactMode" => {
                if let Some(ui) = ui() {
                    ui.set_compact_mode(on);
                }
            }
            // Custom emoji reactions: pictures, or one ✨ for all of them.
            "customEmoji" => {
                with_app(|app| {
                    if !on {
                        crate::reactions::drop_pictures(app);
                    }
                    app.refresh_all_rows();
                });
            }
            // Cells waiting for a click start loading, or the other way round.
            "autoloadImages" | "loadStickers" => {
                with_app(|app| app.refresh_all_rows());
            }
            _ => {}
        }
    });
}

/// The message text scale of a "Text size" choice (slightly more compact by default).
fn scale(size: &str) -> f32 {
    match size {
        "small" => 0.82,
        "large" => 1.05,
        _ => 0.9,
    }
}

fn size_label(size: &str) -> String {
    match size {
        "small" => tr!("Small"),
        "large" => tr!("Large"),
        _ => tr!("Normal"),
    }
}

/// Puts the theme and the text size from the settings on screen.
pub fn apply_look(ui: &AppWindow) {
    use slint::ComponentHandle;
    let Some((light, webk, amoled, accent, size, ui_scale, compact, sidebar_width)) = with_app(|app| {
        (
            app.settings.light_theme,
            app.settings.webk_theme,
            app.settings.amoled,
            app.settings.accent,
            app.settings.text_size.clone(),
            app.settings.ui_scale,
            app.settings.compact_mode,
            app.settings.sidebar_width,
        )
    }) else {
        return;
    };
    let theme = ui.global::<crate::Theme>();
    theme.set_light(light);
    theme.set_webk(webk);
    theme.set_amoled(amoled);
    theme.set_accent_index(accent.clamp(0, theme.get_accent_count()));
    theme.set_scale(ui_scale.unwrap_or_else(|| scale(&size)));
    ui.set_text_size_label(size_label(&size).into());
    ui.set_compact_mode(compact);
    let default_sidebar = if webk { 344 } else { 378 };
    ui.set_sidebar_width(sidebar_width.unwrap_or(default_sidebar).clamp(76, 480) as f32);
}

/// Adjusts the interface scale with Ctrl+wheel over the chat or chat list.
fn zoom_ui(delta: f32) {
    if delta == 0.0 {
        return;
    }
    with_app(|app| {
        let current = app.settings.ui_scale.unwrap_or_else(|| scale(&app.settings.text_size));
        let step = if delta > 0.0 { 0.05 } else { -0.05 };
        let next = ((current + step).clamp(0.6, 1.6) * 100.0).round() / 100.0;
        app.settings.ui_scale = Some(next);
        app.settings.save();
    });
    if let Some(ui) = ui() {
        apply_look(&ui);
    }
}

/// "Размер текста" in the settings: normal → large → small → normal.
fn cycle_text_size() {
    with_app(|app| {
        let next = match app.settings.text_size.as_str() {
            "normal" => "large",
            "large" => "small",
            _ => "normal",
        };
        app.settings.text_size = next.to_owned();
        app.settings.ui_scale = None;
        app.settings.save();
    });
    if let Some(ui) = ui() {
        apply_look(&ui);
    }
}

pub(crate) fn fill(ui: &AppWindow) {
    let options = with_app(|app| app.settings.options()).unwrap_or_default();
    ui.set_saver_options(ModelRc::new(VecModel::from(options)));
}

/// Off drops every decoded photo; on lets the rows ask for theirs again.
fn apply_avatars(on: bool) {
    with_app(|app| {
        if !on {
            app.avatars.clear();
            app.avatar_order.clear();
            app.avatar_pending.clear();
        }
        // Rebuilding the model re-creates the visible rows, which ask for
        // their photos again through `want-avatar`.
        app.dialog_model.set_vec(Vec::new());
        app.shown.clear();
        app.refresh_dialogs();
        if let Some(ui) = app.ui.upgrade() {
            app.show_chat_photo(&ui);
            if !on {
                ui.set_me_has_photo(false);
            }
        }
    });
    if on {
        menus::reload_me_photo();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ababuzubu-settings-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn missing_file_gives_defaults() {
        let dir = temp("missing");
        assert_eq!(Settings::load_from(&dir), Settings::default());
    }

    #[test]
    fn garbled_file_gives_defaults() {
        let dir = temp("garbled");
        std::fs::write(dir.join(FILE), "{ not json").unwrap();
        assert_eq!(Settings::load_from(&dir), Settings::default());
    }

    #[test]
    fn unknown_and_missing_fields_are_tolerated() {
        let dir = temp("partial");
        std::fs::write(dir.join(FILE), r#"{"avatars": false, "future": 1}"#).unwrap();
        let loaded = Settings::load_from(&dir);
        assert!(!loaded.avatars);
        assert!(loaded.prefetch_chats && !loaded.custom_emoji);
    }

    #[test]
    fn round_trip() {
        let dir = temp("round");
        let mut s = Settings::default();
        s.avatars = false;
        s.custom_emoji = true;
        s.save_to(&dir);
        assert_eq!(Settings::load_from(&dir), s);
    }

    #[test]
    fn a_failed_gpu_start_falls_back_to_software() {
        let dir = temp("gpu-mark");
        assert!(gpu_begin_in(&dir));
        // Never confirmed: the next start gives the GPU up for good.
        assert!(!gpu_begin_in(&dir));
        assert!(!Settings::load_from(&dir).gpu_render);
        assert!(!dir.join(GPU_MARK).exists());
        assert!(!gpu_begin_in(&dir));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn gpu_render_is_on_by_default() {
        assert!(Settings::default().gpu_render);
        let dir = temp("gpu");
        std::fs::write(dir.join(FILE), r#"{"gpuRender": false}"#).unwrap();
        assert!(!Settings::load_from(&dir).gpu_render);
    }

    #[test]
    fn every_option_maps_to_a_flag() {
        let mut s = Settings::default();
        for option in s.options() {
            assert!(s.flag(&option.key).is_some());
        }
    }
}
