use pyo3::prelude::*;

mod map;
mod pathfinder;
//mod promise;
mod root;
mod scene;
mod sprites;
pub mod ui;
mod util;
mod scripting;


#[pyclass(subclass, dict)]
struct Rust {}

#[pymethods]
impl Rust {
    #[new]
    fn new() -> Rust {
        Rust {}
    }
}

#[pymodule]
mod yarts {
    use pyo3::prelude::*;
    use super::*;

    #[pyfunction]
    fn launch(py: Python) -> PyResult<()> {
        println!("YARTS - Starting...");

        scene::launch(py).map_err(|err| {
            println!("error in launch: {:?}", err);
            err
        })?;
        Ok(())
    }

    #[pyfunction]
    fn emit_log(_py: Python, target: String, level: String, msg: String) -> PyResult<()> {
        let level = level.parse::<log::Level>().unwrap();

        log::log!(target: &target, level, "{}", msg);

        Ok(())
    }
    
    #[pymodule_export] use root::Root;
    #[pymodule_export] use map::Map;
    #[pymodule_export] use map::sector::Sector;
    #[pymodule_export] use map::renderer::MapRenderer;
    #[pymodule_export] use sprites::SpriteManager;
    #[pymodule_export] use ui::game_ui::GameUi;
    #[pymodule_export] use ui::game_log::GameLog;
    #[pymodule_export] use pathfinder::Pathfinder;
    #[pymodule_export] use map::space::Space;
    #[pymodule_export] use scripting::Interp;
    #[pymodule_export] use Rust;
}
