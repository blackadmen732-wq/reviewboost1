//! The customer-list CSV reader (`frontend/lib/csv/parse.ts`): quoted fields, doubled quotes, newlines
//! inside quotes, a byte-order mark, and comma, semicolon or tab separators. Nothing is
//! evaluated: a cell that starts with `=` stays text.

use reviewboost_js as js;

/// `MAX_CSV_ROWS`.
pub const MAX_CSV_ROWS: usize = 2010;
/// `MAX_CSV_COLUMNS`.
pub const MAX_CSV_COLUMNS: usize = 26;

/// Port of `detectDelimiter`: the separator that splits some early line into the most fields.
pub fn detect_delimiter(text: &str) -> char {
    let mut best = [0_usize; 3]; // , ; \t
    let mut rest = Some(text);
    for _ in 0..10 {
        // `text.split(/\r?\n/, 10)`
        let Some(current) = rest else { break };
        let (line, next) = match current.find('\n') {
            Some(i) => {
                let line = &current[..i];
                (
                    line.strip_suffix('\r').unwrap_or(line),
                    Some(&current[i + 1..]),
                )
            }
            None => (current, None),
        };
        rest = next;
        let mut counts = [0_usize; 3];
        let mut quoted = false;
        for c in line.chars() {
            match c {
                '"' => quoted = !quoted,
                ',' if !quoted => counts[0] += 1,
                ';' if !quoted => counts[1] += 1,
                '\t' if !quoted => counts[2] += 1,
                _ => {}
            }
        }
        for (b, c) in best.iter_mut().zip(counts) {
            *b = (*b).max(c);
        }
    }
    let [comma, semicolon, tab] = best;
    if tab > comma && tab >= semicolon {
        '\t'
    } else if semicolon > comma {
        ';'
    } else {
        ','
    }
}

/// Port of `parseCsv`. Cells are trimmed; rows stop at 2010 and columns at 26.
pub fn parse_csv(input: &str) -> Vec<Vec<String>> {
    let text = input.strip_prefix('\u{FEFF}').unwrap_or(input);
    let delimiter = detect_delimiter(text);
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut quoted = false;

    let end_field = |row: &mut Vec<String>, field: &mut String| {
        if row.len() < MAX_CSV_COLUMNS {
            row.push(js::trim(field).to_string());
        }
        field.clear();
    };

    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    quoted = false;
                }
            } else {
                field.push(c);
            }
            continue;
        }
        if c == '"' && js::trim(&field).is_empty() {
            field.clear();
            quoted = true;
        } else if c == delimiter {
            end_field(&mut row, &mut field);
        } else if c == '\n' || c == '\r' {
            if c == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
            end_field(&mut row, &mut field);
            rows.push(core::mem::take(&mut row));
            if rows.len() >= MAX_CSV_ROWS {
                return rows;
            }
        } else {
            field.push(c);
        }
    }
    if !field.is_empty() || !row.is_empty() {
        end_field(&mut row, &mut field);
        rows.push(row);
    }
    rows
}
