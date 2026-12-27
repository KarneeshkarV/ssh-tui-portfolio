# SSH portfolio in Blood

Karneeshkar V’s terminal portfolio, ported from Rust and Ratatui to Blood.
The app runs inside an interactive UTF-8 terminal, including one allocated by SSH.
Pages appear immediately, while the Rust version reveals sections over several ticks.
The Neovim and Linux artwork still alternates, and the three charts use simulated data generated in memory.

![Intro at 120 columns with the Neovim frame](docs/intro.png)

## Try it

Use Blood 0.0.24 and Clang 16 or newer.
The manifest pins the compiler, and the lockfile pins the terminal packages.
From this directory, fetch the dependencies once and launch the app.

```sh
blood pkg fetch
blood run --frozen
```

Use an 80×24 terminal or larger to see the whole intro at once.
Wider windows show the full artwork and put experience and projects side by side.
Below 40×10, the app waits for a larger window and still accepts quit keys.

| Key | Action |
| --- | --- |
| `n` or → | Next page |
| `p` or ← | Previous page |
| `[` and `]` | Switch the call sign between Karneeshkar V and Veera |
| ↓ / ↑ or `j` / `k` | Scroll one row |
| Page Down / Page Up | Scroll one screen with a line of overlap |
| Home / End | First or last visible section |
| `q`, Esc or Ctrl+C | Quit and restore the terminal |

The original navigation loop is intentional.
From Pulse, `n` returns to Profile.
From Profile, `p` returns to Intro.

## Build and test

```sh
blood check --frozen
blood lint --frozen --dead
blood test --frozen
blood build --frozen --release -o ssh-tui
./ssh-tui
```

The executable uses the terminal attached to standard input and output.
It starts no server and needs no external assets.
When running it through an existing SSH session, allocate a pseudo-terminal with `ssh -t`.

## Explore the code

Start with `state.blood` and follow a key press through `App.handle` and a timer tick through `App.tick`.
The page enum preserves the original transitions.
Three fixed-size ring buffers each retain 100 samples and advance every 200 ms.
The intro changes artwork every fourth tick.

In `main.blood`, the `needs` clauses declare which services the event loop uses.
The terminal host is a linear value.
Closing it with `move` consumes the handle and restores the terminal.
The screen encoder sends changes only when the frame differs.

`layout.blood` wraps text by terminal cell width and scrolls the body between fixed navigation bars.
`intro.blood`, `profile.blood` and `pulse.blood` build the four pages.
The two different contact addresses on Intro and Profile come from the original portfolio.

For a small exercise, change the intro cadence in `App.tick` and adjust its test in `tests.blood`.
Run `blood test -k "intro"` while iterating.
