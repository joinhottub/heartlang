// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright 2026 Hottub, Inc.

//! Whoever reads only the beginning, as in `heart setup | head -1`, must not stop Heart halfway.

use std::process::{Command, Stdio};

#[test]
fn nobody_has_to_read_to_the_end() {
    for words in [&["help"][..], &["version"], &["doctor", "--json"], &["skill"]] {
        let mut heart = Command::new(env!("CARGO_BIN_EXE_heart")).args(words).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        drop(heart.stdout.take());
        let done = heart.wait_with_output().unwrap();
        let said = String::from_utf8_lossy(&done.stderr);
        assert!(done.status.code().is_some() && !said.contains("panicked"), "heart {words:?}: {} {said}", done.status);
    }
}
