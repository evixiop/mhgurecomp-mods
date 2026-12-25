//! Native hooks, installed only through Forge's whole-function hook API.
//!
//! MHGU Recomp runs `main` as recompiled host code. There a 4-byte patch inside a function is
//! ignored ("code patch ... cannot apply to recompiled code"), and an entry patch that branches
//! into padding makes the port look for a function at the branch target ("FATAL: no function at
//! ...", which is how the old `B`-to-veneer constructor patch crashed on quest load). A hook made
//! by `forge_hook_create` replaces a whole function on both the console and the port, so every
//! hook here sits on a function entry and calls the native function through the `original`
//! pointer Forge returns.
//!
//! All detours and the helpers they call are integer-only (`tests/test_forge_plugin.py` scans the
//! ELF for VFP/NEON instructions and replays all 32 D registers), so even `FN_EN_SPEED`
//! (`main+0xB0870`, which takes its `f32` speed argument in `s0`) forwards unlatched monsters with
//! `s0` untouched while blocking latched monsters purely via integer `0x00000000` (`0.0f`) writes.
//!
//! `forge_hook_create` returns its `Hook` record through an sret pointer, and the record's size
//! depends on the loader: 64 bytes in mhgu-forge-sys 1.4.1, 24 bytes in Forge 2.0.0. As in
//! custom-damage-text, the sret pointer is an explicit argument and each record gets
//! [`RECORD_BYTES`] of static storage, so neither layout can write out of bounds.

use core::ffi::c_void;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

use crate::{mem, state};

/// The six `BLX r1` object-update callbacks inside the three dispatchers. Read-only evidence:
/// the plugin no longer patches them.
#[allow(dead_code)]
pub const UPDATE_SITES: [u32; 6] = [0xC0777C, 0xC07980, 0xC07990, 0xC079B0, 0xC07AA0, 0xC07AC0];
/// Object-update dispatchers (vtable slots `main+0x1796870/74/78`) that contain [`UPDATE_SITES`].
pub const DISPATCHERS: [u32; 3] = [0xC07640, 0xC078A4, 0xC079C4];
pub const TRANSFORM_SITE: u32 = 0x6F5A4;
pub const CONSTRUCTOR_SITE: u32 = 0x6D8C4;
/// `uEnemy` motion-speed setter (`FN_EN_SPEED(actor, speed s0)`): writes `info+0x398`, `actor+0x50C`
/// and `actor+0x64C`. Blocked for latched monsters so species actions cannot restore speed to 1.0.
pub const SPEED_SITE: u32 = 0xB0870;
/// `uEnemy` AI interpreter + current action update (`(actor, hit_flag) -> u32`), called right after
/// damage/HP/part-break settlement (`main+0xA5900 -> 0x97DDC`). Skipped (returning `1`) for live
/// latched monsters so AI, timers, attacks, projectiles and turns stop while hits still register.
pub const AI_ACT_SITE: u32 = 0xA59FC;
/// `uEnemy` velocity application and local/world matrix + collider rebuild (`vt+0x4C` / `vt+0x50`).
/// Clamped on entry so in-frame position/rotation/velocity stay locked before hitboxes rebuild.
pub const APPLY_POS_SITE: u32 = 0xA8138;
/// `uEnemy` head/neck look-at update (called from `main+0xA8138` at `0xA81C4`). Skipped for latched
/// monsters so even the head/neck will not track the hunter.
pub const LOOKAT_SITE: u32 = 0xA8724;
/// Hooked entries, in installation order.
pub const ENTRIES: [u32; 9] = [
    DISPATCHERS[0],
    DISPATCHERS[1],
    DISPATCHERS[2],
    TRANSFORM_SITE,
    CONSTRUCTOR_SITE,
    SPEED_SITE,
    AI_ACT_SITE,
    APPLY_POS_SITE,
    LOOKAT_SITE,
];
/// Read-only instructions of the original cheat, kept as a version/conflict check.
pub const ORIGINAL_GUARDS: [u32; 4] = [0x5CEC8, 0x951178, 0x957490, 0x539BA0];

