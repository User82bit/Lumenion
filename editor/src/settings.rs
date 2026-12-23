use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Settings {
    name: String,
    description: String,
    dimension: String,
    scripting_mode: String,
    resolution_width: u32,
    resolution_height: u32,
    gravity: f64,
    vsync: bool,
    debug_mode: bool,
    updated_at: u64,
}

#[cfg(target_arch = "wasm32")]
async fn invoke(command: &str, id: String, settings: Option<Settings>) -> Result<Settings, String> {
    use wasm_bindgen::{JsCast, JsValue};
    let get = |obj: &JsValue, key: &str| js_sys::Reflect::get(obj, &JsValue::from_str(key)).map_err(|_| "IPC indisponível".to_string());
    let core = get(&get(&js_sys::global(), "__TAURI__")?, "core")?;
    let function = get(&core, "invoke")?.dyn_into::<js_sys::Function>().map_err(|_| "IPC indisponível")?;
    let args = js_sys::Object::new();
    js_sys::Reflect::set(&args, &JsValue::from_str("id"), &JsValue::from_str(&id)).map_err(|_| "ID inválido")?;
    if let Some(settings) = settings {
        let value = serde_wasm_bindgen::to_value(&settings).map_err(|e| e.to_string())?;
        js_sys::Reflect::set(&args, &JsValue::from_str("settings"), &value).map_err(|_| "Configuração inválida")?;
    }
    let promise = function.call2(&core, &JsValue::from_str(command), &args).map_err(|_| "Falha IPC")?
        .dyn_into::<js_sys::Promise>().map_err(|_| "Resposta inválida")?;
    let value = wasm_bindgen_futures::JsFuture::from(promise).await.map_err(|e| e.as_string().unwrap_or_else(|| "Falha IPC".into()))?;
    serde_wasm_bindgen::from_value(value).map_err(|e| e.to_string())
}

#[cfg(not(target_arch = "wasm32"))]
async fn invoke(_: &str, _: String, _: Option<Settings>) -> Result<Settings, String> {
    Err("Disponível no aplicativo desktop.".into())
}

#[component]
pub fn ProjectSettings(id: String, on_saved: EventHandler<()>) -> Element {
    let mut data = use_signal(|| None::<Settings>);
    let mut error = use_signal(String::new);
    let mut busy = use_signal(|| true);
    let load_id = id.clone();
    use_future(move || {
        let id = load_id.clone();
        async move {
            match invoke("read_settings", id, None).await {
                Ok(value) => data.set(Some(value)),
                Err(message) => error.set(message),
            }
            busy.set(false);
        }
    });
    rsx! {
        section { class: "creation-form",
            h2 { "Configurações do projeto" }
            if let Some(value) = data() {
                fieldset { disabled: busy(),
                    h3 { "Geral" }
                    label { "Nome" input { value: "{value.name}", oninput: move |e| { if let Some(v) = data.write().as_mut() { v.name = e.value(); } } } }
                    label { "Descrição" textarea { value: "{value.description}", oninput: move |e| { if let Some(v) = data.write().as_mut() { v.description = e.value(); } } } }
                    h3 { "Estrutura" }
                    p { "{value.dimension} · {value.scripting_mode} (imutáveis)" }
                    h3 { "Vídeo" }
                    label { "Largura" input { r#type: "number", value: "{value.resolution_width}", onchange: move |e| { if let (Ok(n), Some(v)) = (e.value().parse(), data.write().as_mut()) { v.resolution_width = n; } } } }
                    label { "Altura" input { r#type: "number", value: "{value.resolution_height}", onchange: move |e| { if let (Ok(n), Some(v)) = (e.value().parse(), data.write().as_mut()) { v.resolution_height = n; } } } }
                    label { input { r#type: "checkbox", checked: value.vsync, onchange: move |e| { if let Some(v) = data.write().as_mut() { v.vsync = e.checked(); } } } "VSync" }
                    h3 { "Física" }
                    label { "Gravidade" input { r#type: "number", step: "any", value: "{value.gravity}", onchange: move |e| { if let (Ok(n), Some(v)) = (e.value().parse(), data.write().as_mut()) { v.gravity = n; } } } }
                    h3 { "Depuração" }
                    label { input { r#type: "checkbox", checked: value.debug_mode, onchange: move |e| { if let Some(v) = data.write().as_mut() { v.debug_mode = e.checked(); } } } "Modo de depuração" }
                }
                button { disabled: busy(), onclick: move |_| {
                    if busy() { return; }
                    let Some(settings) = data() else { return; };
                    let id = id.clone();
                    busy.set(true);
                    error.set(String::new());
                    spawn(async move {
                        match invoke("save_settings", id, Some(settings)).await {
                            Ok(value) => { data.set(Some(value)); on_saved.call(()); }
                            Err(message) => error.set(message),
                        }
                        busy.set(false);
                    });
                }, "Salvar" }
            }
            if busy() { p { "Processando..." } }
            if !error().is_empty() { p { role: "alert", "{error}" } }
        }
    }
}
