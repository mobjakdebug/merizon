//! Meteor-style module GUI state.
//!
//! The layout follows Meteor's category-window model: each category is a movable
//! window containing module rows. Horizon supplies the draw/input hooks; the
//! window and selection state belongs to Merizon.
use crate::core;
use mod_api::client::widgets::{Button, Outcome, TextField, WidgetId, Widgets};
use mod_api::{
    ClientHost, ConfigPath, Flow, InputKeyEvent, KeyAction, ScreenCharTypedPreEvent,
    ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent, ScreenMouseButtonReleasedPreEvent,
    ScreenMouseDraggedPreEvent, ScreenMouseScrolledPreEvent, ScreenRenderPostEvent, SettingKind,
    SettingSpec, Text,
};
use std::collections::BTreeSet;
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};

const ID: &str = crate::MOD_ID;
const HEADER_H: f32 = 18.0;
const ROW_H: f32 = 18.0;
const SEARCH_W: f32 = 204.0;
const SEARCH_RESULT_LIMIT: usize = 8;
const SEARCH_FIELD_Y: f32 = 39.0;
const SEARCH_ROWS_Y: f32 = 62.0;
const LAYOUT_FILE: &str = "gui-layout.txt";
const FAVORITES_FILE: &str = "favorites.txt";
const DETAIL_W: f32 = 300.0;
const DETAIL_ROW_H: f32 = 23.0;
const CATEGORIES: [core::Category; 6] = [
    core::Category::Combat,
    core::Category::Player,
    core::Category::Movement,
    core::Category::Render,
    core::Category::World,
    core::Category::Misc,
];

#[derive(Clone, Copy)]
struct Window {
    category: core::Category,
    x: f32,
    y: f32,
    scroll: f32,
    dragging: bool,
    drag_offset: [f32; 2],
}

struct Menu {
    width: f32,
    height: f32,
    window_width: f32,
    row_height: f32,
    gap: f32,
    columns: usize,
    search_result_limit: usize,
    setting_specs: Vec<SettingSpec>,
    favorites: BTreeSet<String>,
    windows: Vec<Window>,
    detail_module: Option<&'static str>,
    detail_scroll: f32,
    binding_capture: bool,
    search: Widgets,
    search_field: WidgetId,
    reset_button: WidgetId,
}

impl Menu {
    fn new(width: f32, height: f32, host: &dyn ClientHost) -> Self {
        let options = LayoutOptions::read(host);
        let defaults = default_positions(
            width,
            height,
            options.window_width,
            options.row_height,
            options.gap,
            options.columns,
        );
        let saved_positions = load_layout(host);
        let windows = CATEGORIES
            .into_iter()
            .enumerate()
            .map(|(i, category)| {
                let default = defaults[i].1;
                let [x, y] = saved_positions
                    .iter()
                    .find(|(saved_category, _)| *saved_category == category)
                    .map_or(default, |(_, position)| *position);
                Window {
                    category,
                    x: x.clamp(0.0, (width - options.window_width).max(0.0)),
                    y: y.clamp(0.0, (height - HEADER_H).max(0.0)),
                    scroll: 0.0,
                    dragging: false,
                    drag_offset: [0.0, 0.0],
                }
            })
            .collect();
        let mut search = Widgets::new();
        let search_field = search.add_text_field(TextField::new(
            [
                (width - SEARCH_W - 8.0).max(8.0) + 6.0,
                SEARCH_FIELD_Y,
                SEARCH_W - 12.0,
                20.0,
            ],
            64,
        ));
        if let Some(field) = search.text_field_mut(search_field) {
            field.message = "Search modules".to_owned();
            field.suggestion = Some("Search modules".to_owned());
        }
        let reset_button = search.add_button(Button::new(
            [width - 8.0 - 55.0, 18.0, 50.0, HEADER_H],
            Text::literal("Reset"),
        ));
        search.set_focus(host, Some(search_field));
        Self {
            width,
            height,
            window_width: options.window_width,
            row_height: options.row_height,
            gap: options.gap,
            columns: options.columns,
            search_result_limit: options.search_result_limit,
            setting_specs: crate::config::setting_specs(),
            favorites: load_favorites(host),
            windows,
            detail_module: None,
            detail_scroll: 0.0,
            binding_capture: false,
            search,
            search_field,
            reset_button,
        }
    }

    fn sync_settings(&mut self, host: &dyn ClientHost, width: f32, height: f32) {
        let options = LayoutOptions::read(host);
        self.width = width;
        self.height = height;
        self.window_width = options.window_width;
        self.row_height = options.row_height;
        self.gap = options.gap;
        self.columns = options.columns;
        self.search_result_limit = options.search_result_limit;
        for window in &mut self.windows {
            window.x = window.x.clamp(0.0, (width - self.window_width).max(0.0));
            window.y = window.y.clamp(0.0, (height - HEADER_H).max(0.0));
        }
        let viewports = (0..self.windows.len())
            .map(|index| window_body_height(&self.windows, index, self.window_width, height))
            .collect::<Vec<_>>();
        for (window, body_height) in self.windows.iter_mut().zip(viewports) {
            let module_count = core::MODULES
                .iter()
                .filter(|module| module.category == window.category)
                .count();
            window.scroll = window.scroll.clamp(
                0.0,
                max_window_scroll(module_count, self.row_height, body_height),
            );
        }
    }

    fn reset_layout(&mut self, host: &dyn ClientHost) {
        let positions = default_positions(
            self.width,
            self.height,
            self.window_width,
            self.row_height,
            self.gap,
            self.columns,
        );
        for (window, (category, [x, y])) in self.windows.iter_mut().zip(positions) {
            if window.category == category {
                window.x = x;
                window.y = y;
                window.scroll = 0.0;
                window.dragging = false;
            }
        }
        save_layout(host, &self.windows);
    }

    fn search_x(&self) -> f32 {
        (self.width - SEARCH_W - 8.0).max(8.0)
    }

    fn search_results(&self, host: &dyn ClientHost) -> SearchResults {
        let query = self
            .search
            .text_field(self.search_field)
            .map_or("", TextField::value);
        let favorites = if query.trim().is_empty() {
            search_favorites(&self.favorites, self.search_result_limit)
        } else {
            Vec::new()
        };
        let titles = search_modules_with_limit(query, self.search_result_limit)
            .into_iter()
            .map(|module| SearchMatch {
                module,
                setting_title: None,
            })
            .collect();
        let settings = search_setting_matches(
            query,
            &self.setting_specs,
            self.search_result_limit,
            |key| host.translate(key),
        );
        SearchResults {
            favorites,
            titles,
            settings,
        }
    }

    fn toggle_favorite(&mut self, host: &dyn ClientHost, module_id: &str) {
        if toggle_favorite_id(&mut self.favorites, module_id).is_some() {
            save_favorites(host, &self.favorites);
        }
    }
}

struct SearchMatch {
    module: &'static core::Module,
    setting_title: Option<String>,
}

struct SearchResults {
    favorites: Vec<SearchMatch>,
    titles: Vec<SearchMatch>,
    settings: Vec<SearchMatch>,
}

impl SearchResults {
    fn row_count(&self) -> usize {
        self.favorites.len() + self.titles.len() + self.settings.len()
    }

    fn section_count(&self) -> usize {
        usize::from(!self.favorites.is_empty())
            + usize::from(!self.titles.is_empty())
            + usize::from(!self.settings.is_empty())
    }

    fn panel_height(&self) -> f32 {
        (SEARCH_ROWS_Y - 18.0 + (self.row_count() + self.section_count()) as f32 * ROW_H).max(47.0)
    }
}

