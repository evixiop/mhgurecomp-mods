//! 增量训练任务 `0030109` 的注册、解锁与资源路由。
//!
//! 1. `inject_quest_group`: 在 `rQuestGroup::load` 返回后, 查找原版猎人训练末项 `0030107`,
//!    复制其分类/标志字节并在末尾追加 `0030109`(下标 1509 < 存档 2048 位上限, 不偏移任何已有任务位)。
//! 2. `matches_*`: 在 `sResource::get` 中识别 `arc/enemy/em062_00`(仅在 0030109 重定向到
//!    `arc/forge/arena_toadversary`)、`*quest/vq`(同步伴随加载 `arc/forge/toadversary_vq`),
//!    以及直接查询 `questData_0030109` 时的兜底加载。

use crate::game::{self, QUEST_GROUP_ARR_OFF, QUEST_GROUP_COUNT_OFF, QUEST_GROUP_ENTRY_SIZE, TRAINING_QUEST_ID};
use crate::mem;

/// 原版猎人训练最后一项(`0030107`), 用于定位主 `rQuestGroup` 并复制其条目附加标志字节。
const TEMPLATE_TRAINING_QUEST_ID: u32 = 30107;
/// 存档任务位图大小 0x100 字节 = 2048 位, 追加后必须严格小于该上限。
const MAX_QUEST_GROUP_ENTRIES: u32 = 2040;

/// 在主 `rQuestGroup` 加载完成后追加 `0030109`; 已存在或非主列表时静默跳过。
pub fn inject_quest_group(base: u32, group: u32) -> bool {
    if group == 0 || !mem::mapped_integer(group, QUEST_GROUP_ARR_OFF + 4, true) {
        return false;
    }
    let Some(count) = game::read_u32(group + QUEST_GROUP_COUNT_OFF) else {
        return false;
    };
    let Some(old_arr) = game::read_u32(group + QUEST_GROUP_ARR_OFF) else {
        return false;
    };
    if count == 0 || count >= MAX_QUEST_GROUP_ENTRIES || old_arr < 8 {
        return false;
    }
    let Some(old_bytes) = count.checked_mul(QUEST_GROUP_ENTRY_SIZE) else {
        return false;
    };
    let old_raw = old_arr - 8;
    if !mem::mapped_integer(old_raw, old_bytes + 8, true) {
        return false;
    }

    // 扫描确认: (a) 尚未存在 30109; (b) 确实是包含 30107 的主 rQuestGroup。
    let mut template_flags: Option<[u8; 3]> = None;
    for i in 0..count {
        let entry = old_arr + i * QUEST_GROUP_ENTRY_SIZE;
        let qid = game::read_u32(entry + 4).unwrap_or(0);
        if qid == TRAINING_QUEST_ID {
            return false;
        }
        if qid == TEMPLATE_TRAINING_QUEST_ID {
            let b8 = game::read_u8(entry + 8).unwrap_or(0);
            let b9 = game::read_u8(entry + 9).unwrap_or(0);
            let b10 = game::read_u8(entry + 10).unwrap_or(0);
            template_flags = Some([b8, b9, b10]);
        }
    }
    let Some(flags) = template_flags else {
        return false;
    };

    let new_count = count + 1;
    let Some(alloc_size) = new_count
        .checked_mul(QUEST_GROUP_ENTRY_SIZE)
        .and_then(|n| n.checked_add(8))
    else {
        return false;
    };
    let new_raw = unsafe { game::call_quest_group_alloc(base, alloc_size, 0x10) };
    if new_raw == 0 || !mem::mapped_integer(new_raw, alloc_size, true) {
        return false;
    }

    // 写入与 rQuestGroup::load (0x39BBFC..0x39BC08) 相同的 8 字节数组头: [elem_size=12, count=new_count]
    let _ = game::write_u32(new_raw, QUEST_GROUP_ENTRY_SIZE);
    let _ = game::write_u32(new_raw + 4, new_count);
    let new_arr = new_raw + 8;

    // 逐元素构造并复制旧条目的数据段(+4..+12)
    for i in 0..new_count {
        unsafe { game::call_quest_group_ctor(base, new_arr + i * QUEST_GROUP_ENTRY_SIZE) };
    }
    for i in 0..count {
        let src = old_arr + i * QUEST_GROUP_ENTRY_SIZE;
        let dst = new_arr + i * QUEST_GROUP_ENTRY_SIZE;
        if let Some(w1) = game::read_u32(src + 4) {
            let _ = game::write_u32(dst + 4, w1);
        }
        if let Some(w2) = game::read_u32(src + 8) {
            let _ = game::write_u32(dst + 8, w2);
        }
    }

    // 末尾填入 0030109 + 从 0030107 复制的 3 个标志字节
    let added = new_arr + count * QUEST_GROUP_ENTRY_SIZE;
    let _ = game::write_u32(added + 4, TRAINING_QUEST_ID);
    let _ = game::write_u8(added + 8, flags[0]);
    let _ = game::write_u8(added + 9, flags[1]);
    let _ = game::write_u8(added + 10, flags[2]);
    let _ = game::write_u8(added + 11, 0);

    // 切换指针与计数后, 按原版顺序析构并释放旧数组
    let _ = game::write_u32(group + QUEST_GROUP_ARR_OFF, new_arr);
    let _ = game::write_u32(group + QUEST_GROUP_COUNT_OFF, new_count);
    for i in (0..count).rev() {
        unsafe { game::call_quest_group_dtor(base, old_arr + i * QUEST_GROUP_ENTRY_SIZE) };
    }
    unsafe { game::call_quest_group_free(base, old_raw) };
    true
}

