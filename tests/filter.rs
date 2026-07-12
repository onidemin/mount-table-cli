#[path = "../src/mounts.rs"]
mod mounts;

use mounts::{decode_field, filter_entries, parse_line};

#[test]
fn parses_mount_line() {
    let entry = parse_line("/dev/sda1 / ext4 rw,relatime 0 0").unwrap();
    assert_eq!(entry.source, "/dev/sda1");
    assert_eq!(entry.target, "/");
    assert_eq!(entry.fstype, "ext4");
    assert_eq!(entry.options.join(","), "rw,relatime");
}

#[test]
fn decodes_escaped_spaces() {
    assert_eq!(decode_field("/media/My\\040Disk"), "/media/My Disk");
    assert_eq!(decode_field("plain"), "plain");
}

#[test]
fn filters_by_type_and_option() {
    let entries = vec![
        parse_line("/dev/sda1 / ext4 rw,relatime 0 0").unwrap(),
        parse_line("tmpfs /tmp tmpfs rw,nosuid 0 0").unwrap(),
        parse_line("/dev/sdb1 /backup ext4 ro,relatime 0 0").unwrap(),
    ];
    let filtered = filter_entries(&entries, Some("ext4"), Some("rw"));
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].target, "/");
}

#[test]
fn keeps_all_without_filters() {
    let entries = vec![
        parse_line("/dev/sda1 / ext4 rw,relatime 0 0").unwrap(),
        parse_line("tmpfs /run tmpfs rw,nosuid 0 0").unwrap(),
    ];
    let filtered = filter_entries(&entries, None, None);
    assert_eq!(filtered.len(), entries.len());
}
