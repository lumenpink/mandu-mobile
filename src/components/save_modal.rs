use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct SaveAsModalProps {
    pub suggested_title: String,
    pub on_save: EventHandler<String>,
    pub on_cancel: EventHandler<()>,
}

#[component]
pub fn SaveAsModal(props: SaveAsModalProps) -> Element {
    let mut title_input = use_signal(|| props.suggested_title.clone());

    rsx! {
        div {
            class: "save-as-modal-backdrop",
            style: "position: fixed; top: 0; left: 0; right: 0; bottom: 0; background: rgba(0, 0, 0, 0.75); display: flex; align-items: center; justify-content: center; z-index: 100; padding: 20px; box-sizing: border-box;",
            div {
                class: "save-as-modal-content",
                style: "background: #18191f; border: 1px solid #44475a; border-radius: 8px; padding: 20px; width: 100%; max-width: 400px; display: flex; flex-direction: column; gap: 16px; box-shadow: 0 8px 24px rgba(0,0,0,0.5);",
                h3 {
                    style: "margin: 0; color: #f8f8f2; font-size: 18px;",
                    "Salvar Nova Nota"
                }
                p {
                    style: "margin: 0; color: #6272a4; font-size: 14px;",
                    "Escolha um título para salvar a nota no cofre:"
                }
                input {
                    r#type: "text",
                    value: "{title_input}",
                    placeholder: "Título da nota...",
                    style: "width: 100%; padding: 10px 12px; background: #282a36; border: 1px solid #44475a; border-radius: 6px; color: #f8f8f2; font-size: 16px; box-sizing: border-box; outline: none;",
                    oninput: move |evt| title_input.set(evt.value()),
                }
                div {
                    style: "display: flex; justify-content: flex-end; gap: 10px;",
                    button {
                        style: "background: #282a36; color: #f8f8f2; border: 1px solid #44475a; border-radius: 6px; padding: 8px 16px; cursor: pointer; font-size: 14px;",
                        onclick: move |_| props.on_cancel.call(()),
                        "Cancelar"
                    }
                    button {
                        style: "background: #50fa7b; color: #1e1f29; border: none; font-weight: bold; border-radius: 6px; padding: 8px 16px; cursor: pointer; font-size: 14px;",
                        onclick: move |_| {
                            let t = title_input().trim().to_string();
                            if !t.is_empty() {
                                props.on_save.call(t);
                            }
                        },
                        "Salvar Nota"
                    }
                }
            }
        }
    }
}
