//! Forge 菜单的整数滑动条, 供多个插件共用。插件在 `src/lib.rs` 里这样引用(不复制):
//!
//! ```ignore
//! #[path = "../../../../common/forge/slider.rs"]
//! mod slider;
//!
//! slider::int(t.label, &mut value, min, max);
//! ```
//!
//! 加载器里的 ImGui(1.92.8)用十字键 / 方向键微调 `SliderInt` 时, 范围超过 100 的滑动条每按一次
//! 走范围的 1%(0..255 一次 2~3), L1/R1 还会再乘 / 除 10。[`int`] 在 ImGui 算完之后把这一帧的
//! 微调改成每按一次 ±1(按住照常连发); 鼠标拖动和文字输入不受影响。
//!
//! 长按确认键(ImGui 帮助里的 "Hold: activate with text input")、键盘 Enter 或 Ctrl+鼠标点击会把
//! 滑动条变成文字输入框, 可以直接输入数字; 各插件菜单里的提示行说的就是这个。
//!
//! 只在 ImGui 线程(菜单回调)里调用。
#![allow(dead_code)]

use core::ffi::CStr;

use forge::imgui;
use forge::sys::imgui::{
    ImGuiAxis, ImGuiSliderFlags, igGetItemID, igGetNavTweakPressedAmount, igMarkItemEdited, igTempInputIsActive,
};

/// 默认格式和标志的整数滑动条, 十字键 / 方向键每按一次 ±1。返回值同 `SliderInt`: 这一帧改了值。
pub fn int(label: &CStr, value: &mut i32, min: i32, max: i32) -> bool {
    let before = *value;
    let changed = imgui::slider_int(label, value, min, max, ImGuiSliderFlags::None);
    // 只改用按键微调的那一帧: 控件激活中、不在文字输入、这一帧按了左 / 右。
    if !imgui::is_item_active() {
        return changed;
    }
    let id = unsafe { igGetItemID() };
    if unsafe { igTempInputIsActive(id) } {
        return changed;
    }
    let amount = unsafe { igGetNavTweakPressedAmount(ImGuiAxis::X) };
    if amount == 0.0 {
        return changed;
    }
    let (low, high) = if min <= max { (min, max) } else { (max, min) };
    let step = if amount > 0.0 { 1 } else { -1 };
    let target = before.clamp(low, high).saturating_add(step).clamp(low, high);
    *value = target;
    if target == before {
        return false;
    }
    // ImGui 自己已经改过值时这里是重复标记, 无害; 保证 IsItemDeactivatedAfterEdit 照常成立。
    unsafe { igMarkItemEdited(id) };
    true
}