pub const EVIDENCE: [(u32, u32); 72] = [
    (0x5CEC8, 0xE590001C),
    (0x951178, 0x159454A4),
    (0x957490, 0xE59944A4),
    (0x539BA0, 0xE3A01001),
    (0xC0777C, 0xE12FFF31),
    (0xC07980, 0xE12FFF31),
    (0xC07990, 0xE12FFF31),
    (0xC079B0, 0xE12FFF31),
    (0xC07AA0, 0xE12FFF31),
    (0xC07AC0, 0xE12FFF31),
    (0xC07640, 0xE92D4FF0),
    (0xC07644, 0xE24DD004),
    (0xC078A4, 0xE92D47F0),
    (0xC078A8, 0xE1A04000),
    (0xC079C4, 0xE92D47F0),
    (0xC079C8, 0xE1A04000),
    (0x954640, 0xE92D4FF0),
    (0x6D8C4, 0xE92D4FF0),
    (0x6D8C8, 0xE24DD004),
    (0x6F5A4, 0xE92D4830),
    (0x6F5A8, 0xE1A04000),
    (0xC2814, 0xE5912040),
    (0xC2818, 0xE7802003),
    (0xC2864, 0xE5821040),
    (0x71AF4, 0xE5840040),
    (0x8A83EC, 0xE580107C),
    (0x8A8420, 0xE580108C),
    (0x8A8430, 0xE580109C),
    (0x8A8438, 0xE88C000E),
    (0x8A8540, 0xE58430E0),
    (0x8A8548, 0xE58430E4),
    (0x8A8550, 0xE58430E8),
    (0x895950, 0xE59520E0),
    (0x895970, 0xE59520E4),
    (0x895990, 0xE59520E8),
    (0x89697C, 0xE59500BC),
    (0x89699C, 0xE59500CC),
    (0x8969BC, 0xE59500DC),
    (0x8969E8, 0xEBE6722F),
    (0xACDF0, 0xE3A01002),
    (0xACDF4, 0xEB22A9A1),
    (0xC07778, 0xE1A00005),
    (0xC0797C, 0xE1A00004),
    // Motion speed setter `main+0xB0870` (info+0x398, actor+0x50C, actor+0x64C) and delta `0x13B8`.
    (0xB0870, 0xE92D4070),
    (0xB0874, 0xED2D8B02),
    (0xB0890, 0xED800AE6),
    (0xB0904, 0xEB1225FB),
    (0xB0974, 0xEA1225F6),
    (0x53A0FC, 0xE300150C),
    (0x53A104, 0xED810A00),
    (0x53A154, 0xE300164C),
    (0x53A15C, 0xED800A00),
    (0x71DC0, 0xE30113B8),
    (0x71DE8, 0xE300150C),
    (0x71DFC, 0xED801A00),
    // AI / action update `main+0xA59FC`, gravity `0xA5ED4`, pos/matrix apply `0xA8138`, look-at `0xA8724`.
    (0xA59FC, 0xE92D4070),
    (0xA5A00, 0xE1A04000),
    (0xADE98, 0xEBFFDED7),
    (0xA5ED4, 0xED900A17),
    (0xA8138, 0xE92D4830),
    (0xA813C, 0xE1A04000),
    (0xA8150, 0xE2841D4E),
    (0xA81C4, 0xEB000156),
    (0xAE228, 0xEBFFE7C2),
    (0xA8724, 0xE92D4830),
    (0xA8728, 0xE1A04000),
    (0xA8738, 0xE5D011AA),
    // Rotation sync (`info+0x50..58` <-> `actor+0x1390..98` / `actor+0xFE8..FF0`) and HP (`info+0x370/374`).
    (0xC27E0, 0xE591E054),
    (0xC27F0, 0xE780E002),
    (0xC2808, 0xE5803FEC),
    (0x98BB4, 0xE5912374),
    (0x98BC0, 0xE5813370),
];

/// Storage for one Forge hook record: twice the largest known `Hook` (64 bytes).
pub const RECORD_BYTES: usize = 128;

#[allow(clashing_extern_declarations)]
unsafe extern "C" {
    /// The `forge_hook_create` import, with the sret pointer of its return value spelled out.
    #[link_name = "forge_hook_create"]
    fn hook_create(out: *mut c_void, target: *const c_void, detour: *const c_void, original: *mut *const c_void);
}

/// Written by Forge during installation only; the plugin never reads or destroys its hooks.
static mut RECORDS: [[u32; RECORD_BYTES / 4]; ENTRIES.len()] = [[0; RECORD_BYTES / 4]; ENTRIES.len()];
/// Native entry of each hooked function (Forge's trampoline); 0 = not hooked.
static ORIGINALS: [AtomicU32; ENTRIES.len()] = [const { AtomicU32::new(0) }; ENTRIES.len()];

pub fn install(base: u32) -> bool {
    if state::MF_READY.load(Relaxed)
        || base == 0
        || base & 3 != 0
        || base.checked_add(state::MANAGER_ROOT + 4).is_none()
    {
        return false;
    }
    for (site, word) in EVIDENCE {
        // The motion entry `0x954640` stays read-only evidence so Backroll may hook it, and the
        // update sites are no longer patched; hooked entries (first two words) and cheat guards must match.
        let is_entry_word = ENTRIES.contains(&site) || ENTRIES.iter().any(|&e| e + 4 == site);
        if !ORIGINAL_GUARDS.contains(&site) && !is_entry_word {
            continue;
        }
        let Some(region) = mem::Region::query(base + site) else {
            return false;
        };
        if !region.contains(base + site, 4, false) || unsafe { mem::rd(base + site) } != word {
            return false;
        }
    }
    let Some(region) = mem::Region::query(base + state::MANAGER_ROOT) else {
        return false;
    };
    if !region.contains(base + state::MANAGER_ROOT, 4, false) {
        return false;
    }

    // Detours may run as soon as their hook exists; they need the base, not readiness.
    state::MF_BASE.store(base, Relaxed);
    let detours: [*const c_void; ENTRIES.len()] = [
        mf_dispatch0 as *const c_void,
        mf_dispatch1 as *const c_void,
        mf_dispatch2 as *const c_void,
        mf_transform_hook as *const c_void,
        mf_constructor_hook as *const c_void,
        mf_speed_hook as *const c_void,
        mf_ai_act_hook as *const c_void,
        mf_apply_pos_hook as *const c_void,
        mf_lookat_hook as *const c_void,
    ];
    let records = unsafe { &mut *core::ptr::addr_of_mut!(RECORDS) };
    for (index, site) in ENTRIES.into_iter().enumerate() {
        unsafe {
            hook_create(
                records[index].as_mut_ptr().cast(),
                (base + site) as *const c_void,
                detours[index],
                ORIGINALS[index].as_ptr().cast(),
            )
        };
        // Forge has no hook removal; hooks made before a failure keep calling the native
        // function, and with MF_READY false nothing is latched.
        if ORIGINALS[index].load(Relaxed) == 0 {
            return false;
        }
    }
    state::MF_READY.store(true, Relaxed);
    true
}

