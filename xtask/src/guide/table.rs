//! A Markdown table with aligned columns, as the repository formats them.

/// The table, header first, each column padded to its widest cell.
pub fn render(header: &[&str], rows: &[Vec<String>]) -> String {
    let mut widths: Vec<usize> = header.iter().map(|cell| width(cell)).collect();
    for row in rows {
        for (column, cell) in row.iter().enumerate() {
            widths[column] = widths[column].max(width(cell));
        }
    }
    let line = |cells: Vec<String>| {
        let padded: Vec<String> = cells
            .iter()
            .zip(&widths)
            .map(|(cell, width)| format!("{cell}{}", " ".repeat(width - self::width(cell))))
            .collect();
        format!("| {} |", padded.join(" | "))
    };
    let mut lines = vec![line(header.iter().map(|cell| cell.to_string()).collect())];
    lines.push(line(
        widths.iter().map(|width| "-".repeat(*width)).collect(),
    ));
    lines.extend(rows.iter().map(|row| line(row.clone())));
    lines.join("\n")
}

/// A cell's width as the formatter counts it: one per character.
fn width(cell: &str) -> usize {
    cell.chars().count()
}
