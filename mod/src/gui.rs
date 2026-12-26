//! Meteor-style module GUI state.
//!
//! The layout follows Meteor's category-window model: each category is a movable
//! window containing module rows. Horizon supplies the draw/input hooks; the
//! window and selection state belongs to Merizon.
use crate::core;
use mod_api::client::widgets::{TextField, WidgetId, Widgets};
use mod_api::{
    ClientHost, Flow, InputKeyEvent, KeyAction, ScreenCharTypedPreEvent, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ScreenMouseButtonReleasedPreEvent,
    ScreenMouseDraggedPreEvent, ScreenRenderPostEvent,
};
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};

const ID: &str = crate::MOD_ID;
const WINDOW_W: f32 = 150.0;
const ROW_H: f32 = 18.0;
const SEARCH_W: f32 = 204.0;
const SEARCH_RESULT_LIMIT: usize = 8;
const SEARCH_FIELD_Y: f32 = 39.0;
const SEARCH_ROWS_Y: f32 = 62.0;

#[derive(Clone, Copy)]
struct Window {
    category: core::Category,
    x: f32,
    y: f32,
    dragging: bool,
    drag_offset: [f32; 2],
}

struct Menu {
    width: f32,
    windows: Vec<Window>,
    search: Widgets,
    search_field: WidgetId,
}

impl Menu {
    fn new(width: f32, host: &dyn ClientHost) -> Self {
        let categories = [
            core::Category::Combat,
            core::Category::Player,
            core::Category::Movement,
            core::Category::Render,
            core::Category::World,
            core::Category::Misc,
        ];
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
        search.set_focus(host, Some(search_field));
        Self {
            width,
            windows: categories
                .into_iter()
                .enumerate()
                .map(|(i, category)| Window {
                    category,
                    x: 12.0 + (i % 3) as f32 * 162.0,
                    y: 18.0 + (i / 3) as f32 * 150.0,
                    dragging: false,
                    drag_offset: [0.0, 0.0],
                })
                .collect(),
            search,
            search_field,
        }
    }

    fn search_x(&self) -> f32 {
        (self.width - SEARCH_W - 8.0).max(8.0)
    }

    fn search_results(&self) -> Vec<&'static core::Module> {
        let query = self
            .search
            .text_field(self.search_field)
            .map_or("", TextField::value);
        search_modules(query)
    }
}

/// Returns the closest module titles, with the same deliberately permissive ranking used by
/// Meteor's module search. Its default result limit is eight.
fn search_modules(query: &str) -> Vec<&'static core::Module> {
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
        .take(SEARCH_RESULT_LIMIT)
        .map(|(_, _, module)| module)
        .collect()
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

fn search_result_at(menu: &Menu, mouse: [f32; 2]) -> Option<&'static str> {
    let x = menu.search_x();
    let results = menu.search_results();
    let row = ((mouse[1] - SEARCH_ROWS_Y) / ROW_H) as usize;
    if mouse[0] < x || mouse[0] >= x + SEARCH_W || mouse[1] < SEARCH_ROWS_Y {
        return None;
    }
    results.get(row).map(|module| module.id)
}

fn search_panel_contains(menu: &Menu, mouse: [f32; 2]) -> bool {
    let results = menu.search_results();
    let height = (SEARCH_ROWS_Y - 18.0 + results.len() as f32 * ROW_H).max(47.0);
    let x = menu.search_x();
    mouse[0] >= x && mouse[0] < x + SEARCH_W && mouse[1] >= 18.0 && mouse[1] < 18.0 + height
}

#[derive(Default)]
pub struct MenuState {
    menu: Mutex<Option<Menu>>,
    close: AtomicBool,
    settings: AtomicBool,
}

