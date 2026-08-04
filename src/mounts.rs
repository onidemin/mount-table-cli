use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountEntry {
    pub source: String,
    pub target: String,
    pub fstype: String,
    pub options: Vec<String>,
}

impl MountEntry {
    pub fn has_option(&self, wanted: &str) -> bool {
        self.options.iter().any(|option| option == wanted)
    }
}

pub fn decode_field(field: &str) -> String {
    let bytes = field.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'\\' && index + 3 < bytes.len() {
            let a = bytes[index + 1].wrapping_sub(b'0');
            let b = bytes[index + 2].wrapping_sub(b'0');
            let c = bytes[index + 3].wrapping_sub(b'0');
            if a < 8 && b < 8 && c < 8 {
                let value = (a as u32) * 64 + (b as u32) * 8 + c as u32;
                decoded.push(value as u8);
                index += 4;
                continue;
            }
        }
        decoded.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

pub fn parse_line(line: &str) -> Option<MountEntry> {
    let mut fields = line.split_whitespace();
    let source = fields.next()?;
    let target = fields.next()?;
    let fstype = fields.next()?;
    let options = fields.next()?;
    Some(MountEntry {
        source: decode_field(source),
        target: decode_field(target),
        fstype: decode_field(fstype),
        options: options
            .split(',')
            .filter(|option| !option.is_empty())
            .map(decode_field)
            .collect(),
    })
}

pub fn read_mounts(path: &Path) -> io::Result<Vec<MountEntry>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut entries = Vec::new();
    for line in reader.lines() {
        let line = line?;
        if let Some(entry) = parse_line(&line) {
            entries.push(entry);
        }
    }
    Ok(entries)
}

pub fn filter_entries(
    entries: &[MountEntry],
    fstype: Option<&str>,
    option: Option<&str>,
) -> Vec<MountEntry> {
    entries
        .iter()
        .filter(|entry| fstype.map_or(true, |wanted| entry.fstype == wanted))
        .filter(|entry| option.map_or(true, |wanted| entry.has_option(wanted)))
        .cloned()
        .collect()
}
