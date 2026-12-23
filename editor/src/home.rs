use dioxus::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Panel {
    Files,
    Extensions,
    Settings,
}

fn toggle(current: Option<Panel>, requested: Panel) -> Option<Panel> {
    if current == Some(requested) {
        None
    } else {
        Some(requested)
    }
}

#[component]
pub fn Home() -> Element {
    let mut panel = use_signal(|| None::<Panel>);
    let active = panel();
    let mut creating = use_signal(|| false);
    let mut discovery = use_resource(crate::projects::list);
    let mut editing = use_signal(|| None::<String>);
    if let Some(id) = editing() {
        return rsx! { crate::settings::ProjectSettings { key: "{id}", id: id.clone(), on_saved: move |_| discovery.restart(), on_close: move |_| { editing.set(None); discovery.restart(); } } };
    }

    rsx! {
        div { class: "background",
            header {
                nav { class: "home-button-group", aria_label: "Navegação principal",
                    button {
                        aria_pressed: active == Some(Panel::Files),
                        onclick: move |_| panel.set(toggle(panel(), Panel::Files)),
                        "Arquivos"
                    }
                    button {
                        aria_pressed: active == Some(Panel::Extensions),
                        onclick: move |_| panel.set(toggle(panel(), Panel::Extensions)),
                        "Extensões"
                    }
                }
                h1 { "LUMENION" }
                button {
                    aria_pressed: active == Some(Panel::Settings),
                    onclick: move |_| panel.set(toggle(panel(), Panel::Settings)),
                    "Configurações"
                }
            }
            div { class: "layout-body",
                if let Some(section) = active {
                    aside { class: "left-bar",
                        match section {
                            Panel::Files => rsx! {
                                h2 { "Arquivos" }
                                button { disabled: true, "Importar" }
                                p { "Importação .light ainda não migrada." }
                            },
                            Panel::Extensions => rsx! {
                                h2 { "Extensões" }
                                input { r#type: "search", placeholder: "Nome da extensão", disabled: true }
                                button { disabled: true, "Gerenciar" }
                                p { "Serviço de extensões ainda não migrado." }
                            },
                            Panel::Settings => rsx! {
                                h2 { "Configurações" }
                                p { "Preferências do editor ainda não migradas." }
                            },
                        }
                    }
                }
                main { class: "main-body",
                    div { class: "main-buttons",
                        h2 { "Projetos" }
                        button { onclick: move |_| discovery.restart(), "Atualizar" }
                        button { onclick: move |_| creating.set(!creating()), "Criar" }
                    }
                    if creating() {
                        crate::creation::CreateForm { on_created: move |_| { creating.set(false); discovery.restart(); } }
                    }
                    section { class: "projects", aria_label: "Projetos",
                        match &*discovery.read() {
                            None => rsx! { p { "Carregando projetos..." } },
                            Some(Err(error)) => rsx! { p { role: "alert", "{error}" } },
                            Some(Ok(result)) => rsx! {
                                if result.projects.is_empty() {
                                    p { "Nenhum manifesto físico encontrado." }
                                }
                                for project in &result.projects {
                                    article { key: "{project.id}", class: "project-card",
                                        h2 { "{project.name}" }
                                        p { "{project.description}" }
                                        p { "{project.dimension} · {project.scripting_mode}" }
                                        button { disabled: true, "Abrir Projeto" }
                                        if project.scripting_mode == "cpp" {
                                            button { onclick: { let id = project.id.clone(); move |_| editing.set(Some(id.clone())) }, "Editar configurações" }
                                        }
                                    }
                                }
                                for error in &result.errors {
                                    p { role: "alert", "{error}" }
                                }
                            },
                        }
                        p { "A abertura e exportação de projetos ainda não foram migradas." }
                    }
                }
            }
            footer { "Prévia de migração · criação C++ disponível" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggles_and_switches_panels() {
        assert_eq!(toggle(None, Panel::Files), Some(Panel::Files));
        assert_eq!(toggle(Some(Panel::Files), Panel::Files), None);
        assert_eq!(
            toggle(Some(Panel::Files), Panel::Extensions),
            Some(Panel::Extensions)
        );
        assert_eq!(
            toggle(Some(Panel::Extensions), Panel::Settings),
            Some(Panel::Settings)
        );
    }
}
