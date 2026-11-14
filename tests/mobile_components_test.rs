use mandu_mobile::components::preview::markdown_to_html;
use mandu_mobile::state::{MobileState, ViewMode};
use std::fs;
use tempfile::tempdir;

#[test]
fn test_mobile_state_initialization_and_scan() {
    let dir = tempdir().expect("temp dir");
    let vault_path = dir.path().to_path_buf();

    fs::write(vault_path.join("intro.md"), "# Introdução\nConteúdo aqui").expect("write intro");
    fs::write(vault_path.join("notas.md"), "# Minhas Notas\nOutro texto").expect("write notas");
    fs::write(vault_path.join("ignorar.txt"), "ignorar").expect("write txt");

    let state = MobileState::new(&vault_path);

    assert_eq!(state.notes.len(), 2);
    assert_eq!(state.view_mode, ViewMode::Editor);
    assert!(state.active_note.is_some());
    assert!(!state.buffer.is_empty());
}

#[test]
fn test_mobile_state_create_and_save_note() {
    let dir = tempdir().expect("temp dir");
    let vault_path = dir.path().to_path_buf();
    let mut state = MobileState::new(&vault_path);

    state.create_note("zettelkasten").expect("create note");
    assert_eq!(state.notes.len(), 1);
    assert_eq!(state.active_note.as_ref().unwrap().title, "zettelkasten");

    state.buffer.push_str("Nova ideia vinculada");
    state.is_dirty = true;
    state.save_current_note().expect("save note");

    assert!(!state.is_dirty);
    let saved = fs::read_to_string(vault_path.join("zettelkasten.md")).expect("read file");
    assert!(saved.contains("Nova ideia vinculada"));
    assert!(saved.ends_with('\n'), "Deve ter terminação POSIX newline");
}

#[test]
fn test_mobile_state_toolbar_actions() {
    let dir = tempdir().expect("temp dir");
    let mut state = MobileState::new(dir.path());

    state.apply_toolbar_action("wikilink");
    assert!(state.buffer.contains("[[nota]]"));

    state.apply_toolbar_action("heading");
    assert!(state.buffer.contains("# "));

    state.apply_toolbar_action("task");
    assert!(state.buffer.contains("- [ ] "));

    state.apply_toolbar_action("bold");
    assert!(state.buffer.contains("**negrito**"));

    state.apply_toolbar_action("math");
    assert!(state.buffer.contains("$formula$"));

    assert!(state.is_dirty);
}

#[test]
fn test_markdown_to_html_rendering() {
    let md = "# Título\n\nTexto com **negrito** e [link](https://2lp.in)\n\n- [ ] Tarefa";
    let html = markdown_to_html(md);

    assert!(html.contains("<h1>Título</h1>"));
    assert!(html.contains("<strong>negrito</strong>"));
    assert!(html.contains("https://2lp.in"));
    assert!(html.contains("type=\"checkbox\""));
}

#[test]
fn test_save_or_prompt_opens_modal_when_no_active_note() {
    let dir = tempdir().expect("temp dir");
    let mut state = MobileState::new(dir.path());
    state.active_note = None;
    state.buffer = "# Minha Ideia\nTexto incrível".to_string();
    state.is_dirty = true;

    assert!(!state.show_save_as_modal);
    let saved_immediately = state.save_or_prompt();
    assert!(
        !saved_immediately,
        "Sem nota ativa, não deve salvar diretamente"
    );
    assert!(state.show_save_as_modal, "Deve abrir o modal de salvamento");
    assert_eq!(state.suggested_title(), "Minha Ideia");

    let buf_copy = state.buffer.clone();
    state
        .create_note_with_content("Minha Ideia", &buf_copy)
        .expect("criar nota com conteudo");
    assert!(!state.show_save_as_modal);
    assert!(!state.is_dirty);
    assert!(state.active_note.is_some());
    assert_eq!(state.active_note.as_ref().unwrap().title, "Minha Ideia");

    let file_content = fs::read_to_string(dir.path().join("Minha Ideia.md")).expect("ler arquivo");
    assert!(file_content.contains("Texto incrível"));
}

#[test]
fn test_view_mode_split_transition_and_layout() {
    let dir = tempdir().expect("temp dir");
    let mut state = MobileState::new(dir.path());
    assert_eq!(state.view_mode, ViewMode::Editor);

    state.view_mode = ViewMode::Split;
    assert_eq!(state.view_mode, ViewMode::Split);

    state.buffer = "# Título no Split\nTexto em ambos os lados".to_string();
    state.is_dirty = true;

    state.view_mode = ViewMode::Preview;
    assert_eq!(state.view_mode, ViewMode::Preview);
    assert!(state.is_dirty);
    assert_eq!(state.buffer, "# Título no Split\nTexto em ambos os lados");

    state.view_mode = ViewMode::Split;
    assert_eq!(state.view_mode, ViewMode::Split);
}

