//! `/merizon` client commands for status and runtime settings.

use mod_api::{ClientHost, Command, CommandEvent, Flow, RegisterClientCommandsEvent, Text};
use std::sync::Mutex;

use crate::config;

const USAGE: &str = "Merizon: /merizon gui | settings | status | module <id> on|off | sound list [page] | sound block <namespace:path> | sound unblock <namespace:path> | zoom set <1-16>";
const SOUND_LIST_PAGE_SIZE: usize = 12;

pub fn register(event: &mut RegisterClientCommandsEvent<'_>) {
    for usage in [
        "merizon",
        "merizon status",
        "merizon help",
        "merizon gui",
        "merizon settings",
        "merizon profile <action:word>",
        "merizon modules",
        "merizon module <id:word> <state:word>",
        "merizon zoom on",
        "merizon zoom off",
        "merizon zoom set <factor:number>",
        "merizon camera on",
        "merizon camera off",
        "merizon minimap on",
        "merizon minimap off",
        "merizon fog on",
        "merizon fog off",
        "merizon sound list [page:integer]",
        "merizon sound block <id:id>",
        "merizon sound unblock <id:id>",
    ] {
        event.commands.push(Command::new(usage));
    }
}

fn switch(word: &str) -> Option<bool> {
    match word {
        "on" | "true" | "1" => Some(true),
        "off" | "false" | "0" => Some(false),
        _ => None,
    }
}

fn reply(host: &mut dyn ClientHost, line: impl Into<String>) {
    let _ = host.chat_line(Text::literal(line.into()));
}

fn state(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}

fn status(host: &dyn ClientHost) -> String {
    let zoom = if config::zoom_enabled(host) {
        format!(
            "on ({:.1}x, {})",
            config::zoom_factor(host),
            if config::zoom_toggle_mode(host) {
                "toggle"
            } else {
                "hold"
            }
        )
    } else {
        "off".to_owned()
    };
    let camera = if config::camera_distance_enabled(host) {
        format!("on ({:.0} blocks)", config::camera_distance(host))
    } else {
        "off".to_owned()
    };
    let minimap = if config::minimap_enabled(host) {
        format!(
            "on ({:.0}px, {:.1} blocks/px)",
            config::minimap_size(host),
            config::minimap_blocks_per_pixel(host)
        )
    } else {
        "off".to_owned()
    };
    let fog = if config::fog_enabled(host) {
        format!("on ({:.0} blocks)", config::fog_distance(host))
    } else {
        "off".to_owned()
    };
    format!(
        "Merizon {} - zoom: {zoom} | minimap: {minimap} | fog: {fog} | camera: {camera}",
        crate::VERSION
    )
}

fn module_command(
    host: &mut dyn ClientHost,
    id: Option<&str>,
    value: Option<&str>,
    extra: Option<&str>,
) {
    if extra.is_some() {
        reply(host, USAGE);
        return;
    }
    let Some(id) = id else {
        reply(host, "Usage: /merizon module <id> on|off");
        return;
    };
    let Some(module) = crate::core::get(id) else {
        reply(
            host,
            format!("Unknown module {id:?}. Use /merizon modules to list module ids."),
        );
        return;
    };
    let Some(on) = value.and_then(switch) else {
        reply(host, "Usage: /merizon module <id> on|off");
        return;
    };
    crate::core::set_enabled(host, id, on);
    reply(host, format!("Merizon {} {}", module.label, state(on)));
}

fn modules(host: &dyn ClientHost) -> String {
    let entries = crate::core::MODULES
        .iter()
        .map(|module| {
            format!(
                "{}:{}",
                module.id,
                state(crate::core::enabled(host, module.id).unwrap_or(false))
            )
        })
        .collect::<Vec<_>>()
        .join(" | ");
    format!("Merizon modules: {entries}")
}

fn toggle_setting(
    host: &mut dyn ClientHost,
    key: &str,
    label: &str,
    word: Option<&str>,
    extra: Option<&str>,
) {
    if extra.is_some() {
        reply(host, USAGE);
        return;
    }
    let Some(on) = word.and_then(switch) else {
        reply(host, USAGE);
        return;
    };
    config::set_bool(host, key, on);
    reply(host, format!("Merizon {label} {}", state(on)));
}

fn zoom_command(
    host: &mut dyn ClientHost,
    first: Option<&str>,
    second: Option<&str>,
    third: Option<&str>,
) {
    if third.is_some() {
        reply(host, USAGE);
        return;
    }
    if first == Some("set") {
        let Some(value) = second else {
            reply(host, USAGE);
            return;
        };
        match value.parse::<f64>() {
            Ok(factor)
                if factor.is_finite()
                    && (config::MIN_ZOOM_FACTOR..=config::MAX_ZOOM_FACTOR).contains(&factor) =>
            {
                config::set_number(host, config::ZOOM_FACTOR, factor);
                reply(host, format!("Merizon zoom factor set to {factor:.2}x"));
            }
            _ => reply(
                host,
                format!(
                    "Zoom factor must be a number from {:.0} to {:.0}",
                    config::MIN_ZOOM_FACTOR,
                    config::MAX_ZOOM_FACTOR
                ),
            ),
        }
        return;
    }
    toggle_setting(host, config::ZOOM_ENABLED, "zoom", first, None);
}

