//! Meteor-style module GUI state.
//!
//! The layout follows Meteor's category-window model: each category is a movable
//! window containing module rows. Horizon supplies the draw/input hooks; the
//! window and selection state belongs to Merizon.
use crate::core;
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
}

impl Menu {
    fn new(width: f32) -> Self {
        let categories = [
            core::Category::Combat,
            core::Category::Player,
            core::Category::Movement,
            core::Category::Render,
            core::Category::World,
            core::Category::Misc,
        ];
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
        }
    }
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
        let menu = guard.get_or_insert_with(|| Menu::new(width));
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
        for window in self
            .menu
            .lock()
            .unwrap()
            .as_mut()
            .into_iter()
            .flat_map(|m| &mut m.windows)
        {
            window.dragging = false;
        }
        let _ = event;
        Flow::Cancel
    }

    pub fn drag(&self, host: &dyn ClientHost, event: &mut ScreenMouseDraggedPreEvent<'_>) -> Flow {
        if host.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        let mouse = event.screen.mouse;
        for window in self
            .menu
            .lock()
            .unwrap()
            .as_mut()
            .into_iter()
            .flat_map(|m| &mut m.windows)
        {
            if window.dragging {
                window.x = mouse[0] - window.drag_offset[0];
                window.y = mouse[1] - window.drag_offset[1];
                return Flow::Cancel;
            }
        }
        Flow::Continue
    }

    pub fn key(&self, host: &dyn ClientHost, event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
        if host.mod_screen() == Some(ID) && event.key == "key.keyboard.escape" {
            self.close.store(true, Ordering::Relaxed);
            return Flow::Cancel;
        }
        Flow::Continue
    }
    pub fn char_typed(
        &self,
        host: &dyn ClientHost,
        _event: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() == Some(ID) {
            Flow::Continue
        } else {
            Flow::Continue
        }
    }
}