#[inline(always)]
fn original(index: usize) -> usize {
    ORIGINALS[index].load(Relaxed) as usize
}

/// Clamps the latched monsters around one native dispatcher run, which calls the update
/// callbacks of every object in list `list`.
#[inline(always)]
fn dispatch(index: usize, manager: u32, list: u32) -> u32 {
    let target = original(index);
    if target == 0 {
        return 0;
    }
    state::pin_all();
    let native: extern "C" fn(u32, u32) -> u32 = unsafe { core::mem::transmute(target) };
    let result = native(manager, list);
    state::pin_all();
    result
}

#[unsafe(no_mangle)]
pub extern "C" fn mf_dispatch0(manager: u32, list: u32) -> u32 {
    dispatch(0, manager, list)
}

#[unsafe(no_mangle)]
pub extern "C" fn mf_dispatch1(manager: u32, list: u32) -> u32 {
    dispatch(1, manager, list)
}

#[unsafe(no_mangle)]
pub extern "C" fn mf_dispatch2(manager: u32, list: u32) -> u32 {
    dispatch(2, manager, list)
}

/// Clamps the actor before the native transform rebuilds its matrices from the position.
#[unsafe(no_mangle)]
pub extern "C" fn mf_transform_hook(actor: u32) -> u32 {
    let target = original(3);
    if target == 0 {
        return 0;
    }
    state::pin_actor(actor);
    let native: extern "C" fn(u32) -> u32 = unsafe { core::mem::transmute(target) };
    native(actor)
}

/// Drops any record for this address before the native constructor reuses it.
#[unsafe(no_mangle)]
pub extern "C" fn mf_constructor_hook(actor: u32) -> u32 {
    let target = original(4);
    if target == 0 {
        return 0;
    }
    state::forget(actor);
    let native: extern "C" fn(u32) -> u32 = unsafe { core::mem::transmute(target) };
    native(actor)
}

/// Blocks `FN_EN_SPEED(actor, s0)` for latched monsters so species actions cannot restore motion
/// speed to non-zero. Integer-only: unlatched monsters tail-call `original` with `s0` intact.
#[unsafe(no_mangle)]
pub extern "C" fn mf_speed_hook(actor: u32) {
    let target = original(5);
    if target == 0 {
        return;
    }
    if state::block_if_latched(actor) {
        return;
    }
    let native: extern "C" fn(u32) = unsafe { core::mem::transmute(target) };
    native(actor);
}

/// Skips `uEnemy` AI and current action execution (`main+0xA59FC`) for live latched monsters
/// (returning `1`), while keeping damage/HP/part-break settlement (`main+0xA5900 -> 0x97DDC`)
/// running right before it and auto-releasing on death (`HP <= 0`).
#[unsafe(no_mangle)]
pub extern "C" fn mf_ai_act_hook(actor: u32, hit_flag: u32) -> u32 {
    let target = original(6);
    if target == 0 {
        return 0;
    }
    if state::block_if_latched(actor) {
        return 1;
    }
    let native: extern "C" fn(u32, u32) -> u32 = unsafe { core::mem::transmute(target) };
    native(actor, hit_flag)
}

/// Clamps position, rotation, velocity and speed right before `main+0xA8138` applies move delta
/// and rebuilds local/world matrices and hurtboxes (`vt+0x4C` / `vt+0x50`).
#[unsafe(no_mangle)]
pub extern "C" fn mf_apply_pos_hook(actor: u32) -> u32 {
    let target = original(7);
    if target == 0 {
        return 0;
    }
    state::pin_actor(actor);
    let native: extern "C" fn(u32) -> u32 = unsafe { core::mem::transmute(target) };
    native(actor)
}

/// Skips head/neck look-at (`main+0xA8724`) for latched monsters so they do not turn their heads
/// to track the hunter.
#[unsafe(no_mangle)]
pub extern "C" fn mf_lookat_hook(actor: u32) {
    let target = original(8);
    if target == 0 {
        return;
    }
    if state::block_if_latched(actor) {
        return;
    }
    let native: extern "C" fn(u32) = unsafe { core::mem::transmute(target) };
    native(actor);
}
