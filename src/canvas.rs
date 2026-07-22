use wasm_bindgen::JsValue;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

pub const CELL_SIZE: f64 = 30.0;

pub struct Canvas {
    pub canvas: HtmlCanvasElement,
    pub ctx: CanvasRenderingContext2d,
}

impl Canvas {
    pub fn new(canvas: HtmlCanvasElement) -> Self {
        let ctx = canvas
            .get_context("2d")
            .unwrap()
            .unwrap()
            .dyn_into::<CanvasRenderingContext2d>()
            .unwrap();

        Self { canvas, ctx }
    }

    pub fn grid_width(&self) -> u32 {
        (self.canvas.width() as f64 / CELL_SIZE).floor() as u32
    }

    pub fn grid_height(&self) -> u32 {
        (self.canvas.height() as f64 / CELL_SIZE).floor() as u32
    }

    pub fn clear_all(&self) {
        self.set_fill("#1a1a2e"); // Dark theme background
        self.ctx
            .fill_rect(0.0, 0.0, self.canvas.width() as f64, self.canvas.height() as f64);
    }

    pub fn draw_snake_body(&self, x: u32, y: u32, color: &str) {
        self.set_fill(color);
        let px = x as f64 * CELL_SIZE;
        let py = y as f64 * CELL_SIZE;
        // Draw slightly inset square for rounded scales look
        self.ctx.fill_rect(px + 2.0, py + 2.0, CELL_SIZE - 4.0, CELL_SIZE - 4.0);
    }

    pub fn draw_snake_head(&self, x: u32, y: u32, color: &str, dir: crate::direction::Direction) {
        self.set_fill(color);
        let px = x as f64 * CELL_SIZE;
        let py = y as f64 * CELL_SIZE;
        self.ctx.fill_rect(px + 1.0, py + 1.0, CELL_SIZE - 2.0, CELL_SIZE - 2.0);

        // Draw eyes
        self.set_fill("white");
        let eye_size = 4.0;
        let mut eye1_x = px;
        let mut eye1_y = py;
        let mut eye2_x = px;
        let mut eye2_y = py;

        match dir {
            crate::direction::Direction::Up => {
                eye1_x += 6.0; eye1_y += 6.0;
                eye2_x += CELL_SIZE - 6.0 - eye_size; eye2_y += 6.0;
            }
            crate::direction::Direction::Down => {
                eye1_x += 6.0; eye1_y += CELL_SIZE - 6.0 - eye_size;
                eye2_x += CELL_SIZE - 6.0 - eye_size; eye2_y += CELL_SIZE - 6.0 - eye_size;
            }
            crate::direction::Direction::Left => {
                eye1_x += 6.0; eye1_y += 6.0;
                eye2_x += 6.0; eye2_y += CELL_SIZE - 6.0 - eye_size;
            }
            crate::direction::Direction::Right => {
                eye1_x += CELL_SIZE - 6.0 - eye_size; eye1_y += 6.0;
                eye2_x += CELL_SIZE - 6.0 - eye_size; eye2_y += CELL_SIZE - 6.0 - eye_size;
            }
        }
        
        self.ctx.fill_rect(eye1_x, eye1_y, eye_size, eye_size);
        self.ctx.fill_rect(eye2_x, eye2_y, eye_size, eye_size);
        
        // Pupils
        self.set_fill("black");
        self.ctx.fill_rect(eye1_x + 1.0, eye1_y + 1.0, 2.0, 2.0);
        self.ctx.fill_rect(eye2_x + 1.0, eye2_y + 1.0, 2.0, 2.0);
    }

    pub fn draw_apple(&self, x: u32, y: u32) {
        let px = x as f64 * CELL_SIZE + CELL_SIZE / 2.0;
        let py = y as f64 * CELL_SIZE + CELL_SIZE / 2.0;
        let radius = CELL_SIZE / 2.0 - 2.0;

        self.ctx.begin_path();
        self.set_fill("#ff4757"); // Red apple
        self.ctx.arc(px, py, radius, 0.0, 2.0 * std::f64::consts::PI).unwrap();
        self.ctx.fill();

        // Stem
        self.set_fill("#2ed573");
        self.ctx.fill_rect(px - 2.0, py - radius - 2.0, 4.0, 6.0);
    }

    pub fn draw_text(&self, text: &str, x: f64, y: f64, color: &str) {
        self.ctx.set_font("bold 24px 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif");
        // Shadow for text
        self.set_fill("rgba(0,0,0,0.5)");
        self.ctx.fill_text(text, x + 2.0, y + 2.0).unwrap();
        
        self.set_fill(color);
        self.ctx.fill_text(text, x, y).unwrap();
    }

    fn set_fill(&self, color: &str) {
        self.ctx.set_fill_style(&JsValue::from_str(color));
    }
}
