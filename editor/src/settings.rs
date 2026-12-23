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

#[derive(Clone, Copy, PartialEq)]
enum Category {
    General, Structure, Video, Physics, Diagnostics, Rendering, Audio, Input, Camera, Advanced,
}

impl Category {
    fn label(self) -> &'static str {
        match self {
            Self::General => "Geral", Self::Structure => "Estrutura", Self::Video => "Vídeo",
            Self::Physics => "Física", Self::Diagnostics => "Depuração", Self::Rendering => "Renderização",
            Self::Audio => "Áudio", Self::Input => "Entrada", Self::Camera => "Câmera", Self::Advanced => "Avançado",
        }
    }
}

const CATEGORIES: [Category; 10] = [Category::General, Category::Structure, Category::Video,
    Category::Rendering, Category::Physics, Category::Audio, Category::Input, Category::Camera,
    Category::Diagnostics, Category::Advanced];

#[component]
pub fn ProjectSettings(id: String, on_saved: EventHandler<()>, on_close: EventHandler<()>) -> Element {
    let mut data = use_signal(|| None::<Settings>);
    let mut baseline = use_signal(|| None::<Settings>);
    let mut error = use_signal(String::new);
    let mut busy = use_signal(|| true);
    let mut category = use_signal(|| Category::General);
    let mut confirm = use_signal(|| false);
    let mut width = use_signal(String::new);
    let mut height = use_signal(String::new);
    let mut gravity = use_signal(String::new);
    let load_id = id.clone();
    use_future(move || {
        let id = load_id.clone();
        async move {
            match invoke("read_settings", id, None).await {
                Ok(value) => {
                    width.set(value.resolution_width.to_string());
                    height.set(value.resolution_height.to_string());
                    gravity.set(value.gravity.to_string());
                    baseline.set(Some(value.clone()));
                    data.set(Some(value));
                }
                Err(message) => error.set(message),
            }
            busy.set(false);
        }
    });
    let dirty = data() != baseline() || baseline().is_some_and(|v|
        width() != v.resolution_width.to_string() || height() != v.resolution_height.to_string()
        || gravity() != v.gravity.to_string());
    rsx! {
        div { class: "settings-workspace",
            header {
                h1 { "Configurações do projeto" }
                button { disabled: busy(), onclick: move |_| {
                    if dirty { confirm.set(true); } else { on_close.call(()); }
                }, "Voltar" }
            }
            div { class: "settings-layout",
                nav { class: "settings-nav", aria_label: "Categorias",
                    for item in CATEGORIES {
                        button { aria_pressed: category() == item, onclick: move |_| category.set(item), "{item.label()}" }
                    }
                }
                main { class: "settings-content",
                    h2 { "{category().label()}" }
                    if let Some(value) = data() {
                        fieldset { disabled: busy() || confirm(),
                            match category() {
                                Category::General => rsx! {
                                    label { "Nome" input { value: "{value.name}", oninput: move |e| { if let Some(v) = data.write().as_mut() { v.name = e.value(); } } } }
                                    label { "Descrição" textarea { value: "{value.description}", oninput: move |e| { if let Some(v) = data.write().as_mut() { v.description = e.value(); } } } }
                                },
                                Category::Structure => rsx! { p { "{value.dimension} · {value.scripting_mode} (imutáveis)" } },
                                Category::Video => rsx! {
                                    label { "Largura" input { r#type: "number", value: "{width}", oninput: move |e| width.set(e.value()) } }
                                    label { "Altura" input { r#type: "number", value: "{height}", oninput: move |e| height.set(e.value()) } }
                                    label { input { r#type: "checkbox", checked: value.vsync, onchange: move |e| { if let Some(v) = data.write().as_mut() { v.vsync = e.checked(); } } } "VSync" }
                                },
                                Category::Physics => rsx! { label { "Gravidade" input { r#type: "number", step: "any", value: "{gravity}", oninput: move |e| gravity.set(e.value()) } } },
                                Category::Diagnostics => rsx! { label { input { r#type: "checkbox", checked: value.debug_mode, onchange: move |e| { if let Some(v) = data.write().as_mut() { v.debug_mode = e.checked(); } } } "Modo de depuração" } },
                                _ => rsx! { p { "Categoria reservada. Nenhuma configuração funcional disponível nesta versão." } },
                            }
                        }
                        div { class: "settings-actions",
                            button { disabled: busy() || !dirty || confirm(), onclick: move |_| {
                                if let Some(v) = baseline() {
                                    width.set(v.resolution_width.to_string());
                                    height.set(v.resolution_height.to_string());
                                    gravity.set(v.gravity.to_string());
                                    data.set(Some(v));
                                    error.set(String::new());
                                }
                            }, "Restaurar última gravação" }
                            button { disabled: busy() || !dirty || confirm(), onclick: move |_| {
                                if busy() { return; }
                                let Some(mut settings) = data() else { return; };
                                let (Ok(w), Ok(h), Ok(g)) = (width().parse(), height().parse(), gravity().parse()) else {
                                    error.set("Valores numéricos inválidos.".into()); return;
                                };
                                settings.resolution_width = w;
                                settings.resolution_height = h;
                                settings.gravity = g;
                                let id = id.clone();
                                busy.set(true);
                                error.set(String::new());
                                spawn(async move {
                                    match invoke("save_settings", id, Some(settings)).await {
                                        Ok(value) => {
                                            width.set(value.resolution_width.to_string());
                                            height.set(value.resolution_height.to_string());
                                            gravity.set(value.gravity.to_string());
                                            baseline.set(Some(value.clone()));
                                            data.set(Some(value));
                                            on_saved.call(());
                                        }
                                        Err(message) => error.set(message),
                                    }
                                    busy.set(false);
                                });
                            }, "Salvar" }
                        }
                    }
                    if dirty { p { "Alterações não salvas" } }
                    if busy() { p { "Processando..." } }
                    if !error().is_empty() { p { role: "alert", "{error}" } }
                    if confirm() {
                        section { role: "alertdialog", aria_label: "Descartar alterações",
                            p { "Descartar alterações não salvas?" }
                            button { onclick: move |_| confirm.set(false), "Continuar editando" }
                            button { onclick: move |_| on_close.call(()), "Descartar e voltar" }
                        }
                    }
                }
            }
        }
    }
}
