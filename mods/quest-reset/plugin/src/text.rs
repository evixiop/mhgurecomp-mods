//! 菜单文字(英文 / 中文两张表)。
//!
//! 中文表只能在压入中文字体之后画(见 `common/forge/menu_font.rs`); 英文表必须是 ASCII, 用 Forge
//! 自带的拉丁字体画。两张表里带 `###` 的标签, `###` 之后的 ImGui ID 相同: 切换语言不影响控件状态。
//! 改了这里的中文要重新运行 `scripts/build_menu_font.py`(测试会检查字体是否覆盖)。
//!
//! 日志仍用 `reset::status_text`(ASCII); 这里的 `status` 只给菜单显示, 英文与它逐条相同。

use core::ffi::CStr;

use crate::reset;

/// 语言下标(也是 INI `language` 的值)。
pub const EN: usize = 0;
pub const ZH: usize = 1;

/// 状态码个数: `reset::IDLE ..= reset::REARMED`。
pub const STATUSES: usize = reset::REARMED as usize + 1;

pub struct Text {
    pub not_ready: &'static str,
    pub enabled: &'static CStr,
    pub chinese: &'static CStr,
    pub restart: &'static CStr,
    pub hub: &'static CStr,
    pub disabled: &'static str,
    pub chords: &'static CStr,
    /// 当前组合键摘要前缀, 后面接按键名(保持 ASCII)或 `none`。
    pub restart_chord: &'static str,
    pub hub_chord: &'static str,
    pub none: &'static str,
    pub custom_chords: &'static CStr,
    pub restart_key: [&'static CStr; 3],
    pub hub_key: [&'static CStr; 3],
    pub reset_chords: &'static CStr,
    pub button_legend: &'static str,
    pub slider_hint: &'static str,
    pub allow_after_clear: &'static CStr,
    pub no_save: &'static CStr,
    pub no_save_unavailable: &'static str,
    pub meal_unavailable: &'static str,
    /// 下标 = `reset::status()`(超出范围按 `IDLE` 显示)。
    pub status: [&'static str; STATUSES],
    pub locked: &'static str,
    pub unlock: &'static CStr,
    /// 重开在途: 第 1 步、第 2 步、第 13 步、其他。
    pub in_flight: [&'static str; 4],
    pub offline: &'static str,
    pub diagnostic: &'static CStr,
    /// 设置改动后自动写盘的提示。
    pub autosave: &'static str,
}

static EN_TEXT: Text = Text {
    not_ready: "Not initialised: check the Forge log.",
    enabled: c"Enabled###quest_reset_enabled",
    chinese: c"Chinese menu###quest_reset_language",
    restart: c"Restart quest (back to departure)###quest_reset_restart",
    hub: c"Return to hub (abandon quest)###quest_reset_hub",
    disabled: "Disabled: chords and buttons ignored, No save off (the game saves normally).",
    chords: c"Controller chords###quest_reset_chords",
    restart_chord: "Restart chord: ",
    hub_chord: "Return-to-hub chord: ",
    none: "none",
    custom_chords: c"Customize hotkeys###quest_reset_custom_chords",
    restart_key: [
        c"Restart key 1 (-1 = none)###quest_reset_restart_key1",
        c"Restart key 2 (-1 = none)###quest_reset_restart_key2",
        c"Restart key 3 (-1 = none)###quest_reset_restart_key3",
    ],
    hub_key: [
        c"Hub key 1 (-1 = none)###quest_reset_hub_key1",
        c"Hub key 2 (-1 = none)###quest_reset_hub_key2",
        c"Hub key 3 (-1 = none)###quest_reset_hub_key3",
    ],
    reset_chords: c"Reset to defaults###quest_reset_reset_chords",
    button_legend: "Keys: 0 A, 1 B, 2 X, 3 Y, 4 L-stick, 5 R-stick, 6 L, 7 R, 8 ZL, 9 ZR, 10 +, 11 -, 12 Left, 13 Up, 14 Right, 15 Down",
    slider_hint: "Sliders: D-pad / arrow keys step by 1; hold the confirm button (or Enter, Ctrl+click) to type a number.",
    allow_after_clear: c"Allow reset after quest clear (before results; discards clear)###quest_reset_after_clear",
    no_save: c"No save (nothing is written to the save file)###quest_reset_no_save",
    no_save_unavailable: "No save: unavailable (CommitSaveData thunk already patched).",
    meal_unavailable: "Meal keep: unavailable (meal hooks already patched by a cheat).",
    status: [
        "Idle.",
        "Restarting: quest abandoned, meal kept. Keep playing.",
        "Restarting (meal hooks unavailable: meal will be cleared).",
        "Restart finished: the quest started again.",
        "Abandoned: returning to the hub / village.",
        "Refused: not in a quest.",
        "Refused: quest is not running (starting, ending or results).",
        "Refused: a restart is already in flight.",
        "Restart timed out; meal hooks restored. Locked until a new quest.",
        "Refused: locked since the last abandon; unlocks when a new quest starts.",
        "Unlocked: a new quest session was seen.",
    ],
    locked: "Locked after abandon: unlocks when a new quest starts.",
    unlock: c"Unlock (only while in a running quest)###quest_reset_unlock",
    in_flight: [
        "In flight: waiting for the abandon timer (step 1).",
        "In flight: waiting for the departure to go idle (step 2).",
        "In flight: quest re-issued, waiting for it to start (step 13).",
        "In flight.",
    ],
    offline: "Offline single-player only.",
    diagnostic: c"Diagnostic log###quest_reset_diagnostic",
    autosave: "Changes are saved automatically.",
};

static ZH_TEXT: Text = Text {
    not_ready: "未初始化：请查看 Forge 日志。",
    enabled: c"启用###quest_reset_enabled",
    chinese: c"中文菜单###quest_reset_language",
    restart: c"重开任务（回到出发前）###quest_reset_restart",
    hub: c"回集会所（放弃任务）###quest_reset_hub",
    disabled: "已停用：组合键和按钮不响应，不存档已关闭（游戏正常存档）。",
    chords: c"手柄组合键###quest_reset_chords",
    restart_chord: "重开组合键：",
    hub_chord: "回集会所组合键：",
    none: "无",
    custom_chords: c"自定义触发键###quest_reset_custom_chords",
    restart_key: [
        c"重开按键 1 (-1 = 不用)###quest_reset_restart_key1",
        c"重开按键 2 (-1 = 不用)###quest_reset_restart_key2",
        c"重开按键 3 (-1 = 不用)###quest_reset_restart_key3",
    ],
    hub_key: [
        c"回集会所按键 1 (-1 = 不用)###quest_reset_hub_key1",
        c"回集会所按键 2 (-1 = 不用)###quest_reset_hub_key2",
        c"回集会所按键 3 (-1 = 不用)###quest_reset_hub_key3",
    ],
    reset_chords: c"恢复默认触发键###quest_reset_reset_chords",
    button_legend: "按键号：0 A, 1 B, 2 X, 3 Y, 4 L-stick, 5 R-stick, 6 L, 7 R, 8 ZL, 9 ZR, 10 +, 11 -, 12 Left, 13 Up, 14 Right, 15 Down",
    slider_hint: "滑动条：十字键 / 方向键每次 ±1；长按确认键（或 Enter、Ctrl+点击）可直接输入数字。",
    allow_after_clear: c"允许任务完成后重置（结算前，放弃完成与奖励）###quest_reset_after_clear",
    no_save: c"不存档（不写入存档文件）###quest_reset_no_save",
    no_save_unavailable: "不存档：不可用（CommitSaveData 跳板已被改过）。",
    meal_unavailable: "保留猫饭：不可用（猫饭钩子已被金手指改过）。",
    status: [
        "空闲。",
        "正在重开：任务已放弃，猫饭保留。继续玩即可。",
        "正在重开（猫饭钩子不可用：猫饭会被清空）。",
        "重开完成：任务已重新开始。",
        "已放弃：正在返回集会所 / 村。",
        "已拒绝：不在任务中。",
        "已拒绝：任务不在进行中（开始中、结束中或结算画面）。",
        "已拒绝：已有一次重开正在进行。",
        "重开超时；猫饭钩子已还原。开始新任务前保持上锁。",
        "已拒绝：上次放弃后已上锁；开始新任务时解锁。",
        "已解锁：检测到新的任务会话。",
    ],
    locked: "放弃后已上锁：开始新任务时解锁。",
    unlock: c"解锁（仅在任务进行中使用）###quest_reset_unlock",
    in_flight: [
        "进行中：等待放弃计时（第 1 步）。",
        "进行中：等待出发流程空闲（第 2 步）。",
        "进行中：任务已重新发出，等待开始（第 13 步）。",
        "进行中。",
    ],
    offline: "仅限离线单人游戏。",
    diagnostic: c"诊断日志###quest_reset_diagnostic",
    autosave: "改动会自动保存。",
};

/// 下标 = 语言。
pub static TEXTS: [&Text; 2] = [&EN_TEXT, &ZH_TEXT];
