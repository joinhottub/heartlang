---
name: heart
description: Install Heart and write, test and run programs in it. Heart is Hottub's language for music and small WebAssembly programs, built on Blood. Use when a task names the Heart language or heart.hottub.tech, or touches `.heart` files, `package.heart` or `workspace.heart`.
---

# Heart

Heart is [Blood](https://github.com/anomalyco/blood), unchanged, with Hottub's own command, packages and rules for music and
small WebAssembly programs. Files end in `.heart`. Heart is 0.1 and Blood is early pre-alpha: expect changes, and don't use
either for anything that has to keep working.

## Get it

A Mac with Apple silicon, or Linux with an x86-64 (Intel since 2013, AMD Ryzen) or ARM processor; on Windows, inside WSL. It asks
nothing and needs no administrator:

```sh
curl -fsSL https://github.com/joinhottub/heartlang/releases/latest/download/heart-$(uname -sm | tr ' ' -).tar.gz | tar -xzC ~ && ~/.heart/bin/heart setup
```

- With Homebrew: `brew install joinhottub/tap/heart`. Then there is nothing to set up, and Homebrew updates it.
  `heart setup` only gives `.heart` files their icon there.
- Everything goes into `~/.heart`. One line goes into the file your shell reads at its start; `heart setup --no-path` leaves
  that out. In the shell you are in now, call `~/.heart/bin/heart`. On a desktop, `.heart` files get their icon.
- Setup fetches Blood's compiler (about 135 MB; 400 MB free) from Blood's release on GitHub and checks its SHA-256. It needs
  `github.com` and `release-assets.githubusercontent.com`. Offline: `heart setup --compiler FILE` with the same archive.
- `heart doctor --json` says what is there: `canTest`, `canRun`, `canBuildWasm`, and what is missing.
- `heart update` fetches a newer one, `heart remove --yes` takes it all away.

## Begin

```sh
heart new hello && cd hello
heart test     # needs no C compiler, no sound, no clock, no network
heart run      # needs a C compiler
```

`package.heart` holds the name, the entry and what the program may reach. Programs lie in `src/`, their tests beside them in
`src/NAME_tests.heart`. With several packages, a `workspace.heart` above them lists them.

## Work

- After every change: `heart check`, then `heart test`. Before you are done: `heart lint`.
- Look before you write: `heart guide`, `heart guide std`, `heart guide list`, `heart map --sig 'std.*text*'`,
  `heart pkg search WORD`.
- One file that uses only `std` needs no project: `heart run FILE.heart`. `heart check`, `heart test` and `heart lint` take one
  too.
- Every command of Blood works as `heart COMMAND`, and messages name your `.heart` files. Where a text about the language says
  `blood`, write `heart`; where it says `.blood`, write `.heart`.
- Leave `.heart-build/` alone and out of git. Heart lays your project out there for the compiler.

## What surprises people

- A package's name is its namespace: package `rhythm` holds `namespace rhythm`. Another package uses it with
  `Dep { name: "rhythm", caps: [] }` and calls `rhythm.pulse(...)`.
- `caps` is what a program may reach: `[]` is nothing, `[.Stdio]` the screen. Say as little as will do.
- A function names what it needs (`needs { std.sys.Clock }`) and its caller hands it over (`provide { ... }`). In a test, hand
  over a clock that stands still or an instrument without sound.
- Numbers don't change their kind by themselves: `x.to_u32()`, and `3u32` where the kind isn't clear.

## WebAssembly

A module has doors, which the outside can call, and a `root` that reaches every door:

```rust
namespace pulse

pub fn beat(step: u32, beats: u32, steps: u32) -> bool { step * beats % steps < beats }

@export("pulse")
pub fn door(step: u32, beats: u32, steps: u32) -> u32 { if beat(step, beats, steps) { 1 } else { 0 } }

@export("pulse_root")
pub fn root() -> u32 { door(0, 1, 1) }
```

```rust
Package {
    name: "pulse"
    version: "0.1.0"
    entry: "pulse.root"
    caps: []
    ffi: Ffi { symbols: ["pulse", "pulse_root"] }
}
```

```sh
heart build-wasm pulse.root -o pulse.raw.wasm
heart seal-wasm pulse.raw.wasm pulse.wasm --max-pages 2
```

`build-wasm` needs a C compiler and `wasm-ld`. `seal-wasm` sets how much memory the module may ever take (64 pages of 64 KB at
most) and refuses one that wants anything from outside.

## Music and proofs

- `heart beat --bpm 96 --scale dorian --pulses 5 --steps 8 --bars 2` writes a beat down as notes, in JSON. Time is counted in
  960 ticks to a quarter note.
- Heart's own beat, scale and mixer, in your program:
  `heart pkg add github:joinhottub/heartlang@heart-music-v0.1.1 --name heart --path heart_workspace/pkg/heart_music`. Then
  `heart.music.beat_tick_note(step, 62u32)` is the note of a step, or 0 for a rest, and `heart map --sig 'heart.music.*'`
  lists the rest.
- Lean can prove what a small function promises, for every input. Mark it with `/// @certified` and say the promise in
  `/// @ensures("bpm < 20 || bpm > 300 -> result == false")` lines; it may use whole numbers, `bool`, `if` and comparisons. Then
  `heart prove FILE.heart --out FILE.rs` and `leanrust prove FILE.rs`. `leanrust check FILE.rs` needs no Lean and names an input
  that breaks the promise. LeanRust: `cargo install --git https://github.com/joinhottub/leanrust leanrust-cli`.

More: https://heart.hottub.tech and https://github.com/joinhottub/heartlang
