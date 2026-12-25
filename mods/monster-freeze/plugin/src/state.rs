use core::cell::Cell;
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

use crate::mem::{self, Region};

pub const MANAGER_ROOT: u32 = 0x1851FE0;
pub const SLOTS: u32 = 0x1C;
pub const SLOT_COUNT: usize = 10;
pub const CLASS_FLAG: u32 = 0xB5F7;
/// Motion speeds written by `FN_EN_SPEED` (`main+0xB0870` -> `0x53A0F8` / `0x53A154`).
/// Zeroing these (instead of `actor+0x4A4` layer count) freezes animation frames and `0x13B8`
/// motion-step helpers while keeping the model's 2-layer state intact.
pub const MOTION_SPEED0: u32 = 0x50C;
pub const MOTION_SPEED1: u32 = 0x64C;
pub const PARAM_POINTER: u32 = 0x1428;
pub const POSITION: u32 = 0x40;
/// `cCoord` rotation quaternion (`f32[4]`), rebuilt from `EULER_ROT` by `main+0x53A9FC`.
pub const QUATERNION: u32 = 0x50;
/// `cCoord` row-major 4x4 local/world matrices (`0x70..0xAF` / `0xB0..0xEF`):
/// translation sits in row 3 (`0xA0..0xA8` / `0xE0..0xE8`). Column 3 (`0x7C/0x8C/0x9C`
/// and `0xBC/0xCC/0xDC`) is the homogeneous W column (`0.0f`) and must stay untouched.
pub const LOCAL_TRANSLATION: u32 = 0xA0;
pub const WORLD_TRANSLATION: u32 = 0xE0;
/// `uUnit` Euler angles (`u32[3]`, 0..65535 = 0..360°), copied from `PARAM_ROT` by `main+0xC27CC`.
pub const EULER_ROT: u32 = 0xFE8;
pub const ROOT_POSITION: u32 = 0x1370;
/// Per-frame velocity/push displacement added to `PARAM_POS` inside `main+0xA8138`.
pub const MOVE_DELTA: u32 = 0x1380;
/// `uEnemy` root Euler mirror synced with `PARAM_ROT` by `main+0xC27CC` / `0xC2844`.
pub const ROOT_ROT: u32 = 0x1390;
/// Motion frame deltas (`dt * MOTION_SPEED0`) written by `main+0x71DC0..0x71DFC` and read by
/// turn/move helpers (`0x76EC8`, `0x77200`, etc.).
pub const MOTION_DELTA_PREV: u32 = 0x13B4;
pub const MOTION_DELTA: u32 = 0x13B8;

/// `parameter` (`actor+0x1428` status block) offsets:
/// `+0x00`/`+0x40` position mirrors, `+0x50..0x58` Euler pitch/yaw/roll, `+0x5C` vertical velocity,
/// `+0x370`/`+0x374` HP/max HP (`i32`), `+0x398` base motion-speed multiplier (`f32`).
pub const PARAM_ROT: u32 = 0x50;
pub const PARAM_VEL_Y: u32 = 0x5C;
pub const PARAM_HP: u32 = 0x370;
pub const PARAM_HP_MAX: u32 = 0x374;
pub const PARAM_SPEED: u32 = 0x398;
/// Minimum read-write span verified on `parameter` via `svcQueryMemory`.
pub const PARAM_SIZE: u32 = PARAM_SPEED + 4;
/// IEEE-754 bit pattern for `1.0f` (used as fallback when restoring a zeroed speed field).
pub const ONE_F32: u32 = 0x3F80_0000;

pub const SHOULDERS: u32 = 0xC0;
pub const UP: u32 = 0x2000;
pub const DOWN: u32 = 0x8000;

#[unsafe(no_mangle)]
pub static MF_BASE: AtomicU32 = AtomicU32::new(0);
#[unsafe(no_mangle)]
pub static MF_READY: AtomicBool = AtomicBool::new(false);
pub static ENABLED: AtomicBool = AtomicBool::new(true);
/// Menu `Diagnostic log` / INI `diagnostic`: queue freeze/restore events for the Forge log. Off by default.
pub static DIAGNOSTIC: AtomicBool = AtomicBool::new(false);
pub static COMMAND: AtomicU32 = AtomicU32::new(0);
pub static COUNT: AtomicU32 = AtomicU32::new(0);
/// Menu diagnostics: whether the monster manager resolved on the last frame.
pub static MANAGER_FOUND: AtomicBool = AtomicBool::new(false);
/// Menu diagnostics for the last freeze/restore scan: `occupied slots << 8 |
/// eligible large monsters`, or `NO_SCAN` before the first one.
pub static SCAN: AtomicU32 = AtomicU32::new(NO_SCAN);
pub const NO_SCAN: u32 = u32::MAX;

