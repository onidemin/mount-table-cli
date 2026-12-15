#[path = "../src/mounts.rs"]
mod mounts;

use mounts::{filter_entries, parse_line};

#[test]
fn matches_exact_option_only() {
    let entries = vec![
        parse_line("tmpfs /run tmpfs rw,nosuid,nodev 0 0").unwrap(),
        parse_line("tmpfs /tmp tmpfs rw,noexec 0 0").unwrap(),
    ];
    let filtered = filter_entries(&entries, None, Some("noexec"));
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].target, "/tmp");
}

#[test]
fn type_and_option_must_both_match() {
    let entries = vec![
        parse_line("/dev/sda1 / ext4 rw,relatime 0 0").unwrap(),
        parse_line("/dev/sdb1 /data xfs rw,relatime 0 0").unwrap(),
    ];
    let filtered = filter_entries(&entries, Some("xfs"), Some("rw"));
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].fstype, "xfs");
}
