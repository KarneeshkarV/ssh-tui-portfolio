# ssh-tui

Explore Karneeshkar V’s portfolio in an interactive terminal.
Use `n` and `p` to change pages and `q` to quit.

## Run locally

Run the Rust and Ratatui app with `cargo run --locked --release`.
For detailed error reports and backtraces, use `cargo run --locked --release --features color-eyre`.
The default build uses standard I/O errors so it can skip compiling the reporting libraries.

To try the [Blood port](blood/README.md), install Blood 0.0.24 and run these commands from the repository root.

```sh
cd blood
blood pkg fetch
blood run --frozen
```

## Live over SSH

The live service runs the Rust app.

```sh
ssh tuiuser@ssh.123343.xyz -p 2222
```

## License

Copyright (c) Karneeshkar <karneeshkar68@gmail.com>

This project is licensed under the MIT license ([LICENSE] or <http://opensource.org/licenses/MIT>)

[LICENSE]: ./LICENSE