#[derive(Clone, Copy)]
struct Record {
    actor: u32,
    parameter: u32,
    speed_mult: u32,
    speed0: u32,
    speed1: u32,
    x: u32,
    y: u32,
    z: u32,
    rot_x: u32,
    rot_y: u32,
    rot_z: u32,
    qx: u32,
    qy: u32,
    qz: u32,
    qw: u32,
}

impl Record {
    const EMPTY: Self = Self {
        actor: 0,
        parameter: 0,
        speed_mult: ONE_F32,
        speed0: ONE_F32,
        speed1: ONE_F32,
        x: 0,
        y: 0,
        z: 0,
        rot_x: 0,
        rot_y: 0,
        rot_z: 0,
        qx: 0,
        qy: 0,
        qz: 0,
        qw: ONE_F32,
    };

    #[inline(always)]
    fn nonzero_speed(bits: u32) -> u32 {
        if bits != 0 { bits } else { ONE_F32 }
    }

    fn restore_speed(&self, parameter: Option<u32>) {
        unsafe {
            if let Some(param) = parameter {
                mem::wr(param + PARAM_SPEED, Self::nonzero_speed(self.speed_mult));
            }
            mem::wr(self.actor + MOTION_SPEED0, Self::nonzero_speed(self.speed0));
            mem::wr(self.actor + MOTION_SPEED1, Self::nonzero_speed(self.speed1));
        }
    }
}

/// Diagnostic log event kinds.
pub const EVENT_FREEZE: u32 = 1;
/// Released by the user (L+R+Down, Restore, or Enable switched off).
pub const EVENT_RESTORE: u32 = 2;
/// Released because the actor's model/parameter changed or its HP reached zero (death).
pub const EVENT_RELEASE: u32 = 3;
/// Dropped without a write: the actor left the manager, died or was rebuilt.
pub const EVENT_LOST: u32 = 4;
/// `Event::flags`: `x/y/z` hold the locked position (captured by a native pin).
pub const HAS_XYZ: u32 = 1;

/// One freeze/restore event, logged later by the render callback (hook code only stores words).
#[derive(Clone, Copy)]
pub struct Event {
    pub kind: u32,
    pub flags: u32,
    pub actor: u32,
    pub x: u32,
    pub y: u32,
    pub z: u32,
}

impl Event {
    const EMPTY: Self = Self { kind: 0, flags: 0, actor: 0, x: 0, y: 0, z: 0 };
}

/// Events queued since the last [`drain`]; at most two monsters per action, so 8 rarely fills.
const EVENTS: usize = 8;

struct Log {
    events: [Event; EVENTS],
    queued: usize,
    dropped: u32,
}

impl Log {
    /// Queues an event for `record`. Copies the record only; never reads the actor.
    fn push(&mut self, kind: u32, record: &Record) {
        if !DIAGNOSTIC.load(Relaxed) {
            return;
        }
        let Some(slot) = self.events.get_mut(self.queued) else {
            self.dropped = self.dropped.wrapping_add(1);
            return;
        };
        slot.kind = kind;
        slot.flags = if record.parameter != 0 { HAS_XYZ } else { 0 };
        slot.actor = record.actor;
        slot.x = record.x;
        slot.y = record.y;
        slot.z = record.z;
        self.queued += 1;
    }
}

struct State {
    owner: u32,
    records: [Record; 2],
    log: Log,
}

// Forge render callbacks and these native dispatches execute on the game thread.
// No reference to this state survives a native callback.
static mut STATE: State = State {
    owner: 0,
    records: [Record::EMPTY; 2],
    log: Log { events: [Event::EMPTY; EVENTS], queued: 0, dropped: 0 },
};

/// Hands every queued event to `f` (render callback only) and returns how many were dropped.
pub fn drain(mut f: impl FnMut(&Event)) -> u32 {
    let state = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    let log = &mut state.log;
    for event in log.events.iter().take(log.queued) {
        f(event);
    }
    log.queued = 0;
    core::mem::replace(&mut log.dropped, 0)
}