impl MenuState {
    pub fn tick(&self, host: &mut dyn ClientHost) {
        if self.close.swap(false, Ordering::Relaxed) {
            host.mod_screen_close(ID);
        }
        if self.settings.swap(false, Ordering::Relaxed) {
            let _ = host.open_mod_settings(ID);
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

    fn module_at(window: Window, mouse: [f32; 2]) -> Option<&'static str> {
        if mouse[0] < window.x || mouse[0] > window.x + WINDOW_W || mouse[1] < window.y + 18.0 {
            return None;
        }
        let modules: Vec<_> = core::MODULES
            .iter()
            .filter(|m| m.category == window.category)
            .collect();
        let row = ((mouse[1] - window.y - 18.0) / ROW_H) as usize;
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
        let menu = guard.get_or_insert_with(|| Menu::new(width, host));
        event.draw.fill([0.0, 0.0, width, height], 0xB0101010);
        for window in &menu.windows {
            let modules: Vec<_> = core::MODULES
                .iter()
                .filter(|m| m.category == window.category)
                .collect();
            let h = 18.0 + modules.len() as f32 * ROW_H;
            event
                .draw
                .fill([window.x, window.y, WINDOW_W, h], 0xD0202020);
            event
                .draw
                .fill([window.x, window.y, WINDOW_W, 18.0], 0xFF4A4A4A);
            event.draw.text(
                window.category.label(),
                [window.x + 5.0, window.y + 5.0],
                0xFFFFFFFF,
                true,
            );
            for (i, module) in modules.iter().enumerate() {
                let active = core::enabled(host, module.id).unwrap_or(false);
                let y = window.y + 18.0 + i as f32 * ROW_H;
                if active {
                    event
                        .draw
                        .fill([window.x + 1.0, y, WINDOW_W - 2.0, ROW_H], 0x80507030);
                }
                event.draw.text(
                    module.label,
                    [window.x + 5.0, y + 4.0],
                    if active { 0xFFFFFFFF } else { 0xFFAAAAAA },
                    false,
                );
            }
        }

        let search_x = menu.search_x();
        let results = menu.search_results();
        let panel_height = (SEARCH_ROWS_Y - 18.0 + results.len() as f32 * ROW_H).max(47.0);
        event
            .draw
            .fill([search_x, 18.0, SEARCH_W, panel_height], 0xD0202020);
        event
            .draw
            .fill([search_x, 18.0, SEARCH_W, 18.0], 0xFF4A4A4A);
        event
            .draw
            .text("Search", [search_x + 5.0, 23.0], 0xFFFFFFFF, true);
        if let Some(field) = menu.search.text_field_mut(menu.search_field) {
            field.rect = [search_x + 6.0, SEARCH_FIELD_Y, SEARCH_W - 12.0, 20.0];
        }
        let _ = menu.search.draw(&mut *event.draw, host, event.screen.mouse);
        for (index, module) in results.iter().enumerate() {
            let y = SEARCH_ROWS_Y + index as f32 * ROW_H;
            let active = core::enabled(host, module.id).unwrap_or(false);
            if active {
                event
                    .draw
                    .fill([search_x + 1.0, y, SEARCH_W - 2.0, ROW_H], 0x80507030);
            }
            event.draw.text(
                module.label,
                [search_x + 5.0, y + 4.0],
                if active { 0xFFFFFFFF } else { 0xFFAAAAAA },
                false,
            );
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
        if menu
            .search
            .mouse_pressed(host, mouse, event.button, event.modifiers)
            .handled()
        {
            return Flow::Cancel;
        }
        if search_panel_contains(menu, mouse) {
            if event.button == 0
                && let Some(id) = search_result_at(menu, mouse)
            {
                core::set_enabled(host, id, !core::enabled(host, id).unwrap_or(false));
            }
            return Flow::Cancel;
        }
        for window in &mut menu.windows {
            if mouse[0] >= window.x
                && mouse[0] <= window.x + WINDOW_W
                && mouse[1] >= window.y
                && mouse[1] <= window.y + 18.0
            {
                window.dragging = true;
                window.drag_offset = [mouse[0] - window.x, mouse[1] - window.y];
                return Flow::Cancel;
            }
        }
        if event.button == 0 {
            for window in &menu.windows {
                if let Some(id) = Self::module_at(*window, mouse) {
                    core::set_enabled(host, id, !core::enabled(host, id).unwrap_or(false));
                    return Flow::Cancel;
                }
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
            for window in &mut menu.windows {
                window.dragging = false;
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
        if menu
            .search
            .mouse_dragged(host, mouse, event.button)
            .handled()
        {
            return Flow::Cancel;
        }
        for window in &mut menu.windows {
            if window.dragging {
                window.x = mouse[0] - window.drag_offset[0];
                window.y = mouse[1] - window.drag_offset[1];
                return Flow::Cancel;
            }
        }
        Flow::Continue
    }

    pub fn key(&self, host: &dyn ClientHost, event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
        if host.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        if let Some(menu) = self.menu.lock().unwrap().as_mut() {
            if event.key == "key.keyboard.f" && event.modifiers & (2 | 8) != 0 {
                menu.search.set_focus(host, Some(menu.search_field));
                if let Some(field) = menu.search.text_field_mut(menu.search_field) {
                    field.edit.move_cursor_to_end(false);
                }
                return Flow::Cancel;
            }
            if menu
                .search
                .key_pressed(host, event.key, event.modifiers)
                .handled()
            {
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
        assert!(search_modules("").is_empty());
        assert!(search_modules("  \t ").is_empty());
    }

    #[test]
    fn search_ranks_exact_case_insensitive_module_titles_first() {
        let results = search_modules("sPrInT");
        assert_eq!(results.first().map(|module| module.id), Some("sprint"));
        assert_eq!(results.len(), SEARCH_RESULT_LIMIT);
    }

    #[test]
    fn search_finds_close_spellings_and_multiword_titles() {
        assert_eq!(search_modules("spidr")[0].id, "spider");
        assert_eq!(search_modules("fast clmb")[0].id, "fast-climb");
        assert_eq!(search_modules("crosshair")[0].id, "no-crosshair");
    }
}
