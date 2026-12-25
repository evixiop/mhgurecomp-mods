//! Forge 2.0.0 插件加载参数辅助(`forge_onLoad`), 供全部插件共用。
//!
//! 写入 `params.required_version = forge::REQUIRED_VERSION`(`2.0.0`)并填充
//! `params.name`(最多 63 字节 NUL 结尾 UTF-8, 显示在 Forge 2.0.0 的 `Loaded Plugins` 列表)。
//!
//! 相比 `#[forge::entry]`: 支持插件显示名, 且手写 `forge_onInit` 里用 `let _ = forge::log::init();`
//! 不因日志重复初始化 panic; 相比 `#[forge::plugin]`: 不引入 `forge_nnos*` 全局互斥锁与重入风险。
use core::ffi::c_char;
use core::ptr::write_volatile;

use forge::sys::init::PluginInitParams;

/// 写入 Forge 2.0.0 `PluginInitParams`: 版本声明(`2.0.0`)与插件显示名。
///
/// # Safety
/// `params` 必须是 Forge 加载器传给 `forge_onLoad` 的有效指针。
#[inline(always)]
pub unsafe fn on_load(params: *mut PluginInitParams, name: &str) {
    if params.is_null() {
        return;
    }
    let params = unsafe { &mut *params };
    params.required_version = forge::REQUIRED_VERSION;
    let cap = params.name.len().saturating_sub(1);
    let mut len = if name.len() < cap { name.len() } else { cap };
    while len > 0 && !name.is_char_boundary(len) {
        len -= 1;
    }
    let bytes = name.as_bytes();
    let dst = params.name.as_mut_ptr();
    let mut i = 0;
    while i < len {
        // 逐字节写入, 避免 LLVM 矢量化生成 NEON 指令(兼容未开 CPACR 的离线模拟与纯整数约束)。
        unsafe { write_volatile(dst.add(i), bytes[i] as c_char) };
        i += 1;
    }
    unsafe { write_volatile(dst.add(len), 0) };
}