/// Returns `true` when `parameter` reports a valid max HP and current HP has dropped to `<= 0`.
#[inline(always)]
fn is_dead(parameter: u32) -> bool {
    let hp_max = unsafe { mem::rd(parameter + PARAM_HP_MAX) } as i32;
    let hp = unsafe { mem::rd(parameter + PARAM_HP) } as i32;
    hp_max > 0 && hp <= 0
}

/// An actor spans 12 pages; more blocks than this means the range is not one object.
const MAX_BLOCKS: usize = 16;

struct Manager {
    address: u32,
    region: Region,
    /// Another read-write block found during this call, as `[start, end)`.
    spare: Cell<(u32, u32)>,
}

impl Manager {
    fn load() -> Option<Self> {
        if !MF_READY.load(Relaxed) {
            return None;
        }
        // The main-module root cell was range-checked during installation.
        let address = unsafe { mem::rd(MF_BASE.load(Relaxed) + MANAGER_ROOT) };
        if address & 3 != 0 {
            return None;
        }
        let region = Region::query(address)?;
        if !region.contains(address, SLOTS + SLOT_COUNT as u32 * 4, false) {
            return None;
        }
        Some(Self { address, region, spare: Cell::new((0, 0)) })
    }

    fn slot(&self, index: usize) -> u32 {
        unsafe { mem::rd(self.address + SLOTS + index as u32 * 4) }
    }

    fn member(&self, actor: u32) -> bool {
        actor != 0 && (0..SLOT_COUNT).any(|index| self.slot(index) == actor)
    }

    /// Whether `[address, address + size)` is mapped read-write.
    ///
    /// The manager's own block answers without a syscall. svcQueryMemory splits
    /// the heap wherever attributes differ (device-mapped or IPC-locked pages),
    /// so an object outside that block is walked block by block instead of
    /// being rejected.
    fn writable(&self, address: u32, size: u32) -> bool {
        if self.region.contains(address, size, true) {
            return true;
        }
        let Some(last) = address.checked_add(size) else {
            return false;
        };
        if address == 0 {
            return false;
        }
        let (start, end) = self.spare.get();
        if address >= start && last <= end {
            return true;
        }
        let mut cursor = address;
        for _ in 0..MAX_BLOCKS {
            let Some(block) = Region::query(cursor) else {
                return false;
            };
            if !block.writable() {
                return false;
            }
            let (start, end) = block.bounds();
            if last <= end {
                if cursor == address {
                    self.spare.set((start, end));
                }
                return true;
            }
            cursor = end;
        }
        false
    }

    fn active(&self, actor: u32) -> bool {
        actor & 3 == 0
            && self.writable(actor, CLASS_FLAG + 1)
            && unsafe { mem::rd(actor + 0xC) } & 7 == 2
    }

    /// The original cheat selects actors whose class byte is zero
    /// (`C015D400 00000000`: 1-byte register compare, condition 5 = EQ).
    fn large(&self, actor: u32) -> bool {
        self.active(actor)
            && unsafe { core::ptr::read_volatile((actor + CLASS_FLAG) as *const u8) } == 0
    }

    fn parameter(&self, actor: u32) -> u32 {
        let parameter = unsafe { mem::rd(actor + PARAM_POINTER) };
        if parameter & 3 == 0 && self.writable(parameter, PARAM_SIZE) {
            parameter
        } else {
            0
        }
    }
}

impl State {
    /// Forgets every latched actor without touching it (manager gone or rebuilt).
    fn drop_all(&mut self) {
        for record in &mut self.records {
            if record.actor != 0 {
                self.log.push(EVENT_LOST, record);
                record.actor = 0;
            }
        }
        self.owner = 0;
        self.publish();
    }

    fn sync(&mut self, manager: &Manager) {
        if self.owner != manager.address {
            self.drop_all();
            self.owner = manager.address;
        }
        for record in &mut self.records {
            if record.actor == 0 {
                continue;
            }
            if !manager.member(record.actor) || !manager.active(record.actor) {
                self.log.push(EVENT_LOST, record);
                record.actor = 0;
                continue;
            }
            let current_param = manager.parameter(record.actor);
            if record.parameter != 0 && current_param != record.parameter {
                // Release a still-live actor when its model/parameter identity changes.
                self.log.push(EVENT_RELEASE, record);
                record.restore_speed(None);
                record.actor = 0;
            } else if current_param != 0 && is_dead(current_param) {
                // Auto-release when HP drops to <= 0 so the monster can die cleanly.
                self.log.push(EVENT_RELEASE, record);
                record.restore_speed(Some(current_param));
                record.actor = 0;
            }
        }
        self.publish();
    }

