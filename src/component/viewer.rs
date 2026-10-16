use cosmol_viewer_core::eframe::{WebOptions, WebRunner};
use cosmol_viewer_core::scene::Scene;
use cosmol_viewer_core::transport::{ViewerTransport, pair};
use cosmol_viewer_core::{App, Logger, Request};
use std::cell::Cell;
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

pub struct Viewer {
    transport: ViewerTransport,
    next_request_id: Cell<u64>,
    pub _runner: WebRunner,
}

impl Viewer {
    pub fn update_scene(&self, scene: &Scene) -> Result<(), String> {
        let request_id = self.next_request_id.get();
        self.next_request_id.set(request_id.wrapping_add(1));
        self.transport.send_request(Request::UpdateScene {
            request_id,
            scene: scene.clone(),
        })
    }
}

pub async fn init_render(scene: Scene, canvas: HtmlCanvasElement) -> Result<Viewer, JsValue> {
    let (transport, renderer) = pair();
    let runner = WebRunner::new();

    let web_options = WebOptions {
        should_stop_propagation: Box::new(|event| {
            !matches!(
                event,
                cosmol_viewer_core::eframe::egui::Event::MouseWheel { .. }
            )
        }),
        should_prevent_default: Box::new(|event| {
            !matches!(
                event,
                cosmol_viewer_core::eframe::egui::Event::MouseWheel { .. }
            )
        }),
        ..WebOptions::default()
    };

    runner
        .start(
            canvas,
            web_options,
            Box::new(move |cc| {
                let mut app = App::new(cc, &scene, WasmLogger);
                app.attach_transport(renderer);
                Ok(Box::new(app))
            }),
        )
        .await
        .map_err(|err| JsValue::from_str(&format!("embedded viewer start failed: {err:?}")))?;

    Ok(Viewer {
        transport,
        next_request_id: Cell::new(1),
        _runner: runner,
    })
}

#[cfg(target_arch = "wasm32")]
pub async fn get_viewer(scene: Scene, canvas_id: &str) -> Result<Viewer, JsValue> {
    let window = web_sys::window().ok_or_else(|| JsValue::from_str("window is not available"))?;
    let document = window
        .document()
        .ok_or_else(|| JsValue::from_str("document is not available"))?;
    let canvas = document
        .get_element_by_id(canvas_id)
        .ok_or_else(|| JsValue::from_str("docking-canvas is not found"))?
        .dyn_into::<HtmlCanvasElement>()?;

    init_render(scene, canvas).await
}
