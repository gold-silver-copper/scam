#![recursion_limit = "2048"]

#[cfg(not(all(
    target_os = "linux",
    target_env = "gnu",
    any(target_arch = "x86_64", target_arch = "aarch64")
)))]
compile_error!("muemacs requires GNU/Linux on x86_64 or aarch64");

use scam::scam;
include!("runtime.scam");
include!("transport.scam");
include!("compiler.scam");
include!("editor.scam");

include!("extensions.scam");
include!("tty.scam");
include!("draw.scam");
include!("vt.scam");
include!("pty.scam");
include!("session.scam");
include!("app.scam");

#[cfg(test)]
include!("tests.scam");
#[cfg(test)]
include!("phase4_tests.scam");
#[cfg(test)]
include!("bench.scam");
