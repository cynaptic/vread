use std::io::{self, BufRead, Write};
use terminal_size::{terminal_size, Width, Height};
use unicode_width::UnicodeWidthChar;

fn text_to_columns(text: &str, col_height: usize) -> Vec<Vec<char>> {
    let chars: Vec<char> = text.chars().collect();
    let mut columns = Vec::new();

    for chunk in chars.chunks(col_height) {
        let mut col: Vec<char> = chunk.to_vec();
        while col.len() < col_height {
            col.push('　');
        }
        columns.push(col);
    }

    columns
}

fn char_padded(c: char) -> String {
    let w = c.width().unwrap_or(0);
    if w == 0 {
        "  ".to_string()
    } else if w == 1 {
        format!("{} ", c)
    } else {
        c.to_string()
    }
}

fn main() {
    if let Err(e) = run() {
        if e.kind() != io::ErrorKind::BrokenPipe {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}

fn run() -> io::Result<()> {
    let (term_width, term_height) = terminal_size()
        .map(|(Width(w), Height(h))| (w as usize, h as usize))
        .unwrap_or((80, 24));

    let col_height = term_height.saturating_sub(4).max(10);
    let cols_per_page = (term_width / 4).max(1);

    let stdin = io::stdin();
    let mut full_text = String::new();

    for line in stdin.lock().lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        full_text.push_str("　　");
        full_text.push_str(trimmed);

        let current_len = full_text.chars().count();
        let padding = (col_height - (current_len % col_height)) % col_height;
        for _ in 0..padding {
            full_text.push('　');
        }
    }

    if full_text.is_empty() {
        return Ok(());
    }

    let columns = text_to_columns(&full_text, col_height);

    if columns.is_empty() {
        return Ok(());
    }

    let stdout = io::stdout();
    let mut out = stdout.lock();

    let total_pages = (columns.len() + cols_per_page - 1) / cols_per_page;

    for page_idx in 0..total_pages {
        let start = page_idx * cols_per_page;
        let end = (start + cols_per_page).min(columns.len());
        let page_cols: Vec<_> = columns[start..end].to_vec();

        let actual_cols = page_cols.len();
        let empty_cols = cols_per_page.saturating_sub(actual_cols);
        let left_padding = empty_cols * 4;

        for row in 0..col_height {
            let mut line = String::new();
            for _ in 0..left_padding {
                line.push(' ');
            }
            for (i, col) in page_cols.iter().rev().enumerate() {
                if i > 0 {
                    line.push_str("  ");
                }
                line.push_str(&char_padded(col[row]));
            }
            writeln!(out, "{}", line)?;
        }

        let page_num = page_idx + 1;
        let label = format!(" [ Page {}/{} ] ", page_num, total_pages);
        let pad_total = term_width.saturating_sub(label.len());
        let pad_left = pad_total / 2;
        let pad_right = pad_total - pad_left;

        writeln!(out)?;
        writeln!(out, "{}{}{}", "━".repeat(pad_left), label, "━".repeat(pad_right))?;
        writeln!(out)?;
    }

    Ok(())
}
