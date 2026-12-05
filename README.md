# Vultrite Native Plugin Template

A Rust template for native [Vultrite](https://github.com/VultriteMC/Vultrite) plugins using C ABI v11. The example adds `/nativeping` and `/nping` for players and replies in chat.

```sh
git clone https://github.com/VultriteMC/Vultrite-Plugin-Template-native.git
cd Vultrite-Plugin-Template-native
cargo build --release --locked
```

Copy the artifact from `target/release/` to the server's `plugins/` directory and restart. Use the library built for the **server's** operating system.

| Platform | File |
| --- | --- |
| Windows | `vultrite_native_template.dll` |
| Linux | `libvultrite_native_template.so` |
| macOS | `libvultrite_native_template.dylib` |

Join the server and run `/nativeping`. The command and alias use `native-template:command.nativeping`. A permission provider can grant or deny the node. This example handles player commands through the ABI callback. For console commands, use a command executor from the Wasm API.

To start your plugin, change the package name and version in `Cargo.toml`, update `NAME` in `src/lib.rs`, and rename the command. `src/abi.rs` declares the host types. Preserve the order and types of the `repr(C)` fields. The host lends identifiers and buffers until the callback returns. Native libraries run with the privileges of the server process.

See the [native plugin guide](https://github.com/VultriteMC/Vultrite-Docs/blob/main/plugins/native.md) for the callback and permission extension contracts.

## License

This template is available under the [MIT License](LICENSE). Keep the copyright and license notices when distributing copies or substantial portions of the template.
