//! 确定性回放 / 时间轴：命令脚本、关键帧、每 tick StateHash、事件书签索引、scrub 与顺序重放。

#![allow(dead_code)]

use std::time::Instant;

use crate::rng::derive;
use crate::snapshot::{load_snapshot, save_snapshot};
use crate::world::*;

pub const DOM_SCRIPT: u64 = 6;
pub const BOOKMARK_IMPORTANCE: u8 = 40;
pub const BUCKET_TICKS: u64 = 100;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScriptKind {
    /// 主线：常规命令 + tick 1600 陨石 (512,512,r=12)。
    Main,
    /// 反事实分支：同主线但不降陨石。
    NoMeteor,
    /// 主线 + tick 1600 陨石落在别处 (256,768,r=12)。
    MeteorElsewhere,
    /// 主线 + [1200,1400) 每 4 tick 额外 Spawn。
    ExtraSpawn,
    /// 无命令（纯环境演化）。
    Clean,
}

pub fn ms(d: std::time::Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

/// 确定性命令脚本（录制期读取世界以选合法 Kill 目标；回放只读日志）。
pub fn generate_commands(seed: u64, tick: u64, world: &World, script: ScriptKind) -> Vec<Command> {
    if script == ScriptKind::Clean {
        return Vec::new();
    }
    let mut out: Vec<Command> = Vec::with_capacity(2);
    let w = world.w as u32;
    let h = world.h as u32;
    // 常规命令：约每 16 tick 一条
    let r0 = derive(seed, DOM_SCRIPT, tick, 0);
    if r0 % 16 == 0 {
        let r = derive(seed, DOM_SCRIPT, tick, 1);
        let x = (r % w as u64) as u32;
        let y = ((r >> 16) % h as u64) as u32;
        match (r >> 8) % 5 {
            0 => {
                let delta = (-40 + ((r >> 24) % 81) as i32) as i32 as u32;
                out.push(Command { kind: CMD_RAISE_ELEV, a: x, b: y, c: delta, d: 0 });
            }
            1 => {
                let rad = 3 + ((r >> 32) % 4) as u32;
                out.push(Command { kind: CMD_WATER_FLOOD, a: x, b: y, c: rad, d: 0 });
            }
            2 => {
                out.push(Command { kind: CMD_PAINT_BIOME, a: x, b: y, c: ((r >> 40) % 8) as u32, d: 0 });
            }
            3 => {
                out.push(Command { kind: CMD_SPAWN, a: ((r >> 16) % 4) as u32, b: x, c: y, d: 0 });
            }
            _ => {
                let pop = world.metrics.population;
                if pop > 0 {
                    let target = ((r >> 16) % pop as u64) as u32;
                    let mut seen = 0u32;
                    let mut tid = 0u32;
                    for e in &world.entities {
                        if e.alive() {
                            if seen == target {
                                tid = e.id;
                                break;
                            }
                            seen += 1;
                        }
                    }
                    if tid != 0 {
                        out.push(Command { kind: CMD_KILL, a: tid, b: 0, c: 0, d: 0 });
                    } else {
                        out.push(Command { kind: CMD_SPAWN, a: ((r >> 16) % 4) as u32, b: x, c: y, d: 0 });
                    }
                } else {
                    out.push(Command { kind: CMD_SPAWN, a: ((r >> 16) % 4) as u32, b: x, c: y, d: 0 });
                }
            }
        }
    }
    // 剧情命令：陨石 @ tick 1600
    let meteor_tick = 1600u64;
    match script {
        ScriptKind::Main | ScriptKind::ExtraSpawn => {
            if tick == meteor_tick {
                out.push(Command { kind: CMD_METEOR, a: 512, b: 512, c: 12, d: 0 });
            }
        }
        ScriptKind::MeteorElsewhere => {
            if tick == meteor_tick {
                out.push(Command { kind: CMD_METEOR, a: 256, b: 768, c: 12, d: 0 });
            }
        }
        ScriptKind::NoMeteor | ScriptKind::Clean => {}
    }
    // 额外命令：分支差异放大
    if script == ScriptKind::ExtraSpawn && (1200..1400).contains(&tick) && tick % 4 == 0 {
        let r = derive(seed, DOM_SCRIPT, tick, 99);
        out.push(Command {
            kind: CMD_SPAWN,
            a: ((r >> 8) % 4) as u32,
            b: (r % w as u64) as u32,
            c: ((r >> 20) % h as u64) as u32,
            d: 0,
        });
    }
    out
}

#[derive(Clone)]
pub struct TickRecord {
    pub state_hash: [u8; 32],
    pub cmds_offset: u32,
    pub cmds_len: u16,
}

#[derive(Clone)]
pub struct Keyframe {
    pub tick: u64,
    pub blob: Vec<u8>,
    pub world_hash: [u8; 32],
    pub state_hash: [u8; 32],
    pub encode_ms: f64,
    pub world_hash_ms: f64,
}

#[derive(Clone, Debug)]
pub struct Bookmark {
    pub tick: u64,
    pub event_id: u32,
    pub kind: u16,
    pub importance: u8,
    pub x: u16,
    pub y: u16,
    pub label: String,
}

pub struct Timeline {
    pub seed: u64,
    pub w: u16,
    pub h: u16,
    pub n_entities: u32,
    pub total_ticks: u64,
    pub kf_interval: u64,
    pub script: ScriptKind,
    /// tick 0, interval, 2*interval, ..., total_ticks
    pub keyframes: Vec<Keyframe>,
    /// ticks[t] = 从 tick t 到 t+1 的转移（state_hash 为 tick t+1 的状态哈希）
    pub ticks: Vec<TickRecord>,
    pub cmd_log: Vec<Command>,
    /// 所有事件（按 tick 非降序）
    pub events: Vec<Event>,
    /// importance >= 40 的事件书签（按 (tick, event_id) 升序）
    pub bookmarks: Vec<Bookmark>,
    /// 每 100 tick 的事件数桶
    pub event_buckets: Vec<u32>,
    pub record_ms: f64,
    pub keyframe_total_ms: f64,
    pub keyframe_bytes_total: usize,
    pub world_hash_at_end: [u8; 32],
}

impl Timeline {
    pub fn keyframe_bytes(&self) -> usize {
        self.keyframes.iter().map(|k| k.blob.len()).sum()
    }
    pub fn keyframe_at(&self, tick: u64) -> Option<&Keyframe> {
        self.keyframes.iter().find(|k| k.tick == tick)
    }
    pub fn command_bytes(&self) -> usize {
        self.cmd_log.len() * CMD_BYTES
    }
    /// 时间轴索引自身内存（不含关键帧 blob 与命令日志）。
    pub fn index_bytes(&self) -> usize {
        self.ticks.len() * (32 + 4 + 2)
            + self.events.len() * EVENT_BYTES
            + self.bookmarks.len() * std::mem::size_of::<Bookmark>()
            + self.event_buckets.len() * 4
    }
}

fn make_keyframe(world: &World) -> Keyframe {
    let t0 = Instant::now();
    let blob = save_snapshot(world);
    let encode_ms = ms(t0.elapsed());
    let t1 = Instant::now();
    let wh = world.world_hash();
    let world_hash_ms = ms(t1.elapsed());
    Keyframe {
        tick: world.tick,
        blob,
        world_hash: wh,
        state_hash: world.state_hash(),
        encode_ms,
        world_hash_ms,
    }
}

/// 录制：seed + 每 tick 命令批次 + 每 tick StateHash + 每 kf_interval 一个全量关键帧 + 事件索引。
pub fn record_run(
    seed: u64,
    w: u16,
    h: u16,
    n_entities: u32,
    total_ticks: u64,
    kf_interval: u64,
    script: ScriptKind,
) -> Timeline {
    assert!(kf_interval > 0 && total_ticks % kf_interval == 0);
    let t_all = Instant::now();
    let mut world = World::new(seed, w, h, n_entities);
    let mut keyframes: Vec<Keyframe> = Vec::new();
    let mut kf_total = 0.0f64;
    let kf0 = make_keyframe(&world);
    kf_total += kf0.encode_ms + kf0.world_hash_ms;
    keyframes.push(kf0);
    let mut ticks: Vec<TickRecord> = Vec::with_capacity(total_ticks as usize);
    let mut cmd_log: Vec<Command> = Vec::new();
    let mut events: Vec<Event> = Vec::new();
    let mut bookmarks: Vec<Bookmark> = Vec::new();
    let mut event_buckets: Vec<u32> = vec![0u32; (total_ticks / BUCKET_TICKS + 1) as usize];
    let mut prev_events = 0usize;
    for t in 0..total_ticks {
        let cmds = generate_commands(seed, t, &world, script);
        let off = cmd_log.len() as u32;
        let len = cmds.len() as u16;
        cmd_log.extend_from_slice(&cmds);
        world.step(&cmds);
        let sh = world.state_hash();
        ticks.push(TickRecord { state_hash: sh, cmds_offset: off, cmds_len: len });
        let now_events = world.events.len();
        for ev in &world.events[prev_events..now_events] {
            events.push(*ev);
            let b = (ev.tick / BUCKET_TICKS) as usize;
            if b < event_buckets.len() {
                event_buckets[b] += 1;
            }
            if ev.importance >= BOOKMARK_IMPORTANCE {
                bookmarks.push(Bookmark {
                    tick: ev.tick,
                    event_id: ev.id,
                    kind: ev.kind,
                    importance: ev.importance,
                    x: ev.x,
                    y: ev.y,
                    label: format!("{} #{} imp={} ({},{})", ev.kind_name(), ev.id, ev.importance, ev.x, ev.y),
                });
            }
        }
        prev_events = now_events;
        if (t + 1) % kf_interval == 0 {
            let kf = make_keyframe(&world);
            kf_total += kf.encode_ms + kf.world_hash_ms;
            keyframes.push(kf);
        }
    }
    let world_hash_at_end = world.world_hash();
    let record_ms = ms(t_all.elapsed());
    let keyframe_bytes_total: usize = keyframes.iter().map(|k| k.blob.len()).sum();
    Timeline {
        seed,
        w,
        h,
        n_entities,
        total_ticks,
        kf_interval,
        script,
        keyframes,
        ticks,
        cmd_log,
        events,
        bookmarks,
        event_buckets,
        record_ms,
        keyframe_total_ms: kf_total,
        keyframe_bytes_total,
        world_hash_at_end,
    }
}

pub struct ScrubResult {
    pub world: World,
    pub target_tick: u64,
    pub keyframe_tick: u64,
    pub steps: u32,
    pub load_ms: f64,
    pub step_ms: f64,
    pub total_ms: f64,
    pub hash_ok: bool,
    pub hash_checked: bool,
}

/// 时间轴 scrub：从 ≤target 的最近关键帧加载，快进 `target - kf.tick` 步，校验 StateHash。
pub fn scrub(tl: &Timeline, target: u64) -> ScrubResult {
    assert!(target <= tl.total_ticks);
    let t0 = Instant::now();
    let ki = tl.keyframes.partition_point(|k| k.tick <= target).saturating_sub(1);
    let kf = &tl.keyframes[ki];
    let t_load = Instant::now();
    let mut world = load_snapshot(&kf.blob).expect("keyframe snapshot load");
    let load_ms = ms(t_load.elapsed());
    let t_step = Instant::now();
    let mut steps = 0u32;
    for t in kf.tick..target {
        let rec = &tl.ticks[t as usize];
        let off = rec.cmds_offset as usize;
        let len = rec.cmds_len as usize;
        world.step(&tl.cmd_log[off..off + len]);
        steps += 1;
    }
    let step_ms = ms(t_step.elapsed());
    let total_ms = ms(t0.elapsed());
    let (hash_ok, hash_checked) = verify_world_state(tl, &world, target);
    ScrubResult {
        world,
        target_tick: target,
        keyframe_tick: kf.tick,
        steps,
        load_ms,
        step_ms,
        total_ms,
        hash_ok,
        hash_checked,
    }
}

pub fn verify_world_state(tl: &Timeline, world: &World, tick: u64) -> (bool, bool) {
    if world.tick != tick {
        return (false, true);
    }
    if tick == 0 {
        (world.state_hash() == tl.keyframes[0].state_hash, true)
    } else if tick <= tl.total_ticks {
        (world.state_hash() == tl.ticks[(tick - 1) as usize].state_hash, true)
    } else {
        (false, false)
    }
}

pub struct ReplayAllResult {
    pub load_ms: f64,
    pub step_ms: f64,
    pub hash_ms: f64,
    pub total_ms: f64,
    pub ticks: u64,
    pub hash_ok: bool,
    pub mismatches: u64,
    pub final_world_hash: [u8; 32],
}

/// 顺序重放：从 tick 0 起始快照逐步重演全部 tick，逐 tick 校验 StateHash。
pub fn replay_all(tl: &Timeline) -> ReplayAllResult {
    let t_all = Instant::now();
    let t_load = Instant::now();
    let mut world = load_snapshot(&tl.keyframes[0].blob).expect("start snapshot");
    let load_ms = ms(t_load.elapsed());
    let mut step_ms = 0.0;
    let mut hash_ms = 0.0;
    let mut mismatches = 0u64;
    let mut ticks_done = 0u64;
    for t in 0..tl.total_ticks {
        let rec = &tl.ticks[t as usize];
        let off = rec.cmds_offset as usize;
        let len = rec.cmds_len as usize;
        let s = Instant::now();
        world.step(&tl.cmd_log[off..off + len]);
        step_ms += ms(s.elapsed());
        let h = Instant::now();
        let ok = world.state_hash() == rec.state_hash;
        hash_ms += ms(h.elapsed());
        if !ok {
            mismatches += 1;
        }
        ticks_done += 1;
    }
    let final_world_hash = world.world_hash();
    ReplayAllResult {
        load_ms,
        step_ms,
        hash_ms,
        total_ms: ms(t_all.elapsed()),
        ticks: ticks_done,
        hash_ok: mismatches == 0,
        mismatches,
        final_world_hash,
    }
}

// ---------------------------------------------------------------------------
// 事件书签 / 索引查询
// ---------------------------------------------------------------------------
pub fn events_in_range(tl: &Timeline, lo: u64, hi: u64) -> &[Event] {
    if lo > hi || tl.events.is_empty() {
        return &[];
    }
    let a = tl.events.partition_point(|e| e.tick < lo);
    let b = tl.events.partition_point(|e| e.tick <= hi);
    &tl.events[a..b]
}

pub fn bookmarks_in_range(tl: &Timeline, lo: u64, hi: u64) -> &[Bookmark] {
    if lo > hi || tl.bookmarks.is_empty() {
        return &[];
    }
    let a = tl.bookmarks.partition_point(|b| b.tick < lo);
    let b = tl.bookmarks.partition_point(|b| b.tick <= hi);
    &tl.bookmarks[a..b]
}

/// 下一个 ≥ tick 的书签。
pub fn next_bookmark(tl: &Timeline, tick: u64) -> Option<&Bookmark> {
    let i = tl.bookmarks.partition_point(|b| b.tick < tick);
    tl.bookmarks.get(i)
}

/// 上一个 ≤ tick 的书签。
pub fn prev_bookmark(tl: &Timeline, tick: u64) -> Option<&Bookmark> {
    let i = tl.bookmarks.partition_point(|b| b.tick <= tick);
    if i == 0 {
        None
    } else {
        tl.bookmarks.get(i - 1)
    }
}

pub fn bucket_event_count(tl: &Timeline, lo_bucket: usize, hi_bucket: usize) -> u64 {
    let a = lo_bucket.min(tl.event_buckets.len());
    let b = (hi_bucket + 1).min(tl.event_buckets.len());
    if a >= b {
        0
    } else {
        tl.event_buckets[a..b].iter().map(|&x| x as u64).sum()
    }
}

/// 最近关键帧 tick（≤ target）。
pub fn nearest_keyframe_tick(tl: &Timeline, target: u64) -> u64 {
    let ki = tl.keyframes.partition_point(|k| k.tick <= target).saturating_sub(1);
    tl.keyframes[ki].tick
}