#[derive(Clone, Copy)]
struct LayoutOptions {
    window_width: f32,
    row_height: f32,
    gap: f32,
    columns: usize,
    search_result_limit: usize,
}

impl LayoutOptions {
    fn read(host: &dyn ClientHost) -> Self {
        Self {
            window_width: crate::config::number(host, crate::config::GUI_WINDOW_WIDTH, 150.0)
                .clamp(120.0, 240.0) as f32,
            row_height: crate::config::number(host, crate::config::GUI_ROW_HEIGHT, 18.0)
                .clamp(14.0, 30.0) as f32,
            gap: crate::config::number(host, crate::config::GUI_WINDOW_GAP, 12.0).clamp(0.0, 40.0)
                as f32,
            columns: crate::config::number(host, crate::config::GUI_COLUMNS, 3.0)
                .round()
                .clamp(1.0, 6.0) as usize,
            search_result_limit: crate::config::number(
                host,
                crate::config::GUI_SEARCH_RESULT_COUNT,
                SEARCH_RESULT_LIMIT as f64,
            )
            .round()
            .clamp(1.0, 12.0) as usize,
        }
    }
}

fn default_positions(
    width: f32,
    height: f32,
    window_width: f32,
    row_height: f32,
    gap: f32,
    requested_columns: usize,
) -> Vec<(core::Category, [f32; 2])> {
    let fit_columns = (((width - 12.0 + gap) / (window_width + gap)).floor() as usize).max(1);
    let columns = requested_columns
        .clamp(1, CATEGORIES.len())
        .min(fit_columns);
    let mut positions = Vec::with_capacity(CATEGORIES.len());
    let mut y: f32 = 18.0;
    let row_starts = (0..CATEGORIES.len()).step_by(columns).collect::<Vec<_>>();
    let mut natural_rows = Vec::with_capacity(row_starts.len());
    for row_start in row_starts.iter().copied() {
        let row_end = (row_start + columns).min(CATEGORIES.len());
        let row_categories = &CATEGORIES[row_start..row_end];
        let tallest = row_categories
            .iter()
            .map(|category| {
                core::MODULES
                    .iter()
                    .filter(|module| module.category == *category)
                    .count()
            })
            .max()
            .unwrap_or(0);
        natural_rows.push((row_start, row_end, y));
        y += HEADER_H + tallest as f32 * row_height + gap;
    }
    let last_y = (height - HEADER_H).max(18.0);
    let compressed = natural_rows
        .last()
        .is_some_and(|(_, _, natural_y)| *natural_y > last_y);
    let row_step = if compressed && natural_rows.len() > 1 {
        (last_y - 18.0) / (natural_rows.len() - 1) as f32
    } else {
        0.0
    };
    for (row_index, (row_start, row_end, natural_y)) in natural_rows.into_iter().enumerate() {
        let row_categories = &CATEGORIES[row_start..row_end];
        let row_y = if compressed {
            18.0 + row_index as f32 * row_step
        } else {
            natural_y
        };
        for (column, category) in row_categories.iter().copied().enumerate() {
            let x = 12.0 + column as f32 * (window_width + gap);
            positions.push((
                category,
                [
                    x.clamp(0.0, (width - window_width).max(0.0)),
                    row_y.clamp(0.0, (height - HEADER_H).max(0.0)),
                ],
            ));
        }
    }
    positions
}

fn window_body_height(
    windows: &[Window],
    index: usize,
    window_width: f32,
    screen_height: f32,
) -> f32 {
    let Some(window) = windows.get(index) else {
        return 0.0;
    };
    let body_y = window.y + HEADER_H;
    let mut bottom = screen_height;
    for (other_index, other) in windows.iter().enumerate() {
        if other_index == index || other.y <= window.y {
            continue;
        }
        let overlaps_x = window.x < other.x + window_width && other.x < window.x + window_width;
        if overlaps_x {
            bottom = bottom.min(other.y);
        }
    }
    (bottom - body_y).max(0.0)
}

fn max_window_scroll(module_count: usize, row_height: f32, visible_height: f32) -> f32 {
    (module_count as f32 * row_height - visible_height).max(0.0)
}

fn visible_module_row(
    window_y: f32,
    scroll: f32,
    body_bottom: f32,
    row_height: f32,
    mouse_y: f32,
) -> Option<usize> {
    let body_y = window_y + HEADER_H;
    if mouse_y < body_y || mouse_y >= body_bottom || row_height <= 0.0 {
        return None;
    }
    Some(((mouse_y - body_y + scroll) / row_height) as usize)
}

fn category_key(category: core::Category) -> &'static str {
    match category {
        core::Category::Combat => "combat",
        core::Category::Player => "player",
        core::Category::Movement => "movement",
        core::Category::Render => "render",
        core::Category::World => "world",
        core::Category::Misc => "misc",
    }
}

fn parse_category(key: &str) -> Option<core::Category> {
    match key {
        "combat" => Some(core::Category::Combat),
        "player" => Some(core::Category::Player),
        "movement" => Some(core::Category::Movement),
        "render" => Some(core::Category::Render),
        "world" => Some(core::Category::World),
        "misc" => Some(core::Category::Misc),
        _ => None,
    }
}

fn parse_layout(text: &str) -> Vec<(core::Category, [f32; 2])> {
    let mut positions = Vec::new();
    for line in text.lines() {
        let Some((key, coords)) = line.split_once('=') else {
            continue;
        };
        let Some(category) = parse_category(key.trim()) else {
            continue;
        };
        let Some((x, y)) = coords.split_once(',') else {
            continue;
        };
        let (Ok(x), Ok(y)) = (x.trim().parse::<f32>(), y.trim().parse::<f32>()) else {
            continue;
        };
        if !x.is_finite() || !y.is_finite() {
            continue;
        }
        if let Some((_, position)) = positions
            .iter_mut()
            .find(|(saved_category, _)| *saved_category == category)
        {
            *position = [x, y];
        } else {
            positions.push((category, [x, y]));
        }
    }
    positions
}

fn serialize_layout(windows: &[Window]) -> String {
    windows
        .iter()
        .map(|window| {
            format!(
                "{}={},{}\n",
                category_key(window.category),
                window.x,
                window.y
            )
        })
        .collect()
}

fn load_layout(host: &dyn ClientHost) -> Vec<(core::Category, [f32; 2])> {
    let Ok(path) = ConfigPath::new(LAYOUT_FILE) else {
        return Vec::new();
    };
    let Ok(bytes) = host.config_files().read(&path) else {
        return Vec::new();
    };
    let Ok(text) = String::from_utf8(bytes) else {
        return Vec::new();
    };
    parse_layout(&text)
}

fn save_layout(host: &dyn ClientHost, windows: &[Window]) {
    let Ok(path) = ConfigPath::new(LAYOUT_FILE) else {
        return;
    };
    let _ = host
        .config_files()
        .write(&path, serialize_layout(windows).as_bytes());
}

fn parse_favorites(text: &str) -> BTreeSet<String> {
    text.lines()
        .map(str::trim)
        .filter(|id| core::get(id).is_some())
        .map(str::to_owned)
        .collect()
}

fn toggle_favorite_id(favorites: &mut BTreeSet<String>, module_id: &str) -> Option<bool> {
    core::get(module_id)?;
    if favorites.remove(module_id) {
        Some(false)
    } else {
        favorites.insert(module_id.to_owned());
        Some(true)
    }
}