fn sound_command(
    host: &mut dyn ClientHost,
    rules: &Mutex<crate::utility_modules::SoundBlockerRules>,
    action: Option<&str>,
    id: Option<&str>,
    extra: Option<&str>,
) {
    if extra.is_some() {
        reply(host, USAGE);
        return;
    }
    match action {
        Some("list") => {
            let page = match id {
                None => 1,
                Some(page) => match page.parse::<usize>() {
                    Ok(page) if page > 0 => page,
                    _ => {
                        reply(host, "Sound list page must be a positive integer");
                        return;
                    }
                },
            };
            crate::utility_modules::load_sound_blocker_rules(host, rules);
            let ids = crate::utility_modules::sound_blocker_ids(rules);
            if ids.is_empty() {
                reply(host, "Merizon Sound Blocker has no selected sound IDs");
                return;
            }
            let pages = ids.len().div_ceil(SOUND_LIST_PAGE_SIZE);
            if page > pages {
                reply(
                    host,
                    format!("Sound list page must be from 1 through {pages}"),
                );
                return;
            }
            let start = (page - 1) * SOUND_LIST_PAGE_SIZE;
            let end = (start + SOUND_LIST_PAGE_SIZE).min(ids.len());
            let values = ids[start..end].join(", ");
            reply(
                host,
                format!(
                    "Merizon Sound Blocker IDs ({}), page {page}/{pages}: {values}",
                    ids.len()
                ),
            );
        }
        Some("block" | "unblock") => {
            let Some(id) = id else {
                reply(
                    host,
                    "Usage: /merizon sound block|unblock <namespace:sound>",
                );
                return;
            };
            let blocked = action == Some("block");
            match crate::utility_modules::update_sound_blocker_rule(host, rules, id, blocked) {
                Ok(true) => reply(
                    host,
                    format!(
                        "Merizon Sound Blocker {} {}",
                        if blocked { "added" } else { "removed" },
                        id
                    ),
                ),
                Ok(false) => reply(
                    host,
                    format!(
                        "Merizon Sound Blocker already {} {}",
                        if blocked { "blocks" } else { "allows" },
                        id
                    ),
                ),
                Err(error) => reply(host, format!("Merizon Sound Blocker: {error}")),
            }
        }
        _ => reply(host, USAGE),
    }
}

pub fn handle(
    host: &mut dyn ClientHost,
    event: &mut CommandEvent<'_>,
    sound_rules: &Mutex<crate::utility_modules::SoundBlockerRules>,
) -> Flow {
    let command = event.command.trim();
    let command = command.strip_prefix('/').unwrap_or(command);
    let mut words = command.split_whitespace();
    if words.next() != Some(config::MOD_ID) {
        return Flow::Continue;
    }

    let first = words.next();
    let second = words.next();
    let third = words.next();
    match first {
        None => {
            let line = status(host);
            reply(host, line);
        }
        Some("status") if second.is_none() => {
            let line = status(host);
            reply(host, line);
        }
        Some("help") if second.is_none() => reply(host, USAGE),
        Some("gui") if second.is_none() => {
            let _ = host.mod_screen_open(config::MOD_ID);
        }
        Some("settings") if second.is_none() => {
            let _ = host.open_mod_settings(config::MOD_ID);
        }
        Some("profile") if second == Some("save") && third.is_none() => {
            let message = match crate::core::save_profile(host) {
                Ok(()) => "Merizon profile saved".into(),
                Err(e) => format!("Merizon profile save failed: {e}"),
            };
            reply(host, message);
        }
        Some("profile") if second == Some("load") && third.is_none() => {
            let message = match crate::core::load_profile(host) {
                Ok(()) => "Merizon profile loaded".into(),
                Err(e) => format!("Merizon profile load failed: {e}"),
            };
            reply(host, message);
        }
        Some("modules") if second.is_none() => {
            let line = modules(host);
            reply(host, line);
        }
        Some("module") => module_command(host, second, third, words.next()),
        Some("zoom") => zoom_command(host, second, third, words.next()),
        Some("minimap") => toggle_setting(host, config::MINIMAP_ENABLED, "minimap", second, third),
        Some("fog") => toggle_setting(host, config::FOG_ENABLED, "fog clearing", second, third),
        Some("camera") => toggle_setting(
            host,
            config::CAMERA_DISTANCE_ENABLED,
            "camera distance",
            second,
            third,
        ),
        Some("sound") => sound_command(host, sound_rules, second, third, words.next()),
        _ => reply(host, USAGE),
    }

    Flow::Cancel
}

#[cfg(test)]
mod tests {
    use super::{register, switch};
    use mod_api::RegisterClientCommandsEvent;

    #[test]
    fn switch_accepts_words_and_booleans() {
        assert_eq!(switch("on"), Some(true));
        assert_eq!(switch("true"), Some(true));
        assert_eq!(switch("1"), Some(true));
        assert_eq!(switch("off"), Some(false));
        assert_eq!(switch("false"), Some(false));
        assert_eq!(switch("0"), Some(false));
        assert_eq!(switch("maybe"), None);
    }

    #[test]
    fn sound_commands_register_identifier_arguments() {
        let mut commands = Vec::new();
        {
            let mut event = RegisterClientCommandsEvent {
                commands: &mut commands,
            };
            register(&mut event);
        }
        assert!(
            commands
                .iter()
                .any(|command| command.usage == "merizon sound block <id:id>")
        );
        assert!(
            commands
                .iter()
                .any(|command| command.usage == "merizon sound unblock <id:id>")
        );
        assert!(
            commands
                .iter()
                .any(|command| command.usage == "merizon sound list [page:integer]")
        );
    }
}
