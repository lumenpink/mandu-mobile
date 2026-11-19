use dioxus::prelude::*;
use joaju::{ReferenceNote, ReferenceSource};
use std::collections::HashMap;

#[derive(Props, Clone, PartialEq)]
pub struct NotePreviewProps {
    pub content: String,
    #[props(default)]
    pub references: Option<HashMap<String, mandu_core::refs::ReferenceMd>>,
}

#[must_use]
pub fn markdown_to_html_with_refs(
    markdown: &str,
    references: Option<&HashMap<String, mandu_core::refs::ReferenceMd>>,
) -> String {
    let converted: Option<HashMap<String, ReferenceNote>> = references.map(|refs_map| {
        refs_map
            .iter()
            .map(|(k, v)| {
                let authors: Vec<String> = if let Some(ref aj) = v.authors_json {
                    if aj.starts_with('[') {
                        serde_json::from_str(aj).unwrap_or_else(|_| vec![aj.clone()])
                    } else {
                        vec![aj.clone()]
                    }
                } else {
                    Vec::new()
                };

                (
                    k.clone(),
                    ReferenceNote {
                        citekey: v.citekey.clone(),
                        title: v.title.clone(),
                        authors,
                        year: v.year,
                        doi: v.doi.clone(),
                        publisher: None,
                        journal: None,
                    },
                )
            })
            .collect()
    });

    let source = converted.as_ref().map(ReferenceSource::from);

    joaju::compile_markdown_to_html_with_source(markdown, source).unwrap_or_else(|e| {
        let escaped = e
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        format!(
            "<div class=\"joaju-compile-error\" style=\"color: #ff5555; background: #282a36; padding: 12px; border-radius: 6px;\">Erro de compilação: {escaped}</div>"
        )
    })
}

#[must_use]
pub fn markdown_to_html(markdown: &str) -> String {
    markdown_to_html_with_refs(markdown, None)
}

#[component]
pub fn NotePreview(props: NotePreviewProps) -> Element {
    let rendered = markdown_to_html_with_refs(&props.content, props.references.as_ref());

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
