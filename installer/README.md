# BlueWake Setup

A graphical setup that goes in front of a whole BlueWake build: one program that checks the player's disc, sets the
look, makes the shortcuts and then starts the game. Rust and Tauri 2, with the window in Vue 3.

| Started as | What happens |
| --- | --- |
| no words | The window: set up, play or remove |
| `--play [--home=DIR]` | The game, as it was set up (what the shortcuts run) |
| `--setup [--home=DIR]` | The window, for a setup that is there already |
| `--prepare --game=DISC --data=DIR` | RecompLauncher's setup step: no window, `progress` lines |
| anything else, or `RECOMPLAUNCHER=1` | Straight to the game, with the same words |

Removing it deletes only the files the setup put there. Saves, settings and the disc image stay.

## Build

Docker does the work; nothing else has to be installed.

    ./build.sh ./package.sh VERSION GAME OUT_DIR [linux|windows]

GAME is a finished BlueWake AppImage or Windows zip. The result holds translated game code like its source, so
the rules in [AGENTS.md](../AGENTS.md#releases) apply to it: don't upload it.

## Work on it

`./build.sh npm run build` makes `dist/`. Opened in a browser, it runs on pretend data; `?at=look`, `?at=install&slow`
and the others in `src/pretend.ts` open one screen. The tests are `cargo test` in `src-tauri`; `BLUEWAKE_TEST_DISC=FILE`
adds the one that reads a real disc. The pictures in `public/shots` were taken in BlueWake 0.14.0.
