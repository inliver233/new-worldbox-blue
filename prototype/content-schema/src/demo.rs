//! 错误演示：对 `data/invalid/` 下的故意错误样本运行同一套解析/校验器，验证诊断质量
//! （解析/serde 错误带 file:line:col；语义/引用错误带 file + entry id + 字段路径 + 修复建议）。

use crate::loader::{parse_creature_file, parse_rule_file, read_ron_dir, resolve_creatures, Diag, RuleEntry};
use crate::pipeline;
use crate::validate::{source_kind, validate_creature, validate_rule, CheckCtx, SourceKind};
use std::collections::HashMap;
use std::path::Path;

pub fn collect_invalid_diags(data_dir: &Path) -> Vec<Diag> {
    let invalid_dir = data_dir.join("invalid");
    let main = pipeline::finish(pipeline::read_and_parse_dir(data_dir).expect("main data dir must load"));
    let mut diags: Vec<Diag> = Vec::new();

    // 1) 故意写错的生物定义：与主数据集（模板/生物）一起解析合并，只报告来源为 invalid/ 的条目
    let mut raw = Vec::new();
    for (f, t) in read_ron_dir(&data_dir.join("creatures")).unwrap_or_default() {
        if let Some(d) = parse_creature_file(&format!("creatures/{f}"), &t, &mut Vec::new()) {
            raw.push((format!("creatures/{f}"), d));
        }
    }
    let files = read_ron_dir(&invalid_dir.join("creatures")).unwrap_or_default();
    for (f, t) in &files {
        let label = format!("invalid/creatures/{f}");
        if let Some(d) = parse_creature_file(&label, t, &mut diags) {
            raw.push((label, d));
        }
    }
    let combined = resolve_creatures(raw, &mut diags);
    let ctx = CheckCtx {
        reg: &main.reg,
        idx: &main.reg_idx,
        species: &combined.concrete_by_id,
        all_creatures: &combined.by_id,
    };
    for r in &combined.concrete {
        if r.origin.starts_with("invalid/") && r.variant_of.is_none() {
            validate_creature(r, &ctx, &mut diags);
        }
    }

    // 2) 故意写错的规则（引用主数据集的合法生物/注册表）
    let rfiles = read_ron_dir(&invalid_dir.join("rules")).unwrap_or_default();
    let mut rules: Vec<RuleEntry> = Vec::new();
    for (f, t) in &rfiles {
        let label = format!("invalid/rules/{f}");
        for rule in parse_rule_file(&label, t, &mut diags) {
            rules.push(RuleEntry { file: label.clone(), rule });
        }
    }
    let mut kinds: HashMap<String, SourceKind> = HashMap::new();
    for e in &main.rules {
        kinds.insert(e.rule.id.clone(), source_kind(&e.rule.source));
    }
    for e in &rules {
        if kinds.contains_key(&e.rule.id) {
            diags.push(
                Diag::error("E-DUP-ID", &e.file, Some(&e.rule.id), "id", format!("规则 id `{}` 重复定义", e.rule.id))
                    .with_suggestion("规则 id 必须全局唯一（事件/账本会写 rule_id 以便可解释）"),
            );
        } else {
            kinds.insert(e.rule.id.clone(), source_kind(&e.rule.source));
        }
    }
    for e in &rules {
        validate_rule(e, &ctx, &kinds, &mut diags);
    }
    diags
}
