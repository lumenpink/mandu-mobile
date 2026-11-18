use mandu_core::refs::ReferenceMd;
use mandu_mobile::components::preview::markdown_to_html_with_refs;
use mandu_mobile::state::MobileState;
use std::fs;
use tempfile::tempdir;

#[test]
fn test_mobile_state_citation_picker_and_filtering() {
    let dir = tempdir().expect("tempdir");
    let vault_path = dir.path().to_path_buf();
    let note_path = vault_path.join("artigo_mobile.md");
    let content = r#"---
title: "Artigo Mobile"
ref_collections:
  - "Tese Doutorado"
---
Redigindo introdução no celular:
"#;
    fs::write(&note_path, content).expect("write note");

    let mut state = MobileState::new(&vault_path);

    // Inserir referências no banco do MobileState
    let ref1 = ReferenceMd {
        citekey: "silva2024".to_string(),
        note_path: "refs/silva2024.md".to_string(),
        doi: None,
        title: "Fisiologia Respiratória".to_string(),
        authors_json: Some("Silva, João".to_string()),
        year: Some(2024),
        csl_yaml: None,
        collections: vec!["Tese Doutorado".to_string()],
    };
    let ref2 = ReferenceMd {
        citekey: "santos2023".to_string(),
        note_path: "refs/santos2023.md".to_string(),
        doi: None,
        title: "Algoritmos Distribuídos".to_string(),
        authors_json: Some("Santos, Carlos".to_string()),
        year: Some(2023),
        csl_yaml: None,
        collections: vec!["Sistemas Distribuídos".to_string()],
    };

    if let Some(ref db) = state.db {
        db.index_reference(&ref1).unwrap();
        db.index_reference(&ref2).unwrap();
    }

    // 1. Abrir seletor de citações
    assert!(!state.show_citation_modal);
    state.open_citation_picker();

    assert!(state.show_citation_modal, "Modal deve abrir");
    assert!(
        state.citation_filter_collections,
        "Deve filtrar por coleções da nota ativa por padrão"
    );
    assert_eq!(
        state.allowed_collections,
        Some(vec!["Tese Doutorado".to_string()])
    );
    assert_eq!(
        state.citation_results.len(),
        1,
        "Deve conter apenas a referência da coleção"
    );
    assert_eq!(state.citation_results[0].citekey, "silva2024");

    // 2. Alternar filtro para todas as referências
    state.toggle_citation_filter();
    assert!(
        !state.citation_filter_collections,
        "Filtro deve estar desativado para exibir todas"
    );
    assert_eq!(state.citation_results.len(), 2);

    // 3. Inserir citação
    state.insert_citation("silva2024");
    assert!(
        !state.show_citation_modal,
        "Modal deve fechar após inserção"
    );
    assert!(state.is_dirty, "Estado deve marcar buffer como dirty");
    assert!(
        state.buffer.contains("@silva2024"),
        "Buffer deve conter a citação: {}",
        state.buffer
    );
}

#[test]
fn test_mobile_preview_pipeline_integration() {
    let dir = tempdir().expect("tempdir");
    let vault_path = dir.path().to_path_buf();
    let note_path = vault_path.join("nota_preview.md");
    let content = r#"---
title: "Nota Mobile Preview"
---
%%comentário confidencial que deve ser expurgado%%
Texto com citação: @silva2024.
"#;
    fs::write(&note_path, content).expect("write note");

    let state = MobileState::new(&vault_path);

    let ref1 = ReferenceMd {
        citekey: "silva2024".to_string(),
        note_path: "refs/silva2024.md".to_string(),
        doi: None,
        title: "Fisiologia Respiratória".to_string(),
        authors_json: Some("Silva, João".to_string()),
        year: Some(2024),
        csl_yaml: None,
        collections: vec![],
    };
    if let Some(ref db) = state.db {
        let _ = db.index_reference(&ref1);
    }

    let refs_map = state.get_references_map();
    let html = markdown_to_html_with_refs(content, refs_map.as_ref());

    assert!(
        !html.contains("comentário confidencial que deve ser expurgado"),
        "Esteira Joaju deve expurgar comentários Obsidian do HTML final"
    );
    assert!(
        html.contains("Silva, João") || html.contains("silva2024"),
        "Esteira Joaju deve resolver citação no HTML: {html}"
    );
}