    fn publish(&self) {
        COUNT.store(
            (self.records[0].actor != 0) as u32 + (self.records[1].actor != 0) as u32,
            Relaxed,
        );
    }

    fn apply(record: &mut Record, manager: &Manager, log: &mut Log) {
        let actor = record.actor;
        let parameter = manager.parameter(actor);
        if parameter == 0 {
            return;
        }
        if record.parameter == 0 {
            record.parameter = parameter;
            record.x = unsafe { mem::rd(actor + POSITION) };
            record.y = unsafe { mem::rd(actor + POSITION + 4) };
            record.z = unsafe { mem::rd(actor + POSITION + 8) };
            record.rot_x = unsafe { mem::rd(parameter + PARAM_ROT) };
            record.rot_y = unsafe { mem::rd(parameter + PARAM_ROT + 4) };
            record.rot_z = unsafe { mem::rd(parameter + PARAM_ROT + 8) };
            record.qx = unsafe { mem::rd(actor + QUATERNION) };
            record.qy = unsafe { mem::rd(actor + QUATERNION + 4) };
            record.qz = unsafe { mem::rd(actor + QUATERNION + 8) };
            record.qw = unsafe { mem::rd(actor + QUATERNION + 12) };
            // The position & orientation are locked from here on: this is the freeze the log reports.
            log.push(EVENT_FREEZE, record);
        }
        if record.parameter != parameter {
            return;
        }
        // All fields stay as integer bit patterns: hook code must not touch VFP/NEON registers.
        for (axis, bits) in [(0, record.x), (1, record.y), (2, record.z)] {
            let offset = axis * 4;
            unsafe {
                mem::wr(actor + POSITION + offset, bits);
                mem::wr(actor + ROOT_POSITION + offset, bits);
                mem::wr(parameter + offset, bits);
                mem::wr(parameter + POSITION + offset, bits);
                mem::wr(actor + LOCAL_TRANSLATION + offset, bits);
                mem::wr(actor + WORLD_TRANSLATION + offset, bits);
                mem::wr(actor + MOVE_DELTA + offset, 0);
            }
        }
        for (axis, bits) in [(0, record.rot_x), (1, record.rot_y), (2, record.rot_z)] {
            let offset = axis * 4;
            unsafe {
                mem::wr(parameter + PARAM_ROT + offset, bits);
                mem::wr(actor + ROOT_ROT + offset, bits);
                mem::wr(actor + EULER_ROT + offset, bits);
            }
        }
        for (index, bits) in [(0, record.qx), (1, record.qy), (2, record.qz), (3, record.qw)] {
            unsafe { mem::wr(actor + QUATERNION + index * 4, bits) };
        }
        unsafe {
            mem::wr(parameter + PARAM_VEL_Y, 0);
            mem::wr(parameter + PARAM_SPEED, 0);
            mem::wr(actor + MOTION_SPEED0, 0);
            mem::wr(actor + MOTION_SPEED1, 0);
            mem::wr(actor + MOTION_DELTA_PREV, 0);
            mem::wr(actor + MOTION_DELTA, 0);
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn mf_tick(keys: u32) {
    let command = COMMAND.load(Relaxed);
    COMMAND.store(0, Relaxed);
    let shoulders = keys & SHOULDERS == SHOULDERS;
    let action = if command == 2 || shoulders && keys & DOWN != 0 {
        2
    } else if !ENABLED.load(Relaxed) {
        if COUNT.load(Relaxed) != 0 { 2 } else { 0 }
    } else if command == 1 || shoulders && keys & UP != 0 {
        1
    } else {
        0
    };
    let state = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    let Some(manager) = Manager::load() else {
        MANAGER_FOUND.store(false, Relaxed);
        state.drop_all();
        return;
    };
    MANAGER_FOUND.store(true, Relaxed);
    state.sync(&manager);
    if action == 0 {
        return;
    }
    if action == 2 {
        for record in &mut state.records {
            if record.actor != 0 {
                state.log.push(EVENT_RESTORE, record);
                let parameter = manager.parameter(record.actor);
                record.restore_speed(if parameter != 0 { Some(parameter) } else { None });
                record.actor = 0;
            }
        }
    }
    let (mut occupied, mut eligible) = (0, 0);
    for index in 0..SLOT_COUNT {
        let actor = manager.slot(index);
        occupied += (actor != 0) as u32;
        if !manager.large(actor) {
            continue;
        }
        let parameter = manager.parameter(actor);
        if parameter == 0 {
            continue;
        }
        eligible += 1;
        // Only the first two eligible monsters are handled; the rest are counted.
        if eligible > 2 {
            continue;
        }
        if action == 2 {
            unsafe {
                if mem::rd(parameter + PARAM_SPEED) == 0 {
                    mem::wr(parameter + PARAM_SPEED, ONE_F32);
                }
                if mem::rd(actor + MOTION_SPEED0) == 0 {
                    mem::wr(actor + MOTION_SPEED0, ONE_F32);
                }
                if mem::rd(actor + MOTION_SPEED1) == 0 {
                    mem::wr(actor + MOTION_SPEED1, ONE_F32);
                }
            }
        } else if action == 1 && !is_dead(parameter) && !state.records.iter().any(|record| record.actor == actor) {
            if let Some(record) = state.records.iter_mut().find(|record| record.actor == 0) {
                let speed_mult = unsafe { mem::rd(parameter + PARAM_SPEED) };
                let speed0 = unsafe { mem::rd(actor + MOTION_SPEED0) };
                let speed1 = unsafe { mem::rd(actor + MOTION_SPEED1) };
                record.actor = actor;
                record.parameter = 0;
                record.speed_mult = Record::nonzero_speed(speed_mult);
                record.speed0 = Record::nonzero_speed(speed0);
                record.speed1 = Record::nonzero_speed(speed1);
                // Position & rotation are captured by the next native pin, before its update.
                unsafe {
                    mem::wr(parameter + PARAM_SPEED, 0);
                    mem::wr(actor + MOTION_SPEED0, 0);
                    mem::wr(actor + MOTION_SPEED1, 0);
                    mem::wr(actor + MOTION_DELTA_PREV, 0);
                    mem::wr(actor + MOTION_DELTA, 0);
                }
            }
        }
    }
    SCAN.store(occupied << 8 | eligible, Relaxed);
    state.publish();
}

/// Re-applies the snapshot of latched actor `only`, or of every latched actor when `only` is 0.
fn pin(only: u32) {
    let state = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    let wanted = |record: &Record| record.actor != 0 && (only == 0 || record.actor == only);
    // Nothing latched: the per-dispatch fast path makes no system call.
    if !state.records.iter().any(wanted) {
        return;
    }
    let Some(manager) = Manager::load() else {
        state.drop_all();
        return;
    };
    state.sync(&manager);
    for record in &mut state.records {
        if wanted(record) {
            State::apply(record, &manager, &mut state.log);
        }
    }
}

/// Direct crate-internal entry points (avoids PLT stubs when called from hooks).
pub fn pin_actor(actor: u32) {
    if actor != 0 {
        pin(actor);
    }
}

pub fn pin_all() {
    pin(0);
}

/// Returns `true` when `actor` is a valid, live latched monster (after clamping its locked fields),
/// signalling the caller hook (`FN_EN_SPEED`, `uEnemy` AI/action, or look-at) to skip native execution.
/// Unlatched actors return `false` immediately without making any system call.
pub fn block_if_latched(actor: u32) -> bool {
    if actor == 0 {
        return false;
    }
    let state = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    if !state.records.iter().any(|record| record.actor == actor) {
        return false;
    }
    let Some(manager) = Manager::load() else {
        state.drop_all();
        return false;
    };
    state.sync(&manager);
    let mut latched = false;
    for record in &mut state.records {
        if record.actor == actor {
            State::apply(record, &manager, &mut state.log);
            latched = true;
        }
    }
    latched
}

#[unsafe(no_mangle)]
pub extern "C" fn mf_pin(actor: u32) {
    pin_actor(actor);
}

#[unsafe(no_mangle)]
pub extern "C" fn mf_pin_all() {
    pin_all();
}

#[unsafe(no_mangle)]
pub extern "C" fn mf_constructor(actor: u32) {
    forget(actor);
}

/// Drops the record for `actor`. Hooks call this directly: calling the exported
/// `mf_constructor` from inside the plugin goes through a PLT stub.
pub fn forget(actor: u32) {
    let state = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    for record in &mut state.records {
        if record.actor == actor {
            state.log.push(EVENT_LOST, record);
            record.actor = 0;
        }
    }
    state.publish();
}
