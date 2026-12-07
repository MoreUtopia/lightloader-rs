# lightloader-rs

A yet another fire bootloader on the web. Specifically, it's the [Lightloader](https://github.com/gorciu-official/Lightloader)'s rewrite in Rust.

## Get it to work

Install Rust. I won't tell you how to install Rust, figure this out, that isn't hard really.

Install `cargo-make` CLI:

```
cargo install cargo-make 
```

Congratulations, you now have every dependency needed for building this project.

Build it:

```
cargo build
```

You should have Lightloader-rs in `target/x86_64-unknown-uefi/debug/lightloader.efi`

Alternativelly, you can start it right now with QEMU:

```
cargo make run-qemu
```
