use ggez::winit::keyboard::KeyCode;
use pyo3::prelude::*;
use pyo3::types::PyDict;

use crate::map::renderer::MapRenderer;
use crate::scene::{Event, Transition, HEIGHT, WIDTH};
use crate::sprites::SpriteManager;
use crate::ui::game_log::GameLog;
use crate::ui::game_ui::{GameMsg, GameUi};
use crate::ui::ggez_renderer::GgezRenderer;
use crate::util::YartsResult;
use ggez::winit::event::MouseButton;
use ggez::graphics::{self, Canvas, Color, DrawMode, DrawParam, Rect};
use ggez::Context;
use std::collections::HashMap;

#[pyclass]
pub struct Root {
    map_renderer: Py<PyAny>,
    camera: Py<PyAny>,
    game_state: Py<PyAny>,
    sprite_manager: Py<PyAny>,
    control: Py<PyAny>,
    game_ui: Py<PyAny>,
    game_log: Py<PyAny>,
    deps: Py<PyAny>,

    // for tracking camera movement - move somewhere else?
    dx: i32,
    dy: i32,

    // for tracking the dragbox - move somewhere else
    click: Option<(f32, f32)>,
    drag: Option<(f32, f32)>,
}

#[pymethods]
impl Root {
    #[staticmethod]
    fn depends() -> Vec<&'static str> {
        vec![
            "settings",
            "datasrc",
            "map",
            "game",
            "gamestate",
            "maprenderer",
            "camera",
            "spritemanager",
            "control",
            "gameui",
            "gamelog",
        ]
    }

    #[new]
    fn new(py: Python<'_>) -> Self {
        Root {
            map_renderer: py.None(),
            camera: py.None(),
            game_state: py.None(),
            sprite_manager: py.None(),
            control: py.None(),
            game_ui: py.None(),
            game_log: py.None(),
            deps: py.None(),

            dx: 0,
            dy: 0,

            click: None,
            drag: None,
        }
    }

    #[pyo3(signature = (**kwargs))]
    fn inject(&mut self, kwargs: Option<Bound<'_, PyDict>>) -> PyResult<()> {
        let deps = kwargs.expect("inject must be called with kwargs");

        self.map_renderer = deps.get_item("maprenderer")?.unwrap().unbind();
        self.camera = deps.get_item("camera")?.unwrap().unbind();
        self.game_state = deps.get_item("gamestate")?.unwrap().unbind();
        self.sprite_manager = deps.get_item("spritemanager")?.unwrap().unbind();
        self.control = deps.get_item("control")?.unwrap().unbind();
        self.game_ui = deps.get_item("gameui")?.unwrap().unbind();
        self.game_log = deps.get_item("gamelog")?.unwrap().unbind();
        self.deps = deps.into_any().unbind();

        Ok(())
    }
}

impl Root {
    pub fn load(&mut self, py: Python, settings: HashMap<String, String>) -> PyResult<()> {
        self.deps
            .bind(py)
            .get_item("settings")?
            .call_method1("load", (settings,))?;

        Ok(())
    }

    pub fn update(&mut self, py: Python) -> YartsResult<()> {
        if self.dx != 0 || self.dy != 0 {
            self.camera.call_method1(py, "move", (self.dx, self.dy))?;
        }

        self.game_state.call_method0(py, "step")?;

        let mut game_ui = self
            .game_ui
            .bind(py)
            .extract::<PyRefMut<GameUi>>()
            .map_err(|err| pyo3::exceptions::PyRuntimeError::new_err(err.to_string()))?;
        game_ui.step(py)?;

        for msg in game_ui.messages() {
            log::debug!("game message: {:?}", msg);
            match msg {
                GameMsg::AbilityButton(num) => self.ability_button(py, num)?,
                GameMsg::Select(eid) => self.select(py, eid)?,
            }
        }

        Ok(())
    }

    fn ability_button(&self, py: Python, num: usize) -> YartsResult<()> {
        self.control
            .call_method1(py, "ability_button", (num, false))?;
        Ok(())
    }

    fn select(&self, py: Python, eid: usize) -> YartsResult<()> {
        self.control
            .call_method1(py, "portrait_click", (eid,))?;
        Ok(())
    }

