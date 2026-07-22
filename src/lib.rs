use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{window, Document, HtmlCanvasElement, KeyboardEvent};

mod canvas;
mod direction;
mod snake;

use canvas::Canvas;
use direction::Direction;
use snake::Snake;

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    // Better panic messages in console (optional, enable feature to use):
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();

    let window = window().unwrap();
    let document: Document = window.document().unwrap();

    let canvas_el = document
        .get_element_by_id("canvas")
        .expect("canvas element with id 'canvas'")
        .dyn_into::<HtmlCanvasElement>()?;

    let canvas = Rc::new(Canvas::new(canvas_el));
    let snake = Rc::new(RefCell::new(Snake::new(canvas.grid_width(), canvas.grid_height())));

    // Initial draw
    snake.borrow().draw(&canvas);

    // Keyboard input
    {
        let snake = Rc::clone(&snake);
        let handler = Closure::<dyn FnMut(KeyboardEvent)>::new(move |e: KeyboardEvent| {
            if let Some(dir) = Direction::from_key(&e.key()) {
                e.prevent_default(); // avoid page scrolling on arrow keys
                snake.borrow_mut().change_direction(dir);
            }
        });
        document
            .add_event_listener_with_callback("keydown", handler.as_ref().unchecked_ref())?;
        handler.forget(); // leak for lifetime of page
    }

    // Game loop via setInterval (100ms)
    {
        let snake = Rc::clone(&snake);
        let canvas = Rc::clone(&canvas);

        let f = Closure::<dyn FnMut()>::new(move || {
            snake.borrow_mut().update(canvas.grid_width(), canvas.grid_height());
            snake.borrow().draw(&canvas);
        });

        window
            .set_interval_with_callback_and_timeout_and_arguments_0(f.as_ref().unchecked_ref(), 100)
            .expect("setInterval failed");
        f.forget();
    }

    Ok(())
}
