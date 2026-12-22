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
                        button { disabled: true, "Criar" }
                    }
                    section { class: "projects", aria_label: "Projetos",
                        p { "O índice de projetos ainda não está conectado ao editor Rust." }
                        p { "Use o editor legado para criar, abrir ou exportar projetos." }
                    }
                }
            }
            footer { "Prévia de migração · nenhuma alteração nos projetos existentes" }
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