fn serialize_favorites(favorites: &BTreeSet<String>) -> String {
    favorites.iter().map(|id| format!("{id}\n")).collect()
}

fn load_favorites(host: &dyn ClientHost) -> BTreeSet<String> {
    let Ok(path) = ConfigPath::new(FAVORITES_FILE) else {
        return BTreeSet::new();
    };
    let Ok(bytes) = host.config_files().read(&path) else {
        return BTreeSet::new();
    };
    let Ok(text) = String::from_utf8(bytes) else {
        return BTreeSet::new();
    };
    parse_favorites(&text)
}

fn save_favorites(host: &dyn ClientHost, favorites: &BTreeSet<String>) {
    let Ok(path) = ConfigPath::new(FAVORITES_FILE) else {
        return;
    };
    let _ = host
        .config_files()
        .write(&path, serialize_favorites(favorites).as_bytes());
}

fn search_favorites(favorites: &BTreeSet<String>, limit: usize) -> Vec<SearchMatch> {
    let mut matches = core::MODULES
        .iter()
        .filter(|module| favorites.contains(module.id))
        .map(|module| SearchMatch {
            module,
            setting_title: None,
        })
        .collect::<Vec<_>>();
    matches.sort_by(|left, right| {
        left.module
            .label
            .to_lowercase()
            .cmp(&right.module.label.to_lowercase())
    });
    matches.truncate(limit);
    matches
}

/// Returns the closest module titles, with the same deliberately permissive ranking used by
/// Meteor's module search. Its default result limit is eight.
fn search_modules_with_limit(query: &str, limit: usize) -> Vec<&'static core::Module> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Vec::new();
    }

    let mut ranked = core::MODULES
        .iter()
        .enumerate()
        .map(|(order, module)| {
            let id = module.id.replace(['-', '_'], " ");
            let score = weighted_search_distance(&query, &module.label.to_lowercase())
                .min(weighted_search_distance(&query, &id));
            (score, order, module)
        })
        .collect::<Vec<_>>();
    ranked.sort_by_key(|(score, order, _)| (*score, *order));
    ranked
        .into_iter()
        .take(limit)
        .map(|(_, _, module)| module)
        .collect()
}

fn search_setting_matches(
    query: &str,
    specs: &[SettingSpec],
    limit: usize,
    mut translate: impl FnMut(&str) -> Option<String>,
) -> Vec<SearchMatch> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Vec::new();
    }

    let mut ranked = Vec::new();
    for (order, module) in core::MODULES.iter().enumerate() {
        let mut best: Option<(usize, String)> = None;
        for spec in specs
            .iter()
            .filter(|spec| core::setting_belongs_to_module(module.id, &spec.key))
        {
            let title = translate(&spec.label).unwrap_or_else(|| humanize_setting_key(&spec.key));
            let score = weighted_search_distance(&query, &title.to_lowercase()).min(
                weighted_search_distance(&query, &humanize_setting_key(&spec.key).to_lowercase()),
            );
            if best
                .as_ref()
                .is_none_or(|(best_score, _)| score < *best_score)
            {
                best = Some((score, title));
            }
        }
        if let Some((score, setting_title)) = best {
            ranked.push((
                score,
                order,
                SearchMatch {
                    module,
                    setting_title: Some(setting_title),
                },
            ));
        }
    }
    ranked.sort_by_key(|(score, order, _)| (*score, *order));
    ranked
        .into_iter()
        .take(limit)
        .map(|(_, _, result)| result)
        .collect()
}

fn humanize_setting_key(key: &str) -> String {
    key.replace(['.', '_', '-'], " ")
}

/// Meteor's default search weights an extra candidate character cheaply and a typo heavily.
fn weighted_search_distance(query: &str, candidate: &str) -> usize {
    let query = query.chars().collect::<Vec<_>>();
    let candidate = candidate.chars().collect::<Vec<_>>();
    let mut previous = (0..=candidate.len()).collect::<Vec<_>>();
    let mut current = vec![0; candidate.len() + 1];

    for (i, query_char) in query.iter().enumerate() {
        current[0] = (i + 1) * 8;
        for (j, candidate_char) in candidate.iter().enumerate() {
            let substitution = previous[j] + if query_char == candidate_char { 0 } else { 8 };
            let deletion = previous[j + 1] + 8;
            let insertion = current[j] + 1;
            current[j + 1] = substitution.min(deletion).min(insertion);
        }
        std::mem::swap(&mut previous, &mut current);
    }

    previous[candidate.len()]
}

struct SearchHit {
    module_id: &'static str,
    favorite_button: bool,
}

fn search_result_hit(
    results: &SearchResults,
    panel_x: f32,
    screen_height: f32,
    mouse: [f32; 2],
) -> Option<SearchHit> {
    if mouse[0] < panel_x
        || mouse[0] >= panel_x + SEARCH_W
        || mouse[1] < SEARCH_ROWS_Y
        || mouse[1] >= (18.0 + results.panel_height()).min(screen_height)
    {
        return None;
    }
    let favorite_button = favorite_button_contains(mouse[0], panel_x, SEARCH_W);
    let mut y = SEARCH_ROWS_Y;
    for section in [&results.favorites, &results.titles, &results.settings] {
        if section.is_empty() {
            continue;
        }
        y += ROW_H;
        let end = y + section.len() as f32 * ROW_H;
        if mouse[1] >= y && mouse[1] < end {
            let index = ((mouse[1] - y) / ROW_H) as usize;
            return section.get(index).map(|result| SearchHit {
                module_id: result.module.id,
                favorite_button,
            });
        }
        y = end;
    }
    None
}

fn favorite_button_contains(mouse_x: f32, row_x: f32, row_width: f32) -> bool {
    mouse_x >= row_x + row_width - ROW_H && mouse_x < row_x + row_width
}

fn search_panel_contains(menu: &Menu, host: &dyn ClientHost, mouse: [f32; 2]) -> bool {
    let height = menu
        .search_results(host)
        .panel_height()
        .min((menu.height - 18.0).max(0.0));
    let x = menu.search_x();
    mouse[0] >= x && mouse[0] < x + SEARCH_W && mouse[1] >= 18.0 && mouse[1] < 18.0 + height
}

fn detail_panel_rect(width: f32, height: f32) -> [f32; 4] {
    let panel_width = DETAIL_W.min((width - 16.0).max(0.0));
    [
        ((width - panel_width) / 2.0).max(8.0),
        24.0,
        panel_width,
        (height - 56.0).max(40.0),
    ]
}

fn setting_display_value(host: &dyn ClientHost, spec: &SettingSpec) -> String {
    match &spec.kind {
        SettingKind::Toggle { default } => {
            if host.setting_bool(&spec.key).unwrap_or(*default) {
                "On".to_owned()
            } else {
                "Off".to_owned()
            }
        }
        SettingKind::Choice { options, default } => {
            let selected = host.setting_choice(&spec.key).unwrap_or(*default as u32) as usize;
            options
                .get(selected)
                .and_then(|key| host.translate(key))
                .unwrap_or_else(|| format!("{}", selected + 1))
        }
        SettingKind::Range { default, .. } => {
            format!("{:.2}", host.setting_f64(&spec.key).unwrap_or(*default))
        }
        SettingKind::Color { default } => {
            format!("#{:06X}", host.setting_color(&spec.key).unwrap_or(*default))
        }
        _ => "—".to_owned(),
    }
}

fn setting_visible_for_module(host: &dyn ClientHost, key: &str) -> bool {
    setting_is_visible_for_mode(
        key,
        crate::config::choice(host, crate::config::FAST_USE_MODE, 0),
    )
}