    pub fn event(
        &mut self,
        py: Python,
        _ctx: &mut Context,
        event: Event,
    ) -> YartsResult<Transition> {
        match event {
            Event::MouseMotion { x, y, .. } => {
                self.dx = 5 * if x < 10.0 {
                    -1
                } else if x > WIDTH - 10.0 {
                    1
                } else {
                    0
                };
                self.dy = 5 * if y < 10.0 {
                    -1
                } else if y > HEIGHT - 10.0 {
                    1
                } else {
                    0
                };

                if let Some(ref mut drag) = self.drag {
                    drag.0 = x;
                    drag.1 = y;
                }

                self.control.call_method1(py, "mouse_move", (x, y))?;
            }
            Event::KeyUp(key, _mods) => {
                let maybe_ability_button = match key {
                    KeyCode::Digit1 => Some(1),
                    KeyCode::Digit2 => Some(2),
                    KeyCode::Digit3 => Some(3),
                    KeyCode::Digit4 => Some(4),
                    KeyCode::Digit5 => Some(5),
                    KeyCode::Digit6 => Some(6),
                    KeyCode::Digit7 => Some(7),
                    KeyCode::Digit8 => Some(8),
                    KeyCode::Digit9 => Some(9),
                    KeyCode::Digit0 => Some(0),
                    _ => None
                };

                if let Some(ability_button) = maybe_ability_button {
                    self.ability_button(py, ability_button)?;
                }

            }
            Event::KeyDown(..) => {}
            Event::MouseDown { x, y, button } => match button {
                MouseButton::Left => {
                    self.click = Some((x, y));
                    self.drag = Some((x, y));
                }
                _ => {}
            },
            Event::MouseUp { x, y, button } => match button {
                MouseButton::Left => {
                    if let (Some((x1, y1)), Some((x2, y2))) = (self.click, self.drag) {
                        if x1 == x2 && y1 == y2 {
                            self.control.call_method1(py, "left_click", (x, y, false))?;
                        } else {
                            self.control.call_method1(
                                py,
                                "left_click_box",
                                (x1, y1, x2, y2, false),
                            )?;
                        }

                        self.click = None;
                        self.drag = None;
                    }
                }
                MouseButton::Right => {
                    self.control
                        .call_method1(py, "right_click", (x, y, false))?;
                }
                _ => {}
            },
        }

        Ok(Transition::None)
    }

    pub fn draw(
        &mut self,
        py: Python,
        ctx: &mut Context,
        canvas: &mut Canvas,
        ggez_rend: &mut GgezRenderer,
    ) -> YartsResult<()> {
        let offset: (f32, f32) = self.camera.call_method0(py, "get_transform")?.extract(py)?;

        let mut map_renderer = self
            .map_renderer
            .bind(py)
            .extract::<PyRefMut<MapRenderer>>()
            .map_err(|err| pyo3::exceptions::PyRuntimeError::new_err(err.to_string()))?;
        map_renderer.draw(py, ctx, canvas, offset)?;

        let mut sprite_manager = self
            .sprite_manager
            .bind(py)
            .extract::<PyRefMut<SpriteManager>>()
            .map_err(|err| pyo3::exceptions::PyRuntimeError::new_err(err.to_string()))?;
        sprite_manager.draw(py, ctx, canvas, offset)?;

        if let (Some((x1, y1)), Some((x2, y2))) = (self.click, self.drag) {
            let rect = graphics::Mesh::new_rectangle(
                ctx,
                DrawMode::stroke(2.0),
                Rect::new(x1, y1, x2 - x1, y2 - y1),
                Color::from_rgb(0xFF, 0xFF, 0x00),
            )?;

            canvas.draw(&rect, DrawParam::new());
        }

        let mut game_ui = self
            .game_ui
            .bind(py)
            .extract::<PyRefMut<GameUi>>()
            .map_err(|err| pyo3::exceptions::PyRuntimeError::new_err(err.to_string()))?;
        game_ui.draw(py, ctx, canvas, ggez_rend)?;

        let mut game_log = self
            .game_log
            .bind(py)
            .extract::<PyRefMut<GameLog>>()
            .map_err(|err| pyo3::exceptions::PyRuntimeError::new_err(err.to_string()))?;
        game_log.draw(ctx, canvas)?;

        Ok(())
    }
}
