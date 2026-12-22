use crate::projects::{self, CreateRequest};
use dioxus::prelude::*;

#[component]
pub fn CreateForm(on_created: EventHandler<()>) -> Element {
    let mut name = use_signal(String::new);
    let mut description = use_signal(String::new);
    let mut dimension = use_signal(|| "2D".to_string());
    let mut width = use_signal(|| "1920".to_string());
    let mut height = use_signal(|| "1080".to_string());
    let mut gravity = use_signal(|| "9.8".to_string());
    let mut vsync = use_signal(|| true);
    let mut debug = use_signal(|| false);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);

    rsx! {
        form { class: "creation-form",
            onsubmit: move |event| {
                event.prevent_default();
                if busy() { return; }
                let (Ok(w), Ok(h), Ok(g)) = (width().parse(), height().parse(), gravity().parse()) else {
                    error.set("Valores numéricos inválidos.".into());
                    return;
                };
                let request = CreateRequest {
                    name: name(), description: description(), dimension: dimension(),
                    template_id: "custom".into(), resolution_width: w, resolution_height: h,
                    vsync: vsync(), gravity: g, debug_mode: debug(),
                };
                busy.set(true);
                error.set(String::new());
                spawn(async move {
                    match projects::create(request).await {
                        Ok(_) => { busy.set(false); on_created.call(()); }
                        Err(message) => { error.set(message); busy.set(false); }
                    }
                });
            },
            h2 { "Criar projeto C++" }
            label { "Nome"
                input { required: true, maxlength: 120, value: "{name}", oninput: move |e| name.set(e.value()) }
            }
            label { "Descrição"
                textarea { value: "{description}", oninput: move |e| description.set(e.value()) }
            }
            label { "Dimensão (imutável após criação)"
                select { value: "{dimension}", onchange: move |e| dimension.set(e.value()),
                    option { value: "2D", "2D" }
                    option { value: "3D", "3D" }
                }
            }
            p { "Linguagem: C++ · Template: Personalizado" }
            label { "Largura"
                input { r#type: "number", min: "320", max: "7680", required: true, value: "{width}", oninput: move |e| width.set(e.value()) }
            }
            label { "Altura"
                input { r#type: "number", min: "200", max: "4320", required: true, value: "{height}", oninput: move |e| height.set(e.value()) }
            }
            label { "Gravidade"
                input { r#type: "number", min: "0", max: "100", step: "any", required: true, value: "{gravity}", oninput: move |e| gravity.set(e.value()) }
            }
            label { input { r#type: "checkbox", checked: vsync(), onchange: move |e| vsync.set(e.checked()) } "VSync" }
            label { input { r#type: "checkbox", checked: debug(), onchange: move |e| debug.set(e.checked()) } "Depuração" }
            if !error().is_empty() { p { role: "alert", "{error}" } }
            button { r#type: "submit", disabled: busy(), if busy() { "Criando..." } else { "Criar projeto" } }
        }
    }
}