fn setting_is_visible_for_mode(key: &str, fast_use_mode: u32) -> bool {
    key != crate::config::FAST_USE_BLOCKS || fast_use_mode == 1
}

fn next_choice_index(current: usize, count: usize, reverse: bool) -> Option<usize> {
    if count == 0 {
        return None;
    }
    Some(if reverse {
        (current % count + count - 1) % count
    } else {
        (current + 1) % count
    })
}

fn range_value_from_click(
    min: f64,
    max: f64,
    step: f64,
    current: f64,
    click_x: f32,
    width: f32,
) -> f64 {
    let width = width.max(1.0);
    let value = if click_x < width * 0.42 {
        current - step
    } else if click_x > width * 0.75 {
        current + step
    } else {
        let ratio = (click_x / width).clamp(0.0, 1.0);
        min + f64::from(ratio) * (max - min)
    }
    .clamp(min, max);
    (min + ((value - min) / step).round() * step).clamp(min, max)
}

fn right_aligned_text_x(right: f32, padding: f32, text_width: f32) -> f32 {
    right - padding - text_width.max(0.0)
}

fn binding_modifier_bits(modifiers: u32) -> u32 {
    modifiers & 0b1111
}

fn activate_setting(
    host: &dyn ClientHost,
    spec: &SettingSpec,
    click_x: f32,
    panel_width: f32,
    button: i32,
) {
    match &spec.kind {
        SettingKind::Toggle { default } => {
            let value = host.setting_bool(&spec.key).unwrap_or(*default);
            host.set_setting(ID, &spec.key, if value { "false" } else { "true" });
        }
        SettingKind::Choice { options, default } => {
            if options.is_empty() {
                return;
            }
            let current = host.setting_choice(&spec.key).unwrap_or(*default as u32) as usize;
            if let Some(next) = next_choice_index(current, options.len(), button == 1) {
                host.set_setting(ID, &spec.key, &next.to_string());
            }
        }
        SettingKind::Range {
            min,
            max,
            step,
            default,
        } => {
            let current = host.setting_f64(&spec.key).unwrap_or(*default);
            let value = range_value_from_click(*min, *max, *step, current, click_x, panel_width);
            host.set_setting(ID, &spec.key, &value.to_string());
        }
        SettingKind::Color { .. } => {}
        _ => {}
    }
}

#[derive(Default)]
pub struct MenuState {
    menu: Mutex<Option<Menu>>,
    close: AtomicBool,
    pending_binding: Mutex<Option<PendingBinding>>,
}

struct PendingBinding {
    module_id: &'static str,
    key: String,
    modifiers: u32,
}

impl MenuState {
    pub fn tick(&self, host: &mut dyn ClientHost) {
        if let Some(binding) = self
            .pending_binding
            .lock()
            .ok()
            .and_then(|mut pending| pending.take())
            && let Some(id) = core::keybind_id(binding.module_id)
            && host.set_keybind(
                ID,
                &id,
                &binding.key,
                binding_modifier_bits(binding.modifiers),
            )
            && let Some(module) = core::get(binding.module_id)
        {
            let _ = host.chat_line(Text::literal(format!(
                "Merizon {} keybind updated",
                module.label
            )));
        }
        if self.close.swap(false, Ordering::Relaxed) {
            host.mod_screen_close(ID);
        }
    }

    pub fn input_key(&self, host: &mut dyn ClientHost, event: &mut InputKeyEvent<'_>) {
        if event.action != KeyAction::Press || event.key != "key.keyboard.right.shift" {
            return;
        }
        if host.mod_screen() == Some(ID) {
            host.mod_screen_close(ID);
        } else if host.playing() {
            *self.menu.lock().unwrap() = None;
            let _ = host.mod_screen_open(ID);
        }
    }

