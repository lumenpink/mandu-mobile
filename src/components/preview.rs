use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct NotePreviewProps {
    pub content: String,
}

#[must_use]
pub fn markdown_to_html(markdown: &str) -> String {
    joaju::compile_markdown_to_html(markdown).unwrap_or_else(|e| {
        let escaped = e
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        format!(
            "<div class=\"joaju-compile-error\" style=\"color: #ff5555; background: #282a36; padding: 12px; border-radius: 6px;\">Erro de compilação: {escaped}</div>"
        )
    })
}

#[component]
pub fn NotePreview(props: NotePreviewProps) -> Element {
    let rendered = markdown_to_html(&props.content);

    rsx! {
        div {
            class: "note-preview",
            style: "flex: 1; padding: 16px; overflow-y: auto; background: #121316; color: #e1e3e8; font-family: sans-serif; line-height: 1.6;",
            div {
                dangerous_inner_html: "{rendered}",
            }
        }
    }
}
