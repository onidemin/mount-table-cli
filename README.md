# mount-table-cli

A small Rust command that reads mount table entries and prints the ones matching a filesystem type or mount option.

It uses only the standard library and reads `/proc/mounts` by default. The output is a plain table with source, target, type, and options.

Build and run:

```
cargo run -- --type ext4
```
