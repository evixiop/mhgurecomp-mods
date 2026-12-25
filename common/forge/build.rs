//! MHGU Forge 插件公共构建脚本。
//!
//! 各插件在 Cargo.toml 的 `[package]` 里写 `build = "../../../common/forge/build.rs"` 引用本文件。
//! 链接脚本用 `include_str!` 编进构建脚本, 运行时写到 OUT_DIR 再交给链接器:
//! 插件目录搬动或换层级都不会留下失效的绝对路径, 修改 switch32.ld 也会自动触发重链接。

use std::path::PathBuf;
use std::{env, fs};

const LINKER_SCRIPT: &str = include_str!("switch32.ld");

fn main() {
    let script = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("switch32.ld");
    fs::write(&script, LINKER_SCRIPT).unwrap();

    // gcc 驱动需要 -Wl, 前缀转发给链接器; 直接调用 ld.lld 时不需要。
    let flags = env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default();
    let wl = if flags.contains("ld.lld") { "" } else { "-Wl," };
    println!("cargo:rustc-link-arg=-T{}", script.display());
    println!("cargo:rustc-link-arg={wl}--build-id=sha1");
    // 构建脚本自身(含内嵌的链接脚本)变化时 cargo 会重跑; 其余只看链接器参数。
    println!("cargo:rerun-if-env-changed=CARGO_ENCODED_RUSTFLAGS");
}
