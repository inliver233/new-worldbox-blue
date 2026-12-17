//! 加载管线编排：解析 → 合并/展开 → 校验 → 建索引。基准与 CLI 共用。

use crate::index::Index;
use crate::loader::{
    parse_creature_file, parse_registry, parse_rule_file, read_ron_dir, resolve_creatures, CreatureSet, Diag, RuleEntry,
};
use crate::model::*;
use crate::validate::validate_all;
use std::path::Path;
use std::time::{Duration, Instant};

pub struct ParsedFiles {
    pub registry: Option<Registry>,
    pub creature_raw: Vec<(String, CreatureDef)>,
    pub rules: Vec<RuleEntry>,
    pub diags: Vec<Diag>,
    pub io_time: Duration,
    pub parse_time: Duration,
    pub bytes: u64,
    pub n_creature_files: usize,
    pub n_rule_files: usize,
}

/// 从内存中的文本集合解析（基准用；文本已读入内存时 io_time 另行计时）。
pub fn parse_texts(
    reg_file: (&str, &str),
    creature_texts: &[(String, String)],
    rule_texts: &[(String, String)],
) -> ParsedFiles {
    let mut diags = Vec::new();
    let mut bytes = reg_file.1.len() as u64;
    let t0 = Instant::now();
    let registry = parse_registry(reg_file.0, reg_file.1, &mut diags);
    let mut creature_raw = Vec::new();
    for (f, t) in creature_texts {
        bytes += t.len() as u64;
        if let Some(d) = parse_creature_file(f, t, &mut diags) {
            creature_raw.push((f.clone(), d));
        }
    }
    let mut rules = Vec::new();
    for (f, t) in rule_texts {
        bytes += t.len() as u64;
        for rule in parse_rule_file(f, t, &mut diags) {
            rules.push(RuleEntry { file: f.clone(), rule });
        }
    }
    let parse_time = t0.elapsed();
    ParsedFiles {
        registry,
        creature_raw,
        rules,
        diags,
        io_time: Duration::ZERO,
        parse_time,
        bytes,
        n_creature_files: creature_texts.len(),
        n_rule_files: rule_texts.len(),
    }
}

/// 从磁盘目录读取并解析（io_time 单独计时；parse_time 只计 RON 反序列化）。
pub fn read_and_parse_dir(root: &Path) -> std::io::Result<ParsedFiles> {
    let reg_path = root.join("registry.ron");
    let reg_text = std::fs::read_to_string(&reg_path)?;
    let t_io = Instant::now();
    let creatures = read_ron_dir(&root.join("creatures")).unwrap_or_default();
    let rules = read_ron_dir(&root.join("rules")).unwrap_or_default();
    let io_time = t_io.elapsed();
    let mut p = parse_texts(("registry.ron", &reg_text), &creatures, &rules);
    p.io_time = io_time;
    Ok(p)
}

pub struct Loaded {
    pub reg: Registry,
    pub reg_idx: RegIdx,
    pub creatures: CreatureSet,
    pub rules: Vec<RuleEntry>,
    pub index: Index,
    pub diags: Vec<Diag>,
    pub bytes: u64,
    pub resolve_time: Duration,
    pub validate_time: Duration,
    pub index_time: Duration,
}

/// 第 2–5 步：合并/展开 → 校验 → 建索引（不在此处丢弃带错误的条目，尽量一次报全）。
pub fn finish(p: ParsedFiles) -> Loaded {
    let mut diags = p.diags;
    let reg = p.registry.unwrap_or_default();
    let reg_idx = RegIdx::build(&reg);
    let t = Instant::now();
    let creatures = resolve_creatures(p.creature_raw, &mut diags);
    let resolve_time = t.elapsed();
    let rules = p.rules;
    let t = Instant::now();
    validate_all(&creatures, &rules, &reg, &reg_idx, &mut diags);
    let validate_time = t.elapsed();
    let t = Instant::now();
    let index = Index::build(&rules, &reg_idx);
    let index_time = t.elapsed();
    Loaded { reg, reg_idx, creatures, rules, index, diags, bytes: p.bytes, resolve_time, validate_time, index_time }
}

/// 便捷：校验时不建索引（错误演示用）。
pub fn finish_no_index(p: ParsedFiles) -> (Registry, RegIdx, CreatureSet, Vec<RuleEntry>, Vec<Diag>) {
    let mut diags = p.diags;
    let reg = p.registry.unwrap_or_default();
    let reg_idx = RegIdx::build(&reg);
    let creatures = resolve_creatures(p.creature_raw, &mut diags);
    let rules = p.rules;
    validate_all(&creatures, &rules, &reg, &reg_idx, &mut diags);
    (reg, reg_idx, creatures, rules, diags)
}
