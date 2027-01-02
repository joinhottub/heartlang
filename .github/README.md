<p align="center">
  <a href="https://heart.hottub.tech"><img src="/assets/brand/heart-pluto.webp" width="100%" alt="Heart. A language for music and small WebAssembly programs. Beside the name stands Pluto, with the bright heart on its face."></a>
  <br>
  <sub>Pluto and its icy heart, seen by the New Horizons spacecraft on July 14, 2015. Photo: <a href="https://www.nasa.gov/image-article/10-years-ago-nasas-new-horizons-captures-plutos-heart/">NASA/Johns Hopkins University Applied Physics Laboratory/Southwest Research Institute/Alex Parker</a></sub>
</p>

<p align="center">
  Open source, by <a href="https://joinhottub.com">Hottub</a>, built on <a href="https://github.com/anomalyco/blood">Blood</a>.
</p>

<p align="center">
  <a href="#get-heart"><b>Get Heart</b></a> ·
  <a href="https://heart.hottub.tech">Website</a> ·
  <a href="https://heart.hottub.tech/playground">Play a beat</a> ·
  <a href="https://heart.hottub.tech/docs">Docs</a> ·
  <a href="https://hottub.dev/communities/heart">Community</a> ·
  <a href="https://x.com/buildinheart">@buildinheart</a>
</p>

> [!WARNING]
> Heart is brand new: version 0.1, first published on December 31, 2026. Blood, which it is built on, is early pre-alpha and
> changes every few days. Play with it, but don't build on it yet.

Heart is a fork of [Blood](https://github.com/anomalyco/blood), a programming language by Anomaly. The language, its
compiler and its libraries are Blood's, unchanged, and [Blood's own README](/README.md) is still here. Hottub adds:

- **Music that keeps time.** Time is counted in whole ticks, 960 to a quarter note, so a rhythm falls on the same tick on
  every machine.
- **Programs that can't reach out.** Heart's packages get no files, no network and no clock of their own (`caps: []`).
  A function names what it needs, and whoever calls it hands it over.
- **Proved limits.** A tempo stays between 20 and 300 beats a minute, no note is louder than full scale, and the mixer
  never touches a track that isn't there. Small rules like these are proved with Lean 4, and
  [the certificate](/crates/heart-verified/CERTIFICATE.txt) lists each one. The language and its compiler are not proved.
- **A `heart` command** that writes a beat down as notes, checks and seals WebAssembly modules, and turns marked functions
  into Rust so that they can be proved.

## Get Heart

On a Mac with Apple silicon, or on Linux with an x86-64 or ARM processor. On Windows, inside WSL:

```sh
curl -fsSL https://github.com/joinhottub/heartlang/releases/latest/download/heart-$(uname -sm | tr ' ' -).tar.gz | tar -xzC ~ && ~/.heart/bin/heart setup
```

