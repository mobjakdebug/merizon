use crate::core;
use mod_api::client::widgets::{Button, Outcome, WidgetId, Widgets};
use mod_api::{
    ClientHost, Flow, InputKeyEvent, KeyAction, ScreenCharTypedPreEvent, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ScreenMouseButtonReleasedPreEvent,
    ScreenMouseDraggedPreEvent, ScreenRenderPostEvent, Text,
};
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};
const ID: &str = crate::MOD_ID;
struct Menu {
    width: f32,
    w: Widgets,
    b: Vec<(WidgetId, &'static str)>,
    settings: WidgetId,
}
impl Menu {
    fn new(width: f32) -> Self {
        let mut w = Widgets::new();
        let mut b = Vec::new();
        let columns = ((width / 108.) as usize).clamp(1, 4);
        let cell = (width / columns as f32).min(108.);
        let left = (width - cell * columns as f32) / 2.;
        let settings = w.add_button(Button::new(
            [left + 2., 8., (width - 4.).max(1.), 20.],
            Text::literal("Settings"),
        ));
        let mut row = 0usize;
        for (category, label) in [
            (core::Category::Combat, "Combat"),
            (core::Category::Player, "Player"),
            (core::Category::Movement, "Movement"),
            (core::Category::Render, "Render"),
            (core::Category::World, "World"),
            (core::Category::Misc, "Misc"),
        ] {
            let modules: Vec<_> = core::MODULES
                .iter()
                .filter(|m| m.category == category)
                .collect();
            if modules.is_empty() {
                continue;
            }
            let header = w.add_button(Button::new(
                [left + 2., 32. + row as f32 * 24., (width - 4.).max(1.), 20.],
                Text::literal(format!("[{label}]")),
            ));
            if let Some(button) = w.button_mut(header) {
                button.active = false;
            }
            row += 1;
            for (i, m) in modules.iter().enumerate() {
                let id = w.add_button(Button::new(
                    [
                        left + (i % columns) as f32 * cell + 2.,
                        32. + (row + i / columns) as f32 * 24.,
                        (cell - 4.).max(1.),
                        20.,
                    ],
                    Text::literal(m.label),
                ));
                b.push((id, m.id));
            }
            row += modules.len().div_ceil(columns);
        }
        Self {
            width,
            w,
            b,
            settings,
        }
    }
}
#[derive(Default)]
pub struct MenuState {
    m: Mutex<Option<Menu>>,
    close: AtomicBool,
    settings: AtomicBool,
}
impl MenuState {
    pub fn tick(&self, h: &mut dyn ClientHost) {
        if self.close.swap(false, Ordering::Relaxed) {
            h.mod_screen_close(ID)
        }
        if self.settings.swap(false, Ordering::Relaxed) {
            let _ = h.open_mod_settings(ID);
        }
    }
    pub fn input_key(&self, h: &mut dyn ClientHost, e: &mut InputKeyEvent<'_>) {
        if e.action != KeyAction::Press || e.key != "key.keyboard.right.shift" {
            return;
        }
        if h.mod_screen() == Some(ID) {
            h.mod_screen_close(ID);
        } else if h.playing() {
            *self.m.lock().unwrap() = None;
            h.mod_screen_open(ID);
        }
    }
    fn act(&self, h: &dyn ClientHost, f: impl FnOnce(&mut Widgets) -> Outcome) -> Flow {
        if h.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        let mut g = self.m.lock().unwrap();
        let Some(m) = g.as_mut() else {
            return Flow::Continue;
        };
        let o = f(&mut m.w);
        if let Outcome::Pressed(id) = o {
            if id == m.settings {
                self.settings.store(true, Ordering::Relaxed);
            } else if let Some((_, x)) = m.b.iter().find(|(i, _)| *i == id) {
                core::set_enabled(h, x, !core::enabled(h, x).unwrap_or(false));
            }
        }
        if o.handled() {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
    pub fn render(&self, h: &dyn ClientHost, e: &mut ScreenRenderPostEvent<'_>) {
        if h.mod_screen() != Some(ID) {
            return;
        }
        let [w, height] = e.draw.size();
        let mut g = self.m.lock().unwrap();
        if g.as_ref().is_some_and(|menu| menu.width != w) {
            *g = None;
        }
        let m = g.get_or_insert_with(|| Menu::new(w));
        e.draw.fill([0., 0., w, height], 0xE0101010);
        for &(id, module_id) in &m.b {
            if let (Some(button), Some(module)) = (m.w.button_mut(id), core::get(module_id)) {
                let state = if core::enabled(h, module_id) == Some(true) {
                    "On"
                } else {
                    "Off"
                };
                button.label = Text::literal(format!("{}: {state}", module.label));
            }
        }
        let _ = m.w.draw(&mut *e.draw, h, e.screen.mouse);
    }
    pub fn press(&self, h: &dyn ClientHost, e: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
        self.act(h, |w| {
            w.mouse_pressed(h, e.screen.mouse, e.button, e.modifiers)
        })
    }
    pub fn release(
        &self,
        h: &dyn ClientHost,
        e: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        self.act(h, |w| w.mouse_released(e.button))
    }
    pub fn drag(&self, h: &dyn ClientHost, e: &mut ScreenMouseDraggedPreEvent<'_>) -> Flow {
        self.act(h, |w| w.mouse_dragged(h, e.screen.mouse, e.button))
    }
    pub fn key(&self, h: &dyn ClientHost, e: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
        if h.mod_screen() == Some(ID) && e.key == "key.keyboard.escape" {
            self.close.store(true, Ordering::Relaxed);
            return Flow::Cancel;
        }
        self.act(h, |w| w.key_pressed(h, e.key, e.modifiers))
    }
    pub fn char_typed(&self, h: &dyn ClientHost, e: &mut ScreenCharTypedPreEvent<'_>) -> Flow {
        self.act(h, |w| w.char_typed(h, e.c))
    }
}
