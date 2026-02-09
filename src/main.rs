use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use terminal_size::{terminal_size, Width, Height};
use unicode_width::UnicodeWidthChar;
use crossterm::{
    event::{self, Event, KeyCode, KeyModifiers},
    terminal::{self, ClearType},
    execute,
    cursor,
};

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

fn render_page(
    columns: &[Vec<char>],
    page_idx: usize,
    cols_per_page: usize,
    col_height: usize,
    term_width: usize,
    total_pages: usize,
) -> String {
    let start = page_idx * cols_per_page;
    let end = (start + cols_per_page).min(columns.len());
    let page_cols: Vec<_> = columns[start..end].to_vec();

    let actual_cols = page_cols.len();
    let empty_cols = cols_per_page.saturating_sub(actual_cols);
    let left_padding = empty_cols * 4;

    let mut output = String::new();

    for row in 0..col_height {
        for _ in 0..left_padding {
            output.push(' ');
        }
        for (i, col) in page_cols.iter().rev().enumerate() {
            if i > 0 {
                output.push_str("  ");
            }
            output.push_str(&char_padded(col[row]));
        }
        output.push_str("\r\n");
    }

    let page_num = page_idx + 1;
    let label = format!("[ {}/{} | arrows:flip q:quit ]", page_num, total_pages);
    let pad_total = term_width.saturating_sub(label.len());
    let pad_left = pad_total / 2;
    let pad_right = pad_total - pad_left;

    output.push_str("\r\n");
    output.push_str(&"-".repeat(pad_left));
    output.push_str(&label);
    output.push_str(&"-".repeat(pad_right));

    output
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
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <file>", args[0]);
        std::process::exit(1);
    }

    let (term_width, term_height) = terminal_size()
        .map(|(Width(w), Height(h))| (w as usize, h as usize))
        .unwrap_or((80, 24));

    let col_height = term_height.saturating_sub(4).max(10);
    let cols_per_page = (term_width / 4).max(1);

    let file = File::open(&args[1])?;
    let reader = BufReader::new(file);
    let mut full_text = String::new();

    for line in reader.lines() {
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

    let total_pages = (columns.len() + cols_per_page - 1) / cols_per_page;

    terminal::enable_raw_mode()?;
    let mut stdout = io::stdout();

    let mut current_page = 0;

    loop {
        execute!(
            stdout,
            terminal::Clear(ClearType::All),
            cursor::MoveTo(0, 0)
        )?;

        let page_content = render_page(
            &columns,
            current_page,
            cols_per_page,
            col_height,
            term_width,
            total_pages,
        );
        write!(stdout, "{}", page_content)?;
        stdout.flush()?;

        if let Event::Key(key_event) = event::read()? {
            match key_event.code {
                KeyCode::Char('q') | KeyCode::Esc => break,
                KeyCode::Char('c') if key_event.modifiers.contains(KeyModifiers::CONTROL) => break,
                KeyCode::Right | KeyCode::Down | KeyCode::Char(' ') | KeyCode::Enter | KeyCode::Char('j') | KeyCode::Char('l') => {
                    if current_page + 1 < total_pages {
                        current_page += 1;
                    }
                }
                KeyCode::Left | KeyCode::Up | KeyCode::Char('k') | KeyCode::Char('h') | KeyCode::Backspace => {
                    if current_page > 0 {
                        current_page -= 1;
                    }
                }
                KeyCode::Home | KeyCode::Char('g') => {
                    current_page = 0;
                }
                KeyCode::End | KeyCode::Char('G') => {
                    current_page = total_pages - 1;
                }
                _ => {}
            }
        }
    }

    terminal::disable_raw_mode()?;
    execute!(stdout, terminal::Clear(ClearType::All), cursor::MoveTo(0, 0))?;

    Ok(())
}