/// 将 ASCII 字节归一化为小写, 并将 `/` 统一为 `\`, 便于忽略路径分隔符与大小写差异。
#[inline]
fn norm_path_byte(b: u8) -> u8 {
    match b {
        b'/' => b'\\',
        b'A'..=b'Z' => b + 32,
        other => other,
    }
}

/// 判断 `path` 去掉前导斜杠后是否精确等于目标小写反斜杠路径。
pub fn path_eq(path: &[u8], expected: &[u8]) -> bool {
    let mut start = 0;
    while start < path.len() && (path[start] == b'/' || path[start] == b'\\') {
        start += 1;
    }
    let slice = &path[start..];
    if slice.len() != expected.len() {
        return false;
    }
    slice.iter().zip(expected.iter()).all(|(&a, &b)| norm_path_byte(a) == b)
}

/// 判断 `path` 是否以给定小写反斜杠后缀结尾(匹配 `loc\arc\quest\vq`、`arc\quest\vq`、`quest\vq` 等)。
pub fn path_ends_with(path: &[u8], suffix: &[u8]) -> bool {
    if path.len() < suffix.len() {
        return false;
    }
    let offset = path.len() - suffix.len();
    // 若前面还有字符, 必须是路径分隔符, 避免误匹配 `fooquest\vq`
    if offset > 0 && path[offset - 1] != b'\\' && path[offset - 1] != b'/' {
        return false;
    }
    path[offset..]
        .iter()
        .zip(suffix.iter())
        .all(|(&a, &b)| norm_path_byte(a) == b)
}

/// 判断 `path` 是否包含给定小写子串(用于识别 `questdata_0030109` 及其 7 语 GMD 查询)。
pub fn path_contains(path: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || path.len() < needle.len() {
        return false;
    }
    path.windows(needle.len())
        .any(|win| win.iter().zip(needle.iter()).all(|(&a, &b)| norm_path_byte(a) == b))
}

/// 匹配 Volvidon 怪物归档路径(`arc\enemy\em062_00`)。
pub fn is_em062_archive(path: &[u8]) -> bool {
    path_eq(path, b"arc\\enemy\\em062_00")
}

/// 匹配村任务列表归档(`loc\arc\quest\vq` / `arc\quest\vq` / `quest\vq`)。
pub fn is_vq_archive(path: &[u8]) -> bool {
    path_ends_with(path, b"quest\\vq")
}

/// 匹配 `questData_0030109` 及其多语言 GMD(`questData_0030109_*`)资源请求。
pub fn is_training_quest_data(path: &[u8]) -> bool {
    path_contains(path, b"questdata_0030109")
}
