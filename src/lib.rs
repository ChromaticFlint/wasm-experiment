use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

mod simulation;
use simulation::WaveSimulation;

// Called when the WASM module is loaded
#[wasm_bindgen(start)]
pub fn main() -> Result<(), JsValue> {
    // Set up better panic messages in console
    console_error_panic_hook::set_once();
    web_sys::console::log_1(&"WASM module loaded!".into());
    Ok(())
}

/// The main engine that manages the simulation and rendering
#[wasm_bindgen]
pub struct WaveEngine {
    simulation: WaveSimulation,
    ctx: CanvasRenderingContext2d,
    width: u32,
    height: u32,
}

#[wasm_bindgen]
impl WaveEngine {
    /// Create a new WaveEngine attached to a canvas element
    #[wasm_bindgen(constructor)]
    pub fn new(canvas_id: &str) -> Result<WaveEngine, JsValue> {
        let window = web_sys::window().ok_or("No window found")?;
        let document = window.document().ok_or("No document found")?;

        let canvas = document
            .get_element_by_id(canvas_id)
            .ok_or("Canvas not found")?
            .dyn_into::<HtmlCanvasElement>()?;

        let width = canvas.width();
        let height = canvas.height();

        let ctx = canvas
            .get_context("2d")?
            .ok_or("Could not get 2d context")?
            .dyn_into::<CanvasRenderingContext2d>()?;

        let simulation = WaveSimulation::new(width as usize, height as usize);

        web_sys::console::log_1(&format!("WaveEngine created: {}x{}", width, height).into());

        Ok(WaveEngine {
            simulation,
            ctx,
            width,
            height,
        })
    }

    /// Update the simulation by one time step
    pub fn update(&mut self, delta_time: f32) {
        self.simulation.update(delta_time);
    }

    /// Add a disturbance at the given position
    pub fn add_disturbance(&mut self, x: f32, y: f32, amplitude: f32) {
        self.simulation.add_disturbance(x as i32, y as i32, amplitude);
    }

    /// Render the current state to the canvas
    pub fn render(&mut self) -> Result<(), JsValue> {
        let pixels = self.simulation.get_pixel_data();

        let data = ImageData::new_with_u8_clamped_array_and_sh(
            wasm_bindgen::Clamped(pixels),
            self.width,
            self.height,
        )?;

        self.ctx.put_image_data(&data, 0.0, 0.0)?;
        Ok(())
    }

    /// Reset the simulation
    pub fn reset(&mut self) {
        self.simulation.reset();
    }
}
