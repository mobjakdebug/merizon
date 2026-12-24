//! `/merizon` client commands for status and runtime settings.

use mod_api::{ClientHost, Command, CommandEvent, Flow, RegisterClientCommandsEvent, Text};

use crate::config;

const USAGE: &str = "Merizon: /merizon status | zoom on|off | zoom set <1-16> | minimap on|off | fog on|off | camera on|off";

pub fn register(event: &mut RegisterClientCommandsEvent<'_>) {
    for usage in [
        "merizon",
        "merizon status",
        "merizon help",
        "merizon zoom on",
        "merizon zoom off",
        "merizon zoom set <factor:number>",
        "merizon camera on",
        "merizon camera off",
        "merizon minimap on",
        "merizon minimap off",
        "merizon fog on",
        "merizon fog off",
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
        env!("CARGO_PKG_VERSION")
    )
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

pub fn handle(host: &mut dyn ClientHost, event: &mut CommandEvent<'_>) -> Flow {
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
        _ => reply(host, USAGE),
    }

    Flow::Cancel
}

#[cfg(test)]
mod tests {
    use super::switch;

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
}
