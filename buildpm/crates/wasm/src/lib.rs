//! Browser bindings. The whole app logic runs here in WASM; the JS side only renders and
//! persists. Everything crosses the boundary as JSON strings.
use bpm_core::model::Project;
use bpm_core::ops::Ctx;
use bpm_core::query::call_tool;
use bpm_core::templates;
use bpm_core::util::Date;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Engine {
    project: Project,
    undo: Vec<String>,
    redo: Vec<String>,
}

fn ctx(actor: &str, at: &str) -> Ctx {
    let today = Date::parse(at);
    Ctx { actor: actor.into(), at: at.into(), today }
}

#[wasm_bindgen]
impl Engine {
    /// Create from a template ("empty" | "basement"); `today` is YYYY-MM-DD.
    #[wasm_bindgen(constructor)]
    pub fn new(id: &str, name: &str, template: &str, today: &str) -> Result<Engine, JsError> {
        let d = Date::parse(today).ok_or_else(|| JsError::new("bad date"))?;
        let project = templates::new_project(id, name, template, d).map_err(|e| JsError::new(&e))?;
        Ok(Engine { project, undo: vec![], redo: vec![] })
    }

    pub fn from_json(json: &str) -> Result<Engine, JsError> {
        let project: Project = serde_json::from_str(json).map_err(|e| JsError::new(&format!("invalid project json: {e}")))?;
        Ok(Engine { project, undo: vec![], redo: vec![] })
    }

    pub fn project_json(&self) -> String {
        serde_json::to_string(&self.project).unwrap()
    }

    pub fn rev(&self) -> f64 {
        self.project.rev as f64
    }

    /// Run any tool (op or query). Returns a JSON ToolOutput. `at` is an ISO timestamp (its date becomes "today").
    pub fn call(&mut self, name: &str, args_json: &str, actor: &str, at: &str) -> String {
        let args: serde_json::Value = serde_json::from_str(args_json).unwrap_or(serde_json::Value::Null);
        let before = serde_json::to_string(&self.project).unwrap();
        let out = call_tool(&mut self.project, name, &args, &ctx(actor, at));
        if out.mutated {
            self.undo.push(before);
            if self.undo.len() > 100 {
                self.undo.remove(0);
            }
            self.redo.clear();
        }
        serde_json::to_string(&out).unwrap()
    }

    pub fn can_undo(&self) -> bool { !self.undo.is_empty() }
    pub fn can_redo(&self) -> bool { !self.redo.is_empty() }

    pub fn undo(&mut self) -> bool {
        match self.undo.pop() {
            Some(s) => {
                self.redo.push(serde_json::to_string(&self.project).unwrap());
                self.project = serde_json::from_str(&s).unwrap();
                true
            }
            None => false,
        }
    }
    pub fn redo(&mut self) -> bool {
        match self.redo.pop() {
            Some(s) => {
                self.undo.push(serde_json::to_string(&self.project).unwrap());
                self.project = serde_json::from_str(&s).unwrap();
                true
            }
            None => false,
        }
    }
}

/// The tool catalog as JSON (for the op console and agent docs).
#[wasm_bindgen]
pub fn tools_json() -> String {
    bpm_core::catalog::tools_json().to_string()
}
