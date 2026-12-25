//! 招式名用哪种语言。
//!
//! "跟随游戏"时问一次 nnSdk 的 `nn::oe::GetDesiredLanguage`: 它是 main 的导入函数, 运行时地址在
//! main 的 GOT 槽 `main+0x183822C` 里。返回值是 8 字节的语言码(`"zh-Hans"`、`"en-US"`…),
//! 按 AAPCS 经 `r0` 指向的缓冲区返回。游戏运行期间结果不变, 只取一次。

use crate::game;
use crate::mem;
use crate::Owned;

/// 菜单 / 配置里的选择。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    /// 跟随游戏语言。
    Auto = 0,
    English = 1,
    Chinese = 2,
}

impl Choice {
    pub fn from_index(index: i32) -> Self {
        match index {
            1 => Choice::English,
            2 => Choice::Chinese,
            _ => Choice::Auto,
        }
    }

    pub fn from_text(text: &str) -> Option<Self> {
        match text {
            "auto" => Some(Choice::Auto),
            "en" => Some(Choice::English),
            "zh" => Some(Choice::Chinese),
            _ => None,
        }
    }

    pub fn as_text(self) -> &'static str {
        match self {
            Choice::Auto => "auto",
            Choice::English => "en",
            Choice::Chinese => "zh",
        }
    }
}

/// 游戏语言的检测结果。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Detected {
    /// 还没检测(第一帧之前)。
    Pending,
    Chinese,
    /// 游戏语言不是中文: 招式名用英文。
    Other,
    /// 取不到(GOT 槽没解析, 或返回值不像语言码): 按英文处理。
    Unknown,
}

struct State {
    detected: Detected,
    /// 语言码(诊断和菜单用)。
    code: [u8; 8],
}

/// 只在绘制线程上读写。
static STATE: Owned<State> = Owned::new(State { detected: Detected::Pending, code: [0; 8] });

pub fn detected() -> Detected {
    unsafe { (*STATE.get()).detected }
}

/// 检测到的语言码, 例如 `"zh-Hans"`; 没取到时为空串。
pub fn code() -> &'static str {
    let code = unsafe { &(*STATE.get()).code };
    let len = code.iter().position(|&byte| byte == 0).unwrap_or(code.len());
    core::str::from_utf8(code.get(..len).unwrap_or(&[])).unwrap_or("")
}

/// 按当前选择决定是否显示中文名。
pub fn chinese(choice: Choice) -> bool {
    match choice {
        Choice::English => false,
        Choice::Chinese => true,
        Choice::Auto => detected() == Detected::Chinese,
    }
}

/// 检测游戏语言。只在第一帧调用一次。
pub fn detect(text: u32) -> Detected {
    let state = unsafe { &mut *STATE.get() };
    state.detected = match desired_language(text) {
        Some(code) => {
            state.code = code;
            if code.starts_with(b"zh") { Detected::Chinese } else { Detected::Other }
        }
        None => Detected::Unknown,
    };
    state.detected
}

fn desired_language(text: u32) -> Option<[u8; 8]> {
    let entry = mem::read32(text.wrapping_add(game::DESIRED_LANGUAGE_GOT))?;
    // 槽里的地址还在 main 自己的范围里: 导入没有解析(指向 PLT 桩), 不能当成 SDK 函数调用。
    if entry.wrapping_sub(text) < game::MAIN_SPAN || !mem::executable(entry & !1) {
        return None;
    }
    // 语言码只有 8 字节; 多给一倍, 万一签名和预期不同也不会写穿。
    let mut out = [0u8; 16];
    // SAFETY: 目标是已映射的可执行代码, 且就是 main 自己会调用的那个导入。bit0 是 Thumb 标志, 交给 blx。
    let function: unsafe extern "C" fn(*mut u8) = unsafe { core::mem::transmute(entry as usize) };
    unsafe { function(out.as_mut_ptr()) };
    // 合法的语言码以两个小写字母开头, 8 字节内以 NUL 结束。
    if !(out[0].is_ascii_lowercase() && out[1].is_ascii_lowercase()) || out[7] != 0 {
        return None;
    }
    let mut code = [0u8; 8];
    code.copy_from_slice(&out[..8]);
    Some(code)
}
