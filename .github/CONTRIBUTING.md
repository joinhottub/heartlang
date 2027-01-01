# Contributing to Heart

Bug reports, music, examples, proofs and corrections are all welcome, small ones too.

## Is it Heart or Blood?

Heart's own files are `heart_workspace/`, `crates/`, `assets/brand/` and everything named `HEART`. The rest is
[Blood](https://github.com/anomalyco/blood), and we leave it as it is, so that its updates keep coming in.

A fault in the language, the compiler or Blood's libraries belongs in
[Blood's issues](https://github.com/anomalyco/blood/issues). They take no outside pull requests; please read
[their rules](/CONTRIBUTING.md) first.

## Before you open a pull request

[Get Heart](/.github/README.md#get-heart), then run its tests:

```sh
cd heart_workspace
heart test
```

The Rust parts in `crates/` can't be built outside Hottub yet, because they use libraries that aren't public. You can still
change them: say in the pull request that you couldn't run their tests, and we will.

[HEART_CONTRIBUTING.md](/HEART_CONTRIBUTING.md) has the technical rules for code and proofs.

## Security

Write to [heartlang@hottub.email](mailto:heartlang@hottub.email) instead of opening an issue.

## License

What you send in is licensed like the rest of Heart: MIT or Apache-2.0, whichever its users prefer. There is no contract to
sign.
