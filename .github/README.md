<p align="center">
  <a href="https://heart.hottub.tech"><img src="/assets/brand/heart-pluto.webp" width="100%" alt="Heart. A language for music and small WebAssembly programs. Beside the name stands Pluto, with the bright heart on its face."></a>
  <br>
  <sub>Pluto and its icy heart, seen by the New Horizons spacecraft on July 14, 2015. Photo: <a href="https://www.nasa.gov/image-article/10-years-ago-nasas-new-horizons-captures-plutos-heart/">NASA/Johns Hopkins University Applied Physics Laboratory/Southwest Research Institute/Alex Parker</a></sub>
</p>

<p align="center">
  Open source, by <a href="https://joinhottub.com">Hottub</a>, built on <a href="https://github.com/anomalyco/blood">Blood</a>.
</p>

<p align="center">
  <a href="https://heart.hottub.tech">Website</a> ·
  <a href="https://heart.hottub.tech/playground">Play a beat</a> ·
  <a href="https://heart.hottub.tech/docs">Docs</a> ·
  <a href="https://hottub.dev/communities/heart">Community</a> ·
  <a href="https://x.com/buildinheart">@buildinheart</a>
</p>

> [!WARNING]
> Heart is brand new: 0.1.0, first published on December 31, 2026. Blood, which it is built on, is early pre-alpha and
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

## Try it

With nothing to install, [the playground](https://heart.hottub.tech/playground) plays a beat in your browser.

On a Mac with Apple silicon or on Linux, get Blood and run Heart's tests:

```sh
curl -fsSL https://blood-lang.org/install.sh | sh
export PATH="$HOME/.blood/bin:$PATH"

git clone --depth 1 https://github.com/joinhottub/heartlang
cd heartlang/heart_workspace
blood test --engine vm
```

The answer ends with `passed=2 failed=0` and a few zeros more. Now put a test of your own at the end of
`pkg/heart_music/lib.blood` and run the last line again:

```rust
test "the first step plays a D, the second rests" {
    provide { BeatClock.Fixed, NoteEmit.Mock } {
        assert heart_beat_tick(0u32, 62u32) == 62u32
        assert heart_beat_tick(1u32, 62u32) == 0u32
        assert trigger_heartbeat(3u32, 0u32)
    }
}
```

`trigger_heartbeat` needs a clock and something to play notes on. Here `provide` gives it a clock that stands still and an
instrument that makes no sound, so the test needs neither time nor speakers.

> [!NOTE]
> The Rust parts in `crates/`, and with them the `heart` command, can't be built outside Hottub yet. They use LeanRust and
> other Hottub libraries that aren't public.

## What is where

| Folder | What it is |
| --- | --- |
| [`heart_workspace/pkg/heart_music`](/heart_workspace/pkg/heart_music) | The beat, a scale and the mixer, in Heart |
| [`heart_workspace/pkg/heart_hottub`](/heart_workspace/pkg/heart_hottub) | What a Heart program may ask of Hottub's own apps |
| [`crates/heart-verified`](/crates/heart-verified) | The proved rules, in Rust and Lean |
| [`crates/heart-core`](/crates/heart-core) | Rhythms, scales, chords and written-down beats |
| [`crates/heart-cli`](/crates/heart-cli) | The `heart` command |
| Everything else | Blood, as Anomaly publishes it |

[HEART.md](/HEART.md) has the technical details.

## Take part

Bug reports, ideas and pull requests are welcome. Start with [how to contribute](/.github/CONTRIBUTING.md), or say hello in
[the community](https://hottub.dev/communities/heart). Found a security hole? Write to
[heartlang@hottub.email](mailto:heartlang@hottub.email) instead of opening an issue.

## License

Blood's files are under the [MIT license](/LICENSE), © Anomaly. Heart's own are under MIT or Apache-2.0, whichever you
prefer; [NOTICE](/NOTICE) says which are which. Heart is independent: Anomaly neither runs nor endorses it.
