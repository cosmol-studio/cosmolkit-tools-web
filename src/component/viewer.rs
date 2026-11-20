use cosmol_viewer::eframe::{WebOptions, WebRunner, egui::Event};
use cosmol_viewer::transport::{ViewerTransport, pair};
use cosmol_viewer::{App, Request, Scene, utils::Logger};
use std::cell::{Cell, OnceCell};
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use web_sys::HtmlCanvasElement;

#[derive(Clone, Copy)]
pub struct WasmLogger;

impl Logger for WasmLogger {
    fn log(&self, message: impl std::fmt::Display) {
        web_sys::console::log_1(&JsValue::from_str(&message.to_string()));
    }

    fn warn(&self, message: impl std::fmt::Display) {
        web_sys::console::warn_1(&JsValue::from_str(&message.to_string()));
    }

    fn error(&self, message: impl std::fmt::Display) {
        let msg = message.to_string();
        web_sys::console::error_1(&JsValue::from_str(&msg));
        if let Some(window) = web_sys::window() {
            window.alert_with_message(&msg).ok();
        }
    }
}

#[derive(Clone)]
pub struct Viewer(Rc<EmbeddedViewer>);

struct EmbeddedViewer {
    runner: WebRunner,
    canvas: HtmlCanvasElement,
    transport: OnceCell<ViewerTransport>,
    next_request_id: Cell<u64>,
    wheel_zoom_enabled: Rc<Cell<bool>>,
}

impl Drop for EmbeddedViewer {
    fn drop(&mut self) {
        self.runner.destroy();
    }
}

impl Viewer {
    fn next_request_id(&self) -> u64 {
        let id = self.0.next_request_id.get();
        self.0.next_request_id.set(id.wrapping_add(1));
        id
    }

    pub fn for_canvas(canvas_id: &str) -> Result<Self, String> {
        let canvas = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id(canvas_id))
            .and_then(|element| element.dyn_into::<HtmlCanvasElement>().ok())
            .ok_or_else(|| format!("Could not find the 3D preview canvas ({canvas_id})."))?;
        Ok(Self(Rc::new(EmbeddedViewer {
            runner: WebRunner::new(),
            canvas,
            transport: OnceCell::new(),
            next_request_id: Cell::new(1),
            wheel_zoom_enabled: Rc::new(Cell::new(false)),
        })))
    }

    pub async fn render_scene(&self, scene: Scene) -> Result<(), String> {
        let embedded = &self.0;
        let wheel_zoom_enabled = !scene.zoom_disabled;
        if let Some(transport) = embedded.transport.get() {
            // InitializeScene on a running app replaces the scene and applies its camera.
            transport.send_request(Request::InitializeScene {
                request_id: self.next_request_id(),
                scene,
                width: embedded.canvas.client_width().max(1) as f32,
                height: embedded.canvas.client_height().max(1) as f32,
            })?;
            embedded.wheel_zoom_enabled.set(wheel_zoom_enabled);
            return Ok(());
        }

        let (transport, renderer) = pair();
        let zoom_enabled = Rc::clone(&embedded.wheel_zoom_enabled);
        zoom_enabled.set(wheel_zoom_enabled);
        // Reserve the wheel for model zoom only when this scene supports it.
        let consume_event =
            move |event: &Event| zoom_enabled.get() || !matches!(event, Event::MouseWheel { .. });
        let web_options = WebOptions {
            should_stop_propagation: Box::new(consume_event.clone()),
            should_prevent_default: Box::new(consume_event),
            ..WebOptions::default()
        };

        embedded
            .runner
            .start(
                embedded.canvas.clone(),
                web_options,
                Box::new(move |cc| {
                    let mut app = App::new(cc, &scene, WasmLogger);
                    app.attach_transport(renderer);
                    Ok(Box::new(app))
                }),
            )
            .await
            .map_err(|err| format!("Could not start the 3D viewer: {err:?}"))?;
        embedded.transport.get_or_init(|| transport);
        Ok(())
    }
}
