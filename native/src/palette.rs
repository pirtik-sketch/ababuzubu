//! The command palette (Ctrl+P): type a few letters, press Enter to open a
//! chat or run a command.

use ababuzubu_core::{chats, tr};
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::{AppWindow, PaletteItem, Theme, format, hidden, menus, run, tg, ui, with_app};

const SHOWN: usize = 9;
/// Between "read" requests, so Telegram does not ask to slow down.
const READ_PAUSE: std::time::Duration = std::time::Duration::from_millis(150);

#[derive(Clone, PartialEq, Debug)]
enum Target {
    Chat(i64),
    Command(&'static str),
}

thread_local! {
    static TARGETS: std::cell::RefCell<Vec<Target>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn commands() -> Vec<(&'static str, String)> {
    vec![
        ("saved", tr!("Saved Messages")),
        ("contacts", tr!("Contacts")),
        ("settings", tr!("Settings")),
        ("read-all", tr!("Mark all chats as read")),
        ("lightTheme", tr!("Light theme")),
        ("amoled", tr!("Pure black theme")),
        ("accent", tr!("Next accent colour")),
        ("muteAll", tr!("Turn off all notifications")),
        ("compactMode", tr!("Compact mode")),
        ("text-size", tr!("Text size")),
        ("archive", tr!("Archive")),
        ("lock", tr!("Lock")),
    ]
}

pub fn wire(window: &AppWindow) {
    window.on_palette_show(|| {
        fill("");
        if let Some(ui) = ui() {
            ui.set_palette_open(true);
        }
    });
    window.on_palette_query(|text| fill(&text));
    window.on_palette_pick(pick);
}

/// Lower case without the marks people skip when typing fast (ı, ş, ğ…).
fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .filter(|c| *c != '\u{307}')
        .map(|c| match c {
            'ı' => 'i',
            'ş' => 's',
            'ğ' => 'g',
            'ç' => 'c',
            'ö' => 'o',
            'ü' => 'u',
            'â' => 'a',
            'î' => 'i',
            'û' => 'u',
            other => other,
        })
        .collect()
}

/// How well folded `query` matches folded `title`: lower is better.
fn rank(query: &str, title: &str) -> Option<usize> {
    if title.starts_with(query) {
        return Some(0);
    }
    if title.split(|c: char| !c.is_alphanumeric()).any(|word| word.starts_with(query)) {
        return Some(1);
    }
    if title.contains(query) {
        return Some(2);
    }
    // The letters in this order, with others in between.
    let mut letters = title.chars();
    query.chars().filter(|c| *c != ' ').all(|c| letters.any(|t| t == c)).then_some(3)
}

fn fill(query: &str) {
    let query = fold(query.trim());
    let chats: Vec<(usize, Target, String)> = with_app(|app| {
        app.dialogs
            .iter()
            .filter(|d| hidden::visible(d.id))
            .filter_map(|d| {
                let title = format::dialog_title(d);
                Some((rank(&query, &fold(&title))?, Target::Chat(d.id), title))
            })
            .collect()
    })
    .unwrap_or_default();
    let commands = commands()
        .into_iter()
        .filter_map(|(id, title)| Some((rank(&query, &fold(&title))?, Target::Command(id), title)));
    let mut found: Vec<(usize, Target, String)> = if query.is_empty() {
        // Nothing typed: the latest chats, then what else there is.
        chats.into_iter().take(4).chain(commands).collect()
    } else {
        chats.into_iter().chain(commands).collect()
    };
    // Stable: equal matches keep the order of the chat list.
    found.sort_by_key(|(rank, _, _)| *rank);
    found.truncate(SHOWN);
    let items: Vec<PaletteItem> = found
        .iter()
        .map(|(_, target, title)| PaletteItem {
            title: title.as_str().into(),
            command: matches!(target, Target::Command(_)),
            initial: format::initial(title).into(),
            color: match target {
                Target::Chat(id) => format::avatar_color(*id),
                Target::Command(_) => Default::default(),
            },
        })
        .collect();
    TARGETS.with(|t| *t.borrow_mut() = found.into_iter().map(|(_, target, _)| target).collect());
    if let Some(ui) = ui() {
        ui.set_palette_items(ModelRc::new(VecModel::from(items)));
        ui.set_palette_index(0);
    }
}

fn pick(index: i32) {
    let target = usize::try_from(index).ok().and_then(|i| TARGETS.with(|t| t.borrow().get(i).cloned()));
    let (Some(target), Some(ui)) = (target, ui()) else { return };
    ui.set_palette_open(false);
    ui.invoke_focus_keys();
    match target {
        Target::Chat(peer) => {
            ui.set_settings_open(false);
            crate::open_chat(peer);
        }
        Target::Command(name) => match name {
            "saved" => ui.invoke_open_saved(),
            "contacts" => ui.invoke_open_contacts(),
            "settings" => ui.invoke_open_settings(),
            "read-all" => ask_read_all(),
            "accent" => {
                let theme = ui.global::<Theme>();
                let count = theme.get_accent_count();
                theme.invoke_pick_accent((theme.get_accent_index() + 1) % (count + 1));
            }
            "text-size" => ui.invoke_cycle_text_size(),
            "archive" => ui.invoke_toggle_archive(),
            "lock" => ui.invoke_lock_now(),
            option => ui.invoke_saver_toggle(option.into()),
        },
    }
}

fn ask_read_all() {
    let peers: Vec<i64> = with_app(|app| {
        app.dialogs.iter().filter(|d| d.unread > 0 && hidden::visible(d.id)).map(|d| d.id).collect()
    })
    .unwrap_or_default();
    if peers.is_empty() {
        menus::toast(tr!("Everything is read already"));
        return;
    }
    menus::confirm(
        &tr!("Mark all chats as read?"),
        &tr!("Unread chats: {}. The senders will see that you read their messages.", peers.len()),
        &tr!("Mark as Read"),
        "",
        move |_| read_all(peers),
    );
}

fn read_all(peers: Vec<i64>) {
    run(
        async move {
            let mut done = Vec::new();
            for peer in peers {
                match chats::mark_read(tg(), peer).await {
                    Ok(()) => done.push(peer),
                    Err(err) => return (done, Some(err)),
                }
                tokio::time::sleep(READ_PAUSE).await;
            }
            (done, None)
        },
        |(done, err)| {
            with_app(|app| {
                for dialog in app.dialogs.iter_mut().filter(|d| done.contains(&d.id)) {
                    dialog.unread = 0;
                    dialog.read_inbox = dialog.last_id;
                }
                app.refresh_dialogs();
            });
            menus::toast(match err {
                Some(err) => format::error(&err),
                None => tr!("All chats are read"),
            });
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turkish_letters_match_plain_ones() {
        assert_eq!(fold("IŞIK İğde ÇÖZÜM"), "isik igde cozum");
        assert_eq!(rank(&fold("gorusme"), &fold("Görüşme Grubu")), Some(0));
    }

    #[test]
    fn better_matches_come_first() {
        assert_eq!(rank("ali", "ali veli"), Some(0));
        assert_eq!(rank("vel", "ali veli"), Some(1));
        assert_eq!(rank("li", "ali veli"), Some(2));
        assert_eq!(rank("avl", "ali veli"), Some(3));
        assert_eq!(rank("xyz", "ali veli"), None);
        assert_eq!(rank("", "ali veli"), Some(0));
    }
}