It asks nothing and needs no administrator. Heart goes into `~/.heart`, fetches the Blood compiler it was tried with (about 135
MB, from Blood's own release), checks its fingerprint, adds one line to the file your shell reads at its start, and gives
`.heart` files their icon.

Or with [Homebrew](https://brew.sh), which brings the compiler along and keeps both up to date:

```sh
brew install joinhottub/tap/heart
```

`heart setup` then gives `.heart` files their icon.

Then open a new terminal (in the one you have, after the first way, write `~/.heart/bin/heart` for `heart`):

```sh
heart new hello
cd hello
heart test
heart run
```

`heart test` ends with `ok: 2 tests passed`, and `heart run` prints `x..x..x.`, a rhythm called tresillo. Change the 3 and the
8 in `src/hello.heart` and run it again. For a quick try one file is enough: `heart test rhythm.heart` and `heart run rhythm.heart`
need no project.

`heart help` lists every command. `heart doctor` says what is here and what is missing, `heart update` fetches a newer Heart,
and `heart remove --yes` takes it all away. Tests need nothing else; `heart run` and `heart build` need a C compiler, which a
Mac gets with `xcode-select --install`.

Nothing to install: [the playground](https://heart.hottub.tech/playground) plays a beat in your browser.

### With a coding agent

Paste this:

> Install the Heart language with the line under "Get Heart" on https://github.com/joinhottub/heartlang, then read what
> `heart skill` prints, and write me a small program with a rhythm in it.

What an agent needs to know is in [one file](/skills/heart/SKILL.md), and `heart skill` prints it together with the guide to
the language. Nothing asks a question, `heart doctor --json` answers in JSON, and once Heart is installed it also works where
an agent may write only inside the project.

## What it looks like

```rust
namespace hello

/// Is there a beat on this step? The beats are spread over the steps as evenly as they go.
pub fn pulse(step: u32, beats: u32, steps: u32) -> bool {
    step * beats % steps < beats
}

test "three beats in eight steps make the tresillo" {
    assert drawn(3, 8) == "x..x..x."
}
```

The whole program is what `heart new` writes: [the program](/crates/heart-cli/start/src/hello.heart),
[its tests](/crates/heart-cli/start/src/hello_tests.heart) and [what it may reach](/crates/heart-cli/start/package.heart).

### Heart's music in your own program

```sh
heart pkg add github:joinhottub/heartlang@heart-music-v0.1.1 --name heart --path heart_workspace/pkg/heart_music
```

That brings in the clock, the beat, a scale and the mixer: `heart.music.BeatClock`, `heart.music.beat_tick_note` and the rest of
[one file](/heart_workspace/pkg/heart_music/lib.blood). They ask for nothing, so there is nothing to approve.

### A rule that is proved

Say what a function promises, and [LeanRust](https://github.com/joinhottub/leanrust) lets Lean prove it for every input there is:

```rust
/// @certified
/// @ensures("bpm < 20 || bpm > 300 -> result == false")
/// @ensures("bpm >= 20 && bpm <= 300 -> result == true")
pub fn admit_bpm(bpm: u32) -> bool {
    bpm >= 20u32 && bpm <= 300u32
}
```

```sh
heart prove src/limits.heart --out limits.rs
leanrust prove limits.rs
```

> [!NOTE]
> The `heart` command is Rust, in `crates/`. It can't be built outside Hottub yet, because it uses Hottub libraries that
> aren't public. Each [release](https://github.com/joinhottub/heartlang/releases) has it ready to run.

## What is where

| Folder | What it is |
| --- | --- |
| [`heart_workspace/pkg/heart_music`](/heart_workspace/pkg/heart_music) | The beat, a scale and the mixer, in Heart. The package is called `heart` |
| [`heart_workspace/pkg/heart_audio`](/heart_workspace/pkg/heart_audio) | A beat written out as text, and rules for a player and a mixer |
| [`heart_workspace/pkg/heart_harmonic`](/heart_workspace/pkg/heart_harmonic) | Rules and small text tools for [Harmonic](https://harmonicbrowser.com), Hottub's web browser |
| [`heart_workspace/pkg/heart_http`](/heart_workspace/pkg/heart_http) | Reads a web request and writes the answer |
| [`heart_workspace/pkg/heart_hottub_tech`](/heart_workspace/pkg/heart_hottub_tech) | Pages of [hottub.tech](https://hottub.tech), Hottub's search engine, tried out in Heart |
| [`heart_workspace/cartridges`](/heart_workspace/cartridges) | Six small programs for Harmonic: a beat, a word count, the reading time, links without trackers and more. `heart_beat` is the beat and the mixer as a WebAssembly module |
| [`heart_workspace/pkg/heart_hottub`](/heart_workspace/pkg/heart_hottub) | What a Heart program may ask of Hottub's own apps |
| [`crates/heart-verified`](/crates/heart-verified) | The proved rules, in Rust and Lean. Those [for sound](/crates/heart-audio-verified), [for the browser](/crates/heart-harmonic-verified) and [for the search pages](/crates/heart-tech-verified) lie beside it |
| [`crates/heart-core`](/crates/heart-core) | Rhythms, scales, chords and written-down beats |
| [`crates/heart-cli`](/crates/heart-cli) | The `heart` command |
| [`skills/heart`](/skills/heart) | The guide for coding agents |
| Everything else | Blood, as Anomaly publishes it |

[HEART.md](/HEART.md) has the technical details.

## Take part

Bug reports, ideas and pull requests are welcome. Start with [how to contribute](/.github/CONTRIBUTING.md), or say hello in
[the community](https://hottub.dev/communities/heart). Found a security hole? Write to
[heartlang@hottub.email](mailto:heartlang@hottub.email) instead of opening an issue.

## License

Blood's files are under the [MIT license](/LICENSE), © Anomaly. Heart's own are under MIT or Apache-2.0, whichever you
prefer; [NOTICE](/NOTICE) says which are which. Heart is independent: Anomaly neither runs nor endorses it.