    fn module_at(
        window: Window,
        mouse: [f32; 2],
        window_width: f32,
        row_height: f32,
        body_height: f32,
    ) -> Option<&'static str> {
        if mouse[0] < window.x || mouse[0] >= window.x + window_width {
            return None;
        }
        let modules: Vec<_> = core::MODULES
            .iter()
            .filter(|m| m.category == window.category)
            .collect();
        let row = visible_module_row(
            window.y,
            window.scroll,
            window.y + HEADER_H + body_height,
            row_height,
            mouse[1],
        )?;
        modules.get(row).map(|m| m.id)
    }

    pub fn render(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if host.mod_screen() != Some(ID) {
            return;
        }
        let [width, height] = event.draw.size();
        let mut guard = self.menu.lock().unwrap();
        if guard.as_ref().is_some_and(|m| m.width != width) {
            *guard = None;
        }
        let menu = guard.get_or_insert_with(|| Menu::new(width, height, host));
        menu.sync_settings(host, width, height);
        event.draw.fill([0.0, 0.0, width, height], 0xB0101010);
        for (index, window) in menu.windows.iter().enumerate() {
            let modules: Vec<_> = core::MODULES
                .iter()
                .filter(|m| m.category == window.category)
                .collect();
            let body_y = window.y + HEADER_H;
            let visible_height =
                window_body_height(&menu.windows, index, menu.window_width, height);
            event.draw.fill(
                [window.x, window.y, menu.window_width, HEADER_H],
                0xFF4A4A4A,
            );
            event.draw.fill(
                [window.x, body_y, menu.window_width, visible_height],
                0xD0202020,
            );
            event.draw.text(
                window.category.label(),
                [window.x + 5.0, window.y + 5.0],
                0xFFFFFFFF,
                true,
            );
            let clip = [window.x, body_y, menu.window_width, visible_height];
            if visible_height > 0.0 && event.draw.push_clip(clip).is_ok() {
                for (i, module) in modules.iter().enumerate() {
                    let active = core::enabled(host, module.id).unwrap_or(false);
                    let y = body_y + i as f32 * menu.row_height - window.scroll;
                    if y + menu.row_height <= body_y || y >= body_y + visible_height {
                        continue;
                    }
                    if active {
                        event.draw.fill(
                            [window.x + 1.0, y, menu.window_width - 2.0, menu.row_height],
                            0x80507030,
                        );
                    }
                    event.draw.text(
                        module.label,
                        [window.x + 5.0, y + 4.0],
                        if active { 0xFFFFFFFF } else { 0xFFAAAAAA },
                        false,
                    );
                    let favorite = menu.favorites.contains(module.id);
                    event.draw.text(
                        if favorite { "★" } else { "☆" },
                        [window.x + menu.window_width - ROW_H + 4.0, y + 4.0],
                        if favorite { 0xFFFFD15C } else { 0xFF777777 },
                        false,
                    );
                }
                let _ = event.draw.pop_clip();
            }
        }

        let search_x = menu.search_x();
        let results = menu.search_results(host);
        let panel_height = results.panel_height().min((height - 18.0).max(0.0));
        event
            .draw
            .fill([search_x, 18.0, SEARCH_W, panel_height], 0xD0202020);
        event
            .draw
            .fill([search_x, 18.0, SEARCH_W, HEADER_H], 0xFF4A4A4A);
        event
            .draw
            .text("Search", [search_x + 5.0, 23.0], 0xFFFFFFFF, true);
        if let Some(field) = menu.search.text_field_mut(menu.search_field) {
            field.rect = [search_x + 6.0, SEARCH_FIELD_Y, SEARCH_W - 12.0, 20.0];
        }
        if let Some(button) = menu.search.button_mut(menu.reset_button) {
            button.rect = [search_x + SEARCH_W - 55.0, 18.0, 50.0, HEADER_H];
        }
        let _ = menu.search.draw(&mut *event.draw, host, event.screen.mouse);
        let visible_results_height = (height - SEARCH_ROWS_Y).max(0.0);
        if visible_results_height > 0.0
            && event
                .draw
                .push_clip([search_x, SEARCH_ROWS_Y, SEARCH_W, visible_results_height])
                .is_ok()
        {
            let mut y = SEARCH_ROWS_Y;
            for (key, entries) in [
                ("merizon.gui.search.favorites", &results.favorites),
                ("merizon.gui.search.modules", &results.titles),
                ("merizon.gui.search.settings", &results.settings),
            ] {
                if entries.is_empty() {
                    continue;
                }
                let section = host.translate(key).unwrap_or_else(|| match key {
                    "merizon.gui.search.favorites" => "Favorites".to_owned(),
                    "merizon.gui.search.modules" => "Modules".to_owned(),
                    _ => "Settings".to_owned(),
                });
                event
                    .draw
                    .text(&section, [search_x + 5.0, y + 4.0], 0xFFE0E0E0, false);
                y += ROW_H;
                for result in entries {
                    let active = core::enabled(host, result.module.id).unwrap_or(false);
                    if active {
                        event
                            .draw
                            .fill([search_x + 1.0, y, SEARCH_W - 2.0, ROW_H], 0x80507030);
                    }
                    let label = result.setting_title.as_ref().map_or_else(
                        || result.module.label.to_owned(),
                        |title| format!("{} · {title}", result.module.label),
                    );
                    event.draw.text(
                        &label,
                        [search_x + 5.0, y + 4.0],
                        if active { 0xFFFFFFFF } else { 0xFFAAAAAA },
                        false,
                    );
                    let favorite = menu.favorites.contains(result.module.id);
                    event.draw.text(
                        if favorite { "★" } else { "☆" },
                        [search_x + SEARCH_W - ROW_H + 4.0, y + 4.0],
                        if favorite { 0xFFFFD15C } else { 0xFF777777 },
                        false,
                    );
                    y += ROW_H;
                }
            }
            let _ = event.draw.pop_clip();
        }

        let hovered = search_result_hit(&results, search_x, height, event.screen.mouse)
            .map(|hit| (core::get(hit.module_id), hit.favorite_button))
            .or_else(|| {
                menu.windows
                    .iter()
                    .enumerate()
                    .rev()
                    .find_map(|(index, window)| {
                        let body_height =
                            window_body_height(&menu.windows, index, menu.window_width, height);
                        Self::module_at(
                            *window,
                            event.screen.mouse,
                            menu.window_width,
                            menu.row_height,
                            body_height,
                        )
                        .map(|id| {
                            (
                                core::get(id),
                                favorite_button_contains(
                                    event.screen.mouse[0],
                                    window.x,
                                    menu.window_width,
                                ),
                            )
                        })
                    })
            });
        if let Some((Some(module), favorite_button)) = hovered {
            let mut lines = vec![Text::translate(module.description, Vec::new())];
            if favorite_button {
                lines.push(Text::translate("merizon.gui.favorite.tooltip", Vec::new()));
            } else {
                lines.push(Text::translate(
                    "merizon.gui.module_settings.tooltip",
                    Vec::new(),
                ));
            }
            let _ = event.draw.gui_tooltip(&lines, event.screen.mouse);
        }

        if let Some(module_id) = menu.detail_module
            && let Some(module) = core::get(module_id)
        {
            let [x, y, panel_width, panel_height] = detail_panel_rect(width, height);
            event
                .draw
                .fill([x, y, panel_width, panel_height], 0xF0181818);
            event.draw.fill([x, y, panel_width, HEADER_H], 0xFF4A4A4A);
            event
                .draw
                .text(module.label, [x + 7.0, y + 5.0], 0xFFFFFFFF, true);
            event
                .draw
                .text("×", [x + panel_width - 17.0, y + 4.0], 0xFFFFFFFF, true);
            let bind_id = core::keybind_id(module.id).unwrap_or_default();
            let glyph = host
                .mod_input_glyph(ID, &bind_id)
                .map_or_else(|| "Unbound".to_owned(), |glyph| glyph.label().to_owned());
            let bind_label = if menu.binding_capture {
                host.translate("merizon.gui.binding.capture")
                    .unwrap_or_else(|| "Press a key or mouse button (Esc cancels)".to_owned())
            } else {
                format!(
                    "{}: {glyph}",
                    host.translate("merizon.gui.binding")
                        .unwrap_or_else(|| "Toggle key".to_owned())
                )
            };
            event.draw.fill(
                [
                    x + 4.0,
                    y + HEADER_H + 2.0,
                    panel_width - 8.0,
                    DETAIL_ROW_H - 2.0,
                ],
                if menu.binding_capture {
                    0xFF66552A
                } else {
                    0xFF303030
                },
            );
            event.draw.text(
                &bind_label,
                [x + 8.0, y + HEADER_H + 8.0],
                0xFFE0E0E0,
                false,
            );
            let rows_y = y + HEADER_H + DETAIL_ROW_H;
            let rows_height = (panel_height - HEADER_H - DETAIL_ROW_H - 4.0).max(0.0);
            let settings = menu
                .setting_specs
                .iter()
                .filter(|spec| {
                    core::setting_belongs_to_module(module.id, &spec.key)
                        && setting_visible_for_module(host, &spec.key)
                })
                .collect::<Vec<_>>();
            let max_scroll = (settings.len() as f32 * DETAIL_ROW_H - rows_height).max(0.0);
            menu.detail_scroll = menu.detail_scroll.clamp(0.0, max_scroll);
            if rows_height > 0.0
                && event
                    .draw
                    .push_clip([x + 2.0, rows_y, panel_width - 4.0, rows_height])
                    .is_ok()
            {
                for (index, spec) in settings.iter().enumerate() {
                    let row_y = rows_y + index as f32 * DETAIL_ROW_H - menu.detail_scroll;
                    if row_y + DETAIL_ROW_H <= rows_y || row_y >= rows_y + rows_height {
                        continue;
                    }
                    let value = setting_display_value(host, spec);
                    let label = host
                        .translate(&spec.label)
                        .unwrap_or_else(|| spec.key.clone());
                    event.draw.fill(
                        [x + 3.0, row_y, panel_width - 6.0, DETAIL_ROW_H - 1.0],
                        if index % 2 == 0 {
                            0xB02A2A2A
                        } else {
                            0xB0222222
                        },
                    );
                    event
                        .draw
                        .text(&label, [x + 8.0, row_y + 7.0], 0xFFE0E0E0, false);
                    event.draw.text(
                        &value,
                        [
                            right_aligned_text_x(
                                x + panel_width,
                                8.0,
                                event.draw.text_width(&value),
                            ),
                            row_y + 7.0,
                        ],
                        0xFFFFD15C,
                        false,
                    );
                }
                let _ = event.draw.pop_clip();
            }
        }
    }

    fn queue_binding(&self, module_id: &'static str, key: String, modifiers: u32) {
        if let Ok(mut pending) = self.pending_binding.lock() {
            *pending = Some(PendingBinding {
                module_id,
                key,
                modifiers,
            });
        }
    }

    pub fn press(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        let mouse = event.screen.mouse;
        let mut guard = self.menu.lock().unwrap();
        let Some(menu) = guard.as_mut() else {
            return Flow::Continue;
        };
        if menu.binding_capture {
            if let Some(module_id) = menu.detail_module {
                let key = match event.button {
                    0 => "key.mouse.left".to_owned(),
                    1 => "key.mouse.right".to_owned(),
                    2 => "key.mouse.middle".to_owned(),
                    button => format!("key.mouse.{button}"),
                };
                self.queue_binding(module_id, key, event.modifiers);
            }
            menu.binding_capture = false;
            return Flow::Cancel;
        }
        if let Some(module_id) = menu.detail_module {
            let [x, y, panel_width, panel_height] = detail_panel_rect(menu.width, menu.height);
            if mouse[0] >= x
                && mouse[0] < x + panel_width
                && mouse[1] >= y
                && mouse[1] < y + panel_height
            {
                if mouse[1] < y + HEADER_H && mouse[0] >= x + panel_width - 25.0 {
                    menu.detail_module = None;
                    menu.binding_capture = false;
                    return Flow::Cancel;
                }
                if mouse[1] >= y + HEADER_H && mouse[1] < y + HEADER_H + DETAIL_ROW_H {
                    if event.button == 0 {
                        menu.binding_capture = true;
                    }
                    return Flow::Cancel;
                }
                let rows_y = y + HEADER_H + DETAIL_ROW_H;
                if mouse[1] >= rows_y
                    && mouse[1] < y + panel_height
                    && let Some(module) = core::get(module_id)
                {
                    let settings = menu
                        .setting_specs
                        .iter()
                        .filter(|spec| {
                            core::setting_belongs_to_module(module.id, &spec.key)
                                && setting_visible_for_module(host, &spec.key)
                        })
                        .collect::<Vec<_>>();
                    let index = ((mouse[1] - rows_y + menu.detail_scroll) / DETAIL_ROW_H) as usize;
                    if let Some(spec) = settings.get(index) {
                        activate_setting(host, spec, mouse[0] - x, panel_width, event.button);
                    }
                }
                return Flow::Cancel;
            }
            menu.detail_module = None;
            menu.binding_capture = false;
            return Flow::Cancel;
        }
        let outcome = menu
            .search
            .mouse_pressed(host, mouse, event.button, event.modifiers);
        if outcome == Outcome::Pressed(menu.reset_button) {
            menu.reset_layout(host);
        }
        if outcome.handled() {
            return Flow::Cancel;
        }
        if search_panel_contains(menu, host, mouse) {
            let results = menu.search_results(host);
            if let Some(hit) = search_result_hit(&results, menu.search_x(), menu.height, mouse) {
                if event.button == 0 && hit.favorite_button {
                    menu.toggle_favorite(host, hit.module_id);
                } else {
                    match event.button {
                        0 => {
                            core::set_enabled(
                                host,
                                hit.module_id,
                                !core::enabled(host, hit.module_id).unwrap_or(false),
                            );
                        }
                        1 => {
                            menu.detail_module = Some(hit.module_id);
                            menu.detail_scroll = 0.0;
                        }
                        _ => {}
                    }
                }
            }
            return Flow::Cancel;
        }
        if let Some(index) = menu.windows.iter().rposition(|window| {
            mouse[0] >= window.x
                && mouse[0] < window.x + menu.window_width
                && mouse[1] >= window.y
                && mouse[1] <= window.y + HEADER_H
        }) {
            let mut window = menu.windows.remove(index);
            window.dragging = true;
            window.drag_offset = [mouse[0] - window.x, mouse[1] - window.y];
            menu.windows.push(window);
            return Flow::Cancel;
        }
        if event.button == 0 || event.button == 1 {
            let selected = menu
                .windows
                .iter()
                .enumerate()
                .rev()
                .find_map(|(index, window)| {
                    let body_height =
                        window_body_height(&menu.windows, index, menu.window_width, menu.height);
                    Self::module_at(
                        *window,
                        mouse,
                        menu.window_width,
                        menu.row_height,
                        body_height,
                    )
                    .map(|id| {
                        (
                            id,
                            favorite_button_contains(mouse[0], window.x, menu.window_width),
                        )
                    })
                });
            if let Some((id, favorite_button)) = selected {
                if event.button == 0 && favorite_button {
                    menu.toggle_favorite(host, id);
                } else if event.button == 0 {
                    core::set_enabled(host, id, !core::enabled(host, id).unwrap_or(false));
                } else {
                    menu.detail_module = Some(id);
                    menu.detail_scroll = 0.0;
                }
                return Flow::Cancel;
            }
        }
        Flow::Continue
    }

    pub fn release(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        if let Some(menu) = self.menu.lock().unwrap().as_mut() {
            let _ = menu.search.mouse_released(event.button);
            let moved = menu.windows.iter().any(|window| window.dragging);
            for window in &mut menu.windows {
                window.dragging = false;
            }
            if moved {
                save_layout(host, &menu.windows);
            }
        }
        Flow::Cancel
    }

    pub fn drag(&self, host: &dyn ClientHost, event: &mut ScreenMouseDraggedPreEvent<'_>) -> Flow {
        if host.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        let mouse = event.screen.mouse;
        let mut guard = self.menu.lock().unwrap();
        let Some(menu) = guard.as_mut() else {
            return Flow::Continue;
        };
        let max_x = (menu.width - menu.window_width).max(0.0);
        let max_y = (menu.height - HEADER_H).max(0.0);
        if menu
            .search
            .mouse_dragged(host, mouse, event.button)
            .handled()
        {
            return Flow::Cancel;
        }
        for window in &mut menu.windows {
            if window.dragging {
                window.x = (mouse[0] - window.drag_offset[0]).clamp(0.0, max_x);
                window.y = (mouse[1] - window.drag_offset[1]).clamp(0.0, max_y);
                return Flow::Cancel;
            }
        }
        Flow::Continue
    }

    pub fn scroll(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        let [mouse_x, mouse_y] = event.screen.mouse;
        let mut guard = self.menu.lock().unwrap();
        let Some(menu) = guard.as_mut() else {
            return Flow::Continue;
        };
        if menu.detail_module.is_some() {
            let [x, y, panel_width, panel_height] = detail_panel_rect(menu.width, menu.height);
            if mouse_x >= x && mouse_x < x + panel_width && mouse_y < y + panel_height {
                if mouse_y >= y + HEADER_H + DETAIL_ROW_H {
                    let count = menu
                        .detail_module
                        .and_then(core::get)
                        .map(|module| {
                            menu.setting_specs
                                .iter()
                                .filter(|spec| {
                                    core::setting_belongs_to_module(module.id, &spec.key)
                                        && setting_visible_for_module(host, &spec.key)
                                })
                                .count()
                        })
                        .unwrap_or(0);
                    let rows_height = (panel_height - HEADER_H - DETAIL_ROW_H - 4.0).max(0.0);
                    let max_scroll = (count as f32 * DETAIL_ROW_H - rows_height).max(0.0);
                    menu.detail_scroll = (menu.detail_scroll
                        - event.scroll[1] as f32 * DETAIL_ROW_H * 2.0)
                        .clamp(0.0, max_scroll);
                }
                return Flow::Cancel;
            }
        }
        let body_heights = (0..menu.windows.len())
            .map(|index| window_body_height(&menu.windows, index, menu.window_width, menu.height))
            .collect::<Vec<_>>();
        for (index, window) in menu.windows.iter_mut().enumerate().rev() {
            let body_y = window.y + HEADER_H;
            let body_bottom = body_y + body_heights[index];
            if mouse_x < window.x
                || mouse_x >= window.x + menu.window_width
                || mouse_y < body_y
                || mouse_y >= body_bottom
            {
                continue;
            }
            let module_count = core::MODULES
                .iter()
                .filter(|module| module.category == window.category)
                .count();
            let max_scroll = max_window_scroll(module_count, menu.row_height, body_heights[index]);
            window.scroll = (window.scroll - event.scroll[1] as f32 * menu.row_height * 3.0)
                .clamp(0.0, max_scroll);
            return Flow::Cancel;
        }
        Flow::Continue
    }

    pub fn key(&self, host: &dyn ClientHost, event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
        if host.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        if let Some(menu) = self.menu.lock().unwrap().as_mut() {
            if menu.binding_capture {
                if event.key == "key.keyboard.escape" {
                    menu.binding_capture = false;
                } else if let Some(module_id) = menu.detail_module {
                    let key =
                        if matches!(event.key, "key.keyboard.backspace" | "key.keyboard.delete") {
                            "key.keyboard.unknown".to_owned()
                        } else {
                            event.key.to_owned()
                        };
                    self.queue_binding(module_id, key, event.modifiers);
                    menu.binding_capture = false;
                }
                return Flow::Cancel;
            }
            if event.key == "key.keyboard.escape" && menu.detail_module.is_some() {
                menu.detail_module = None;
                return Flow::Cancel;
            }
            if event.key == "key.keyboard.f" && event.modifiers & (2 | 8) != 0 {
                menu.search.set_focus(host, Some(menu.search_field));
                if let Some(field) = menu.search.text_field_mut(menu.search_field) {
                    field.edit.move_cursor_to_end(false);
                }
                return Flow::Cancel;
            }
            let outcome = menu.search.key_pressed(host, event.key, event.modifiers);
            if outcome == Outcome::Pressed(menu.reset_button) {
                menu.reset_layout(host);
            }
            if outcome.handled() {
                return Flow::Cancel;
            }
        }
        if event.key == "key.keyboard.escape" {
            self.close.store(true, Ordering::Relaxed);
            return Flow::Cancel;
        }
        Flow::Continue
    }
    pub fn char_typed(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        let mut guard = self.menu.lock().unwrap();
        guard
            .as_mut()
            .map(|menu| menu.search.char_typed(host, event.c).handled())
            .filter(|handled| *handled)
            .map_or(Flow::Continue, |_| Flow::Cancel)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_search_has_no_results() {
        assert!(search_modules_with_limit("", SEARCH_RESULT_LIMIT).is_empty());
        assert!(search_modules_with_limit("  \t ", SEARCH_RESULT_LIMIT).is_empty());
    }

    #[test]
    fn search_ranks_exact_case_insensitive_module_titles_first() {
        let results = search_modules_with_limit("sPrInT", SEARCH_RESULT_LIMIT);
        assert_eq!(results.first().map(|module| module.id), Some("sprint"));
        assert_eq!(results.len(), SEARCH_RESULT_LIMIT);
    }

    #[test]
    fn search_obeys_the_configured_result_limit() {
        assert_eq!(search_modules_with_limit("sprint", 3).len(), 3);
    }

    #[test]
    fn search_finds_close_spellings_and_multiword_titles() {
        assert_eq!(
            search_modules_with_limit("spidr", SEARCH_RESULT_LIMIT)[0].id,
            "spider"
        );
        assert_eq!(
            search_modules_with_limit("fast clmb", SEARCH_RESULT_LIMIT)[0].id,
            "fast-climb"
        );
        assert_eq!(
            search_modules_with_limit("crosshair", SEARCH_RESULT_LIMIT)[0].id,
            "no-crosshair"
        );
    }

    #[test]
    fn setting_title_search_uses_translations_and_module_ownership() {
        let specs = crate::config::setting_specs();
        let results = search_setting_matches("blocks per pixel", &specs, 8, |key| {
            (key == "merizon.setting.minimap.blocks_per_pixel")
                .then(|| "Blocks Per Pixel".to_owned())
        });
        assert_eq!(
            results.first().map(|result| result.module.id),
            Some("minimap")
        );
        assert_eq!(
            results
                .first()
                .and_then(|result| result.setting_title.as_deref()),
            Some("Blocks Per Pixel")
        );
        assert_eq!(results.len(), 8);

        let potion_results = search_setting_matches("potion icons", &specs, 8, |_| None);
        assert_eq!(
            potion_results.first().map(|result| result.module.id),
            Some("no-render")
        );
    }

    #[test]
    fn search_results_keep_modules_and_settings_in_separate_limited_sections() {
        let specs = crate::config::setting_specs();
        let title_results = search_modules_with_limit("a", 2)
            .into_iter()
            .map(|module| SearchMatch {
                module,
                setting_title: None,
            })
            .collect::<Vec<_>>();
        let setting_results = search_setting_matches("a", &specs, 3, |_| None);
        let results = SearchResults {
            favorites: Vec::new(),
            titles: title_results,
            settings: setting_results,
        };
        assert_eq!(results.titles.len(), 2);
        assert_eq!(results.settings.len(), 3);
        assert_eq!(results.section_count(), 2);
        assert_eq!(results.panel_height(), 44.0 + 7.0 * ROW_H);
    }

    #[test]
    fn search_result_hit_testing_skips_section_headers_and_respects_screen_clip() {
        let results = SearchResults {
            favorites: Vec::new(),
            titles: vec![
                SearchMatch {
                    module: core::get("xray").unwrap(),
                    setting_title: None,
                },
                SearchMatch {
                    module: core::get("zoom").unwrap(),
                    setting_title: None,
                },
            ],
            settings: vec![SearchMatch {
                module: core::get("minimap").unwrap(),
                setting_title: Some("Blocks Per Pixel".to_owned()),
            }],
        };
        assert_eq!(
            search_result_hit(&results, 20.0, 200.0, [21.0, 62.0]).map(|hit| hit.module_id),
            None
        );
        assert_eq!(
            search_result_hit(&results, 20.0, 200.0, [21.0, 80.0]).map(|hit| hit.module_id),
            Some("xray")
        );
        assert_eq!(
            search_result_hit(&results, 20.0, 200.0, [21.0, 98.0]).map(|hit| hit.module_id),
            Some("zoom")
        );
        assert_eq!(
            search_result_hit(&results, 20.0, 200.0, [21.0, 116.0]).map(|hit| hit.module_id),
            None
        );
        assert_eq!(
            search_result_hit(&results, 20.0, 140.0, [21.0, 134.0]).map(|hit| hit.module_id),
            Some("minimap")
        );
        assert_eq!(
            search_result_hit(&results, 20.0, 134.0, [21.0, 134.0]).map(|hit| hit.module_id),
            None
        );
        assert_eq!(
            search_result_hit(&results, 20.0, 200.0, [19.0, 80.0]).map(|hit| hit.module_id),
            None
        );
        assert!(
            search_result_hit(&results, 20.0, 200.0, [207.0, 80.0])
                .is_some_and(|hit| hit.favorite_button)
        );
        assert!(
            search_result_hit(&results, 20.0, 200.0, [205.0, 80.0])
                .is_some_and(|hit| !hit.favorite_button)
        );
    }

    #[test]
    fn favorites_round_trip_only_known_module_ids() {
        let favorites = parse_favorites("zoom\nnot-a-module\nxray\nzoom\n\n");
        assert_eq!(
            favorites,
            BTreeSet::from(["xray".to_owned(), "zoom".to_owned()])
        );
        assert_eq!(parse_favorites(&serialize_favorites(&favorites)), favorites);
    }

    #[test]
    fn favorite_toggle_adds_and_removes_known_ids_only() {
        let mut favorites = BTreeSet::new();
        assert_eq!(toggle_favorite_id(&mut favorites, "zoom"), Some(true));
        assert_eq!(toggle_favorite_id(&mut favorites, "unknown"), None);
        assert_eq!(toggle_favorite_id(&mut favorites, "zoom"), Some(false));
        assert!(favorites.is_empty());
    }

    #[test]
    fn empty_search_lists_favorites_alphabetically_with_the_search_limit() {
        let favorites =
            BTreeSet::from(["zoom".to_owned(), "xray".to_owned(), "auto-walk".to_owned()]);
        let results = search_favorites(&favorites, 2);
        assert_eq!(
            results
                .iter()
                .map(|result| result.module.id)
                .collect::<Vec<_>>(),
            ["auto-walk", "xray"]
        );
    }

    #[test]
    fn favorite_section_hit_testing_separates_stars_from_module_actions() {
        let results = SearchResults {
            favorites: vec![SearchMatch {
                module: core::get("xray").unwrap(),
                setting_title: None,
            }],
            titles: vec![SearchMatch {
                module: core::get("zoom").unwrap(),
                setting_title: None,
            }],
            settings: vec![SearchMatch {
                module: core::get("minimap").unwrap(),
                setting_title: Some("Blocks Per Pixel".to_owned()),
            }],
        };
        let favorite_star = search_result_hit(&results, 20.0, 240.0, [207.0, 80.0]).unwrap();
        assert_eq!(favorite_star.module_id, "xray");
        assert!(favorite_star.favorite_button);
        let favorite_module = search_result_hit(&results, 20.0, 240.0, [30.0, 80.0]).unwrap();
        assert_eq!(favorite_module.module_id, "xray");
        assert!(!favorite_module.favorite_button);
        assert!(search_result_hit(&results, 20.0, 240.0, [30.0, 98.0]).is_none());
        assert_eq!(
            search_result_hit(&results, 20.0, 240.0, [30.0, 116.0]).map(|hit| hit.module_id),
            Some("zoom")
        );
        assert_eq!(
            search_result_hit(&results, 20.0, 240.0, [30.0, 152.0]).map(|hit| hit.module_id),
            Some("minimap")
        );
    }

    #[test]
    fn category_layout_round_trips() {
        let windows = [
            Window {
                category: core::Category::Combat,
                x: 17.5,
                y: 24.0,
                scroll: 0.0,
                dragging: false,
                drag_offset: [0.0, 0.0],
            },
            Window {
                category: core::Category::Misc,
                x: 511.0,
                y: 208.25,
                scroll: 0.0,
                dragging: false,
                drag_offset: [0.0, 0.0],
            },
        ];
        assert_eq!(
            parse_layout(&serialize_layout(&windows)),
            vec![
                (core::Category::Combat, [17.5, 24.0]),
                (core::Category::Misc, [511.0, 208.25]),
            ]
        );
    }

    #[test]
    fn malformed_layout_entries_are_ignored_and_last_valid_position_wins() {
        assert_eq!(
            parse_layout(
                "bad\nunknown=1,2\ncombat=NaN,2\nplayer=no,2\ncombat=10,20\ncombat=30,40,50\ncombat=50,60\n"
            ),
            vec![(core::Category::Combat, [50.0, 60.0])]
        );
    }

    #[test]
    fn category_scroll_is_limited_to_rows_below_the_header_and_inside_the_screen() {
        assert_eq!(max_window_scroll(8, 10.0, 72.0), 8.0);
        assert_eq!(max_window_scroll(8, 10.0, 0.0), 80.0);
        assert_eq!(visible_module_row(10.0, 20.0, 100.0, 10.0, 30.0), Some(2));
        assert_eq!(visible_module_row(10.0, 0.0, 100.0, 10.0, 27.0), None);
        assert_eq!(visible_module_row(10.0, 0.0, 100.0, 10.0, 100.0), None);
    }

    #[test]
    fn default_category_positions_respect_requested_columns_and_screen_width() {
        let positions = default_positions(510.0, 400.0, 150.0, 18.0, 12.0, 6);
        assert_eq!(positions.len(), CATEGORIES.len());
        assert_eq!(positions[0].1[0], 12.0);
        assert_eq!(positions[1].1[0], 174.0);
        assert_eq!(positions[2].1[0], 336.0);
        assert_eq!(positions[3].1[0], 12.0);
        assert_eq!(positions[3].1[1], 264.0);
        assert_eq!(
            default_positions(486.0, 700.0, 150.0, 18.0, 12.0, 3)[2].1[0],
            336.0
        );
    }

    #[test]
    fn compressed_layout_keeps_category_headers_separated_on_short_screens() {
        let positions = default_positions(180.0, 200.0, 150.0, 30.0, 12.0, 3);
        let ys = positions.iter().map(|(_, [_, y])| *y).collect::<Vec<_>>();
        assert_eq!(ys.len(), CATEGORIES.len());
        assert!(ys.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(ys.iter().all(|y| (18.0..=182.0).contains(y)));
    }

    #[test]
    fn category_body_viewports_end_at_the_next_window_in_the_same_column() {
        let windows = [
            Window {
                category: core::Category::Combat,
                x: 12.0,
                y: 18.0,
                scroll: 0.0,
                dragging: false,
                drag_offset: [0.0, 0.0],
            },
            Window {
                category: core::Category::Player,
                x: 12.0,
                y: 120.0,
                scroll: 0.0,
                dragging: false,
                drag_offset: [0.0, 0.0],
            },
            Window {
                category: core::Category::Misc,
                x: 12.0,
                y: 240.0,
                scroll: 0.0,
                dragging: false,
                drag_offset: [0.0, 0.0],
            },
        ];
        assert_eq!(window_body_height(&windows, 0, 150.0, 300.0), 84.0);
        assert_eq!(window_body_height(&windows, 1, 150.0, 300.0), 102.0);
        assert_eq!(window_body_height(&windows, 2, 150.0, 300.0), 42.0);
        assert_eq!(visible_module_row(18.0, 0.0, 120.0, 18.0, 119.0), Some(4));
        assert_eq!(visible_module_row(18.0, 0.0, 120.0, 18.0, 120.0), None);
    }

    #[test]
    fn choice_rows_cycle_forward_and_backward_without_overflow() {
        assert_eq!(next_choice_index(0, 3, false), Some(1));
        assert_eq!(next_choice_index(2, 3, false), Some(0));
        assert_eq!(next_choice_index(0, 3, true), Some(2));
        assert_eq!(next_choice_index(2, 3, true), Some(1));
        assert_eq!(next_choice_index(usize::MAX, 0, false), None);
    }

    #[test]
    fn module_details_hide_conditional_settings_and_step_ranges() {
        assert!(!setting_is_visible_for_mode(
            crate::config::FAST_USE_BLOCKS,
            0
        ));
        assert!(setting_is_visible_for_mode(
            crate::config::FAST_USE_BLOCKS,
            1
        ));
        assert_eq!(range_value_from_click(0.0, 10.0, 1.0, 5.0, 2.0, 100.0), 4.0);
        assert_eq!(
            range_value_from_click(0.0, 10.0, 1.0, 5.0, 80.0, 100.0),
            6.0
        );
        assert_eq!(
            range_value_from_click(0.0, 10.0, 1.0, 5.0, 50.0, 100.0),
            5.0
        );
        assert_eq!(right_aligned_text_x(300.0, 8.0, 30.0), 262.0);
        assert_eq!(binding_modifier_bits(0b1111), 0b1111);
        assert_eq!(binding_modifier_bits(u32::MAX), 0b1111);
    }
}
