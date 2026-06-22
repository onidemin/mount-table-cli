use crate::mounts::MountEntry;

pub fn render_table(entries: &[MountEntry], header: bool) -> String {
    let mut widths = [6usize, 6usize, 4usize, 7usize];
    for entry in entries {
        widths[0] = widths[0].max(entry.source.len());
        widths[1] = widths[1].max(entry.target.len());
        widths[2] = widths[2].max(entry.fstype.len());
        widths[3] = widths[3].max(entry.options.join(",").len());
    }
    let mut output = String::new();
    if header {
        push_row(&mut output, &["SOURCE", "TARGET", "TYPE", "OPTIONS"], &widths);
    }
    for entry in entries {
        let options = entry.options.join(",");
        push_row(
            &mut output,
            &[
                entry.source.as_str(),
                entry.target.as_str(),
                entry.fstype.as_str(),
                options.as_str(),
            ],
            &widths,
        );
    }
    output
}

fn push_row(output: &mut String, cells: &[&str], widths: &[usize; 4]) {
    for (index, cell) in cells.iter().enumerate() {
        if index > 0 {
            output.push_str("  ");
        }
        output.push_str(cell);
        let padding = widths[index].saturating_sub(cell.len());
        for _ in 0..padding {
            output.push(' ');
        }
    }
    output.push('\n');
}
