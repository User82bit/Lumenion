use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: String,
    pub name: String,
    pub description: String,
    pub dimension: String,
    pub scripting_mode: String,
    pub updated_at: u64,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Discovery {
    pub projects: Vec<Project>,
    pub errors: Vec<String>,
}

#[cfg(target_arch = "wasm32")]
pub async fn list() -> Result<Discovery, String> {
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_futures::JsFuture;

    let global = js_sys::global();
    let tauri = js_sys::Reflect::get(&global, &JsValue::from_str("__TAURI__"))
        .map_err(|_| "Bridge indisponível")?;
    if tauri.is_undefined() || tauri.is_null() {
        return Err("A listagem exige o aplicativo desktop Tauri.".into());
    }
    let core = js_sys::Reflect::get(&tauri, &JsValue::from_str("core"))
        .map_err(|_| "Bridge indisponível")?;
    let invoke = js_sys::Reflect::get(&core, &JsValue::from_str("invoke"))
        .map_err(|_| "Bridge indisponível")?
        .dyn_into::<js_sys::Function>()
        .map_err(|_| "Comando indisponível")?;
    let promise = invoke
        .call1(&core, &JsValue::from_str("list_projects"))
        .map_err(|_| "Falha ao chamar listagem")?
        .dyn_into::<js_sys::Promise>()
        .map_err(|_| "Resposta IPC inválida")?;
    let value = JsFuture::from(promise)
        .await
        .map_err(|e| e.as_string().unwrap_or_else(|| "Falha na listagem".into()))?;
    serde_wasm_bindgen::from_value(value).map_err(|e| e.to_string())
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn list() -> Result<Discovery, String> {
    Err("A listagem exige o aplicativo desktop Tauri.".into())
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateRequest {
    pub name: String,
    pub description: String,
    pub dimension: String,
    pub template_id: String,
    pub resolution_width: u32,
    pub resolution_height: u32,
    pub vsync: bool,
    pub gravity: f64,
    pub debug_mode: bool,
}

#[cfg(target_arch = "wasm32")]
pub async fn create(request: CreateRequest) -> Result<String, String> {
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_futures::JsFuture;
    let get = |obj: &JsValue, key: &str| {
        js_sys::Reflect::get(obj, &JsValue::from_str(key))
            .map_err(|_| "Bridge indisponível".to_string())
    };
    let tauri = get(&js_sys::global(), "__TAURI__")?;
    let core = get(&tauri, "core")?;
    let invoke = get(&core, "invoke")?
        .dyn_into::<js_sys::Function>()
        .map_err(|_| "Comando indisponível")?;
    let args = js_sys::Object::new();
    let value = serde_wasm_bindgen::to_value(&request).map_err(|e| e.to_string())?;
    js_sys::Reflect::set(&args, &JsValue::from_str("request"), &value)
        .map_err(|_| "Argumentos inválidos")?;
    let promise = invoke
        .call2(&core, &JsValue::from_str("create_project"), &args)
        .map_err(|_| "Falha no IPC")?
        .dyn_into::<js_sys::Promise>()
        .map_err(|_| "Resposta inválida")?;
    JsFuture::from(promise)
        .await
        .map_err(|e| e.as_string().unwrap_or_else(|| "Falha na criação".into()))?
        .as_string()
        .ok_or_else(|| "ID inválido".into())
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn create(_: CreateRequest) -> Result<String, String> {
    Err("A criação exige o aplicativo desktop Tauri.".into())
}
