use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;

use metriccraft_engine::{App, excel_items_bytes};
use metriccraft_ui_egui::{Prefs, Shell, theme::Mode, worker::Engine};
use serde_json::{Value, json};
use wasm_bindgen::prelude::*;

const SOURCE_LIMIT: usize = 32 << 20;
const PACKAGE_LIMIT: usize = 128 << 20;
const MODEL_LIMIT: usize = 256 << 20;

struct BrowserApp {
    shell: Shell,
    context: egui::Context,
}

impl eframe::App for BrowserApp {
    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(self)
    }

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.shell.logic(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.shell.ui(ui);
    }
}

/// A MetricCraft window and its bytes-based file interface.
#[wasm_bindgen]
pub struct WebHandle {
    runner: eframe::WebRunner,
    request: Rc<Cell<Option<&'static str>>>,
}

impl Default for WebHandle {
    fn default() -> Self {
        Self {
            runner: eframe::WebRunner::new(),
            request: Rc::new(Cell::new(None)),
        }
    }
}

#[wasm_bindgen]
impl WebHandle {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn start(&self, canvas: web_sys::HtmlCanvasElement) -> Result<(), JsValue> {
        let request = Rc::clone(&self.request);
        self.runner
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(move |cc| {
                    let context = cc.egui_ctx.clone();
                    let repaint = context.clone();
                    let mut app = App::new();
                    app.set_memory_cap(MODEL_LIMIT);
                    let engine = Engine::new(app, move || repaint.request_repaint());
                    let dark = web_sys::window()
                        .and_then(|window| {
                            window
                                .match_media("(prefers-color-scheme: dark)")
                                .ok()
                                .flatten()
                        })
                        .is_some_and(|media| media.matches());
                    let prefs = Prefs {
                        theme: if dark { Mode::Dark } else { Mode::Light },
                        ..Prefs::default()
                    };
                    let mut shell = Shell::new(engine, prefs, Default::default())
                        .with_browser_files(Box::new(move |id| {
                            if request.get().is_none() {
                                request.set(Some(id));
                            }
                        }));
                    shell.setup(&context);
                    Ok(Box::new(BrowserApp { shell, context }))
                }),
            )
            .await
    }

    pub fn destroy(&self) {
        self.runner.destroy();
    }

    pub fn take_request(&self) -> Option<String> {
        self.request.take().map(str::to_string)
    }

    pub fn dirty(&self) -> Result<bool, JsError> {
        self.with_engine(|engine| Ok(engine.browser_app().is_dirty()))
    }

    pub fn revision(&self) -> Result<u64, JsError> {
        self.with_engine(|engine| Ok(engine.browser_app().document_revision()))
    }

    pub fn new_document(&self) -> Result<(), JsError> {
        self.change("file.new", |app| {
            app.run("file.new", &Value::Null).map(|_| ())
        })
    }

    pub fn open(&self, bytes: &[u8]) -> Result<(), JsError> {
        if bytes.len() > PACKAGE_LIMIT {
            return Err(JsError::new("Report packages must be 128 MiB or smaller."));
        }
        self.change("file.open", |app| app.open_package_bytes(bytes))
    }

    pub fn workbook_items(&self, name: &str, bytes: &[u8]) -> Result<String, JsError> {
        if bytes.len() > SOURCE_LIMIT {
            return Err(JsError::new("Source files must be 32 MiB or smaller."));
        }
        let items = excel_items_bytes(name, bytes, MODEL_LIMIT).map_err(error)?;
        serde_json::to_string(&items).map_err(error)
    }

    pub fn import(
        &self,
        filename: &str,
        bytes: Vec<u8>,
        item: Option<String>,
        item_kind: Option<String>,
    ) -> Result<(), JsError> {
        let extension = Path::new(filename)
            .extension()
            .and_then(|ext| ext.to_str())
            .map(str::to_ascii_lowercase);
        let kind = match extension.as_deref() {
            Some("csv" | "tsv" | "txt") => "csv",
            Some("parquet") => "parquet",
            Some("xlsx") => "xlsx",
            _ => return Err(JsError::new("Choose a CSV, Excel or Parquet file.")),
        };
        let params = json!({"kind":kind, "item":item, "itemKind":item_kind});
        self.change("home.getData", |app| {
            app.import_file(filename, bytes, &params)
        })
    }

    pub fn snapshot(&self) -> Result<Vec<u8>, JsError> {
        self.with_engine(|engine| {
            let bytes = engine.browser_app().package_bytes().map_err(error)?;
            if bytes.len() > PACKAGE_LIMIT {
                return Err(JsError::new("Report packages must be 128 MiB or smaller."));
            }
            Ok(bytes)
        })
    }

    pub fn saved(&self, revision: u64) -> Result<(), JsError> {
        self.change("file.save", |app| {
            app.mark_package_saved(revision);
            Ok(())
        })
    }
}

impl WebHandle {
    fn change(
        &self,
        id: &str,
        apply: impl FnOnce(&mut App) -> metriccraft_engine::Result,
    ) -> Result<(), JsError> {
        self.with_engine(|engine| engine.browser_file(id, apply).map_err(error))
    }

    fn with_engine<T>(
        &self,
        read: impl FnOnce(&mut Engine) -> Result<T, JsError>,
    ) -> Result<T, JsError> {
        let Some(mut app) = self.runner.app_mut::<BrowserApp>() else {
            return Err(JsError::new("MetricCraft is unavailable."));
        };
        let result = read(app.shell.browser_engine());
        app.context.request_repaint();
        result
    }
}

fn error(value: impl std::fmt::Display) -> JsError {
    JsError::new(&value.to_string())
}
