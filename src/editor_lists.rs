//! Parser e reordenador inteligente de listas Markdown para o editor móvel do Mandu.

/// Categoria de lista detectada no texto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListKind {
    Unordered(char),
    Checklist(char),
    Ordered(usize),
}

/// Metadados do prefixo de lista extraídos de uma linha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListPrefixInfo {
    pub indent: String,
    pub kind: ListKind,
    pub marker_len: usize,
}

/// Analisa se a linha começa com um prefixo de lista reconhecido.
#[must_use]
pub fn parse_list_prefix(line: &str) -> Option<ListPrefixInfo> {
    let indent_len = line.chars().take_while(|c| *c == ' ' || *c == '\t').count();
    let indent = line[..indent_len].to_string();
    let after_indent = &line[indent_len..];

    // Checklist: e.g. "- [ ] ", "- [x] ", "* [ ] ", "* [x] "
    if after_indent.starts_with("- [ ] ")
        || after_indent.starts_with("- [x] ")
        || after_indent.starts_with("- [X] ")
        || after_indent.starts_with("* [ ] ")
        || after_indent.starts_with("* [x] ")
        || after_indent.starts_with("* [X] ")
    {
        let bullet = after_indent.chars().next().unwrap_or('-');
        return Some(ListPrefixInfo {
            indent,
            kind: ListKind::Checklist(bullet),
            marker_len: indent_len + 6,
        });
    }

    // Não ordenada: "- ", "* ", "+ "
    if after_indent.starts_with("- ")
        || after_indent.starts_with("* ")
        || after_indent.starts_with("+ ")
    {
        let bullet = after_indent.chars().next().unwrap_or('-');
        return Some(ListPrefixInfo {
            indent,
            kind: ListKind::Unordered(bullet),
            marker_len: indent_len + 2,
        });
    }

    // Ordenada: e.g. "1. ", "12. "
    let digits_len = after_indent
        .chars()
        .take_while(char::is_ascii_digit)
        .count();
    if digits_len > 0 && after_indent[digits_len..].starts_with(". ") {
        if let Ok(num) = after_indent[..digits_len].parse::<usize>() {
            return Some(ListPrefixInfo {
                indent,
                kind: ListKind::Ordered(num),
                marker_len: indent_len + digits_len + 2,
            });
        }
    }

    None
}

/// Renumera itens de lista ordenada contíguos com a mesma indentação a partir de `start_row`.
pub fn renumber_ordered_list(
    lines: &mut [String],
    start_row: usize,
    expected_indent: &str,
    mut next_seq: usize,
) {
    for line in lines.iter_mut().skip(start_row) {
        if let Some(info) = parse_list_prefix(line) {
            if info.indent == expected_indent {
                if let ListKind::Ordered(_) = info.kind {
                    let content = &line[info.marker_len..];
                    *line = format!("{}{next_seq}. {content}", info.indent);
                    next_seq += 1;
                    continue;
                }
            }
        }
        break;
    }
}

/// Varre todo o texto e renumera sequencialmente todas as listas ordenadas encontradas.
#[must_use]
pub fn reorder_all_ordered_lists(text: &str) -> String {
    let mut lines: Vec<String> = text.lines().map(ToString::to_string).collect();

    for i in 0..lines.len() {
        if let Some(info) = parse_list_prefix(&lines[i]) {
            if let ListKind::Ordered(_) = info.kind {
                let mut prev_num = None;
                for prev_line in lines[..i].iter().rev() {
                    let trimmed = prev_line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    if let Some(prev_info) = parse_list_prefix(prev_line) {
                        if prev_info.indent == info.indent {
                            if let ListKind::Ordered(num) = prev_info.kind {
                                prev_num = Some(num);
                            }
                            break;
                        } else if prev_info.indent.len() < info.indent.len() {
                            break;
                        }
                    } else {
                        let line_indent_len = prev_line
                            .chars()
                            .take_while(|c| *c == ' ' || *c == '\t')
                            .count();
                        if line_indent_len <= info.indent.len() {
                            break;
                        }
                    }
                }

                let next_seq = prev_num.map(|n| n + 1).unwrap_or(1);
                let content = &lines[i][info.marker_len..];
                lines[i] = format!("{}{next_seq}. {content}", info.indent);
            }
        }
    }

    let mut result = lines.join("\n");
    if text.ends_with('\n') && !result.ends_with('\n') {
        result.push('\n');
    }
    result
}

/// Calcula a continuação de uma lista ordenada ou cancelamento em linha vazia.
#[must_use]
pub fn continue_smart_list(line: &str) -> String {
    if let Some(info) = parse_list_prefix(line) {
        let content = &line[info.marker_len..];
        if content.trim().is_empty() {
            // Se o item estava vazio, encerra a lista
            String::new()
        } else {
            match info.kind {
                ListKind::Ordered(num) => format!("{line}\n{}{}. ", info.indent, num + 1),
                ListKind::Unordered(b) => format!("{line}\n{}{b} ", info.indent),
                ListKind::Checklist(b) => format!("{line}\n{}{b} [ ] ", info.indent),
            }
        }
    } else {
        format!("{line}\n")
    }
}
