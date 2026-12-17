//! `.wbd` 风格证据包（原型 JSON 摘要；生产为 zip：meta.json/a.state/b.state/sync_ring.jsonl/
//! commands.bin/hash_reports.jsonl/perf.json，见 12 §10.3、23 §2.3）。

use std::collections::VecDeque;

use crate::world::{Command, Hash128, PART_NAMES, part_names_from_mask};

pub const SYNC_RING_CAP: usize = 64;
pub const CMD_TAIL_CAP: usize = 64;
pub const HASH_REPORT_TAIL_CAP: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimeState {
    pub paused: bool,
    pub speed: u8,
}

impl Default for TimeState {
    fn default() -> Self {
        TimeState {
            paused: false,
            speed: 1,
        }
    }
}

#[derive(Clone, Debug)]
pub struct SyncRingEntry {
    pub tick: u64,
    pub cmd_seqs: Vec<u64>,
    /// 本 tick 发布事实的 (kind,id) 摘要（原型：由本 tick 命令 seq 与 tick 派生）。
    pub fact_digest: u64,
}

impl SyncRingEntry {
    pub fn new(tick: u64, cmd_seqs: Vec<u64>) -> Self {
        let mut d = 0xcbf2_9ce4_8422_2325u64;
        d ^= tick;
        d = d.wrapping_mul(0x1000_0000_01b3);
        for s in &cmd_seqs {
            d ^= *s;
            d = d.wrapping_mul(0x1000_0000_01b3);
        }
        SyncRingEntry {
            tick,
            cmd_seqs,
            fact_digest: d,
        }
    }
}

#[derive(Clone, Debug)]
pub struct DesyncEvent {
    pub tick: u64,
    pub peer: u32,
    pub detected_by: &'static str,
    pub reason: &'static str,
    pub expected: Hash128,
    pub got: Hash128,
    pub diff_parts: Vec<usize>,
    pub diff_mask: u32,
}

pub struct WbdInput<'a> {
    pub world_id: u64,
    pub seed: u64,
    pub tick: u64,
    pub peer: u32,
    pub detected_by: &'a str,
    pub reason: &'a str,
    pub expected: Hash128,
    pub got: Hash128,
    pub diff_parts: &'a [usize],
    pub sync_ring: &'a VecDeque<SyncRingEntry>,
    pub commands_tail: &'a [Command],
    pub hash_reports_tail: &'a [(u64, Hash128)],
    pub world_hash_us: f64,
    pub parts_hash_us: f64,
}

fn issuer_str(c: &Command) -> String {
    match c.issuer {
        crate::world::Issuer::Host => "Host".to_string(),
        crate::world::Issuer::Player(p) => format!("Player({})", p),
    }
}

fn cmd_json(c: &Command) -> String {
    let (kind, detail) = match &c.kind {
        crate::world::CommandKind::SetCell { x, y, value } => {
            ("SetCell", format!("\"x\":{},\"y\":{},\"value\":{}", x, y, value))
        }
        crate::world::CommandKind::Spawn { x, y, pop, energy } => (
            "Spawn",
            format!("\"x\":{},\"y\":{},\"pop\":{},\"energy\":{}", x, y, pop, energy),
        ),
        crate::world::CommandKind::Nudge { unit, dx, dy } => (
            "Nudge",
            format!("\"unit\":{},\"dx\":{},\"dy\":{}", unit, dx, dy),
        ),
    };
    format!(
        "{{\"seq\":{},\"commit_tick\":{},\"issuer\":\"{}\",\"client_seq\":{},\"kind\":\"{}\",{}}}",
        c.seq,
        c.commit_tick,
        issuer_str(c),
        c.client_seq,
        kind,
        detail
    )
}

/// 生成 `.wbd` 风格 JSON 摘要（手写 JSON，无外部依赖）。
pub fn wbd_to_json(i: &WbdInput) -> String {
    let mut s = String::with_capacity(4096);
    s.push_str("{\n");
    s.push_str("  \"proto\": \"wbd-proto-1\",\n");
    s.push_str(&format!("  \"world_id\": {},\n", i.world_id));
    s.push_str(&format!("  \"seed\": {},\n", i.seed));
    s.push_str(&format!("  \"tick\": {},\n", i.tick));
    s.push_str(&format!("  \"peer\": {},\n", i.peer));
    s.push_str(&format!("  \"detected_by\": \"{}\",\n", i.detected_by));
    s.push_str(&format!("  \"reason\": \"{}\",\n", i.reason));
    s.push_str(&format!("  \"expected_hash\": \"{}\",\n", i.expected.to_hex()));
    s.push_str(&format!("  \"got_hash\": \"{}\",\n", i.got.to_hex()));
    let names: Vec<String> = i
        .diff_parts
        .iter()
        .map(|&p| format!("\"{}\"", PART_NAMES.get(p).copied().unwrap_or("?")))
        .collect();
    s.push_str(&format!("  \"diff_parts\": [{}],\n", names.join(",")));
    // sync_ring
    s.push_str("  \"sync_ring\": [\n");
    let n = i.sync_ring.len();
    for (k, e) in i.sync_ring.iter().enumerate() {
        let seqs: Vec<String> = e.cmd_seqs.iter().map(|x| x.to_string()).collect();
        s.push_str(&format!(
            "    {{\"tick\":{},\"cmd_seqs\":[{}],\"fact_digest\":\"{:016x}\"}}{}\n",
            e.tick,
            seqs.join(","),
            e.fact_digest,
            if k + 1 < n { "," } else { "" }
        ));
    }
    s.push_str("  ],\n");
    // commands_tail
    s.push_str("  \"commands_tail\": [\n");
    let m = i.commands_tail.len();
    for (k, c) in i.commands_tail.iter().enumerate() {
        s.push_str(&format!(
            "    {}{}\n",
            cmd_json(c),
            if k + 1 < m { "," } else { "" }
        ));
    }
    s.push_str("  ],\n");
    // hash_reports_tail
    s.push_str("  \"hash_reports\": [\n");
    let h = i.hash_reports_tail.len();
    for (k, (tick, hsh)) in i.hash_reports_tail.iter().enumerate() {
        s.push_str(&format!(
            "    {{\"tick\":{},\"hash\":\"{}\"}}{}\n",
            tick,
            hsh.to_hex(),
            if k + 1 < h { "," } else { "" }
        ));
    }
    s.push_str("  ],\n");
    s.push_str(&format!(
        "  \"perf\": {{\"world_hash_us\": {:.3}, \"parts_hash_us\": {:.3}}},\n",
        i.world_hash_us, i.parts_hash_us
    ));
    s.push_str("  \"note\": \"prototype JSON summary; production .wbd zip has a.state/b.state/sync_ring.jsonl/commands.bin/hash_reports.jsonl/perf.json (12 §10.3, 23 §2.3)\"\n");
    s.push_str("}\n");
    s
}

pub fn part_names(mask: u32) -> Vec<&'static str> {
    part_names_from_mask(mask)
}
