//! 加载管线第 1–4 步：读目录(BFS) → 解析(RON) → 合并 extends/patch → 展开 variants。
//! 解析错误带 file:line:col（ron::SpannedError）；语义错误带 file + entry id + 字段路径 + 修复建议。

use crate::model::*;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Error,
    Warning,
}

#[derive(Clone, Debug)]
pub struct Diag {
    pub level: Level,
    pub code: &'static str,
    pub file: String,
    pub entry: Option<String>,
    pub line: Option<u32>,
    pub col: Option<u32>,
    pub path: String,
    pub message: String,
    pub suggestion: Option<String>,
}

impl Diag {
    pub fn error(code: &'static str, file: &str, entry: Option<&str>, path: &str, message: impl Into<String>) -> Self {
        Diag {
            level: Level::Error,
            code,
            file: file.to_string(),
            entry: entry.map(|s| s.to_string()),
            line: None,
            col: None,
            path: path.to_string(),
            message: message.into(),
            suggestion: None,
        }
    }
    pub fn warning(code: &'static str, file: &str, entry: Option<&str>, path: &str, message: impl Into<String>) -> Self {
        let mut d = Self::error(code, file, entry, path, message);
        d.level = Level::Warning;
        d
    }
    pub fn with_suggestion(mut self, s: impl Into<String>) -> Self {
        self.suggestion = Some(s.into());
        self
    }
    pub fn render(&self) -> String {
        let lvl = match self.level {
            Level::Error => "error",
            Level::Warning => "warn ",
        };
        let loc = match (self.line, self.col) {
            (Some(l), Some(c)) => format!("{}:{}:{}", self.file, l, c),
            (Some(l), None) => format!("{}:{}", self.file, l),
            _ => self.file.clone(),
        };
        let entry = match &self.entry {
            Some(e) => format!(" [{}]", e),
            None => String::new(),
        };
        let hint = match &self.suggestion {
            Some(s) => format!(" | hint: {}", s),
            None => String::new(),
        };
        format!("{}[{}] {}{} @ {}: {}{}", lvl, self.code, loc, entry, self.path, self.message, hint)
    }
}

// ───────────────────────────── 读目录与解析 ─────────────────────────────

/// 广度优先读取目录下所有 .ron 文件（目录按名字排序，文件按名字排序），返回 (相对路径, 内容)。
pub fn read_ron_dir(root: &Path) -> std::io::Result<Vec<(String, String)>> {
    let mut dirs: Vec<PathBuf> = vec![root.to_path_buf()];
    let mut files: Vec<PathBuf> = Vec::new();
    let mut i = 0;
    while i < dirs.len() {
        let d = dirs[i].clone();
        i += 1;
        let mut entries: Vec<PathBuf> = fs::read_dir(&d)?.filter_map(|e| e.ok().map(|e| e.path())).collect();
        entries.sort();
        for p in entries {
            if p.is_dir() {
                dirs.push(p);
            } else if p.extension().and_then(|e| e.to_str()) == Some("ron") {
                files.push(p);
            }
        }
    }
    let mut out = Vec::with_capacity(files.len());
    for p in files {
        let rel = p.strip_prefix(root).unwrap_or(&p).to_string_lossy().replace('\\', "/");
        let text = fs::read_to_string(&p)?;
        out.push((rel, text));
    }
    Ok(out)
}

fn serde_suggestion(msg: &str) -> Option<String> {
    let var_marker = ["unknown variant `", "Unexpected variant named `"].iter().find_map(|m| msg.find(m).map(|p| (p, m.len())));
    if let Some((pos, mlen)) = var_marker {
        let rest = &msg[pos + mlen..];
        let end = rest.find('`')?;
        let bad = &rest[..end];
        if let Some(exp) = rest.find("expected one of ") {
            let tail = &rest[exp + "expected one of ".len()..];
            // 只取到 " instead" / 换行为止，避免把后续错误文本当候选
            let tail = tail.split(" instead").next().unwrap_or(tail);
            let list: Vec<&str> = tail
                .split(|c| c == '`' || c == ',' || c == '\n' || c == ' ')
                .filter(|s| !s.is_empty())
                .collect();
            if let Some(n) = nearest(bad, list.iter().copied()) {
                return Some(format!("未识别的枚举变体 `{bad}`，是否想写 `{n}`？"));
            }
            return Some(format!("未识别的枚举变体 `{bad}`；合法值：{}", list.join("/")));
        }
    }
    let field_marker = ["unknown field `", "Unexpected field named `"].iter().find_map(|m| msg.find(m).map(|p| (p, m.len())));
    if let Some((pos, mlen)) = field_marker {
        let rest = &msg[pos + mlen..];
        let end = rest.find('`')?;
        let bad = &rest[..end];
        let hint = if bad.ends_with('_') || bad.ends_with('s') {
            format!("未知字段 `{bad}`（deny_unknown_fields 已启用）：检查拼写/多余下划线；字段表见 model.rs CreatureDef/RuleDef")
        } else {
            format!("未知字段 `{bad}`：检查拼写，或该字段属于草案但原型未建模（见 README「未覆盖项」）")
        };
        return Some(hint);
    }
    if msg.contains("out of bounds") {
        return Some("整数字面量超出字段类型范围（如 u16 cooldown ≤ 65535、u32 gestation）；极大值请检查是否写错字段".into());
    }
    if let Some(pos) = msg.find("missing field `") {
        let rest = &msg[pos + "missing field `".len()..];
        let end = rest.find('`')?;
        return Some(format!("缺少必填字段 `{}`", &rest[..end]));
    }
    None
}

pub fn parse_diag(file: &str, err: &ron::error::SpannedError, code: &'static str) -> Diag {
    let msg = format!("{}", err.code);
    let suggestion = serde_suggestion(&msg);
    let mut d = Diag::error(code, file, None, "<parse>", format!("RON 解析/serde 失败: {}", msg.replace('\n', " ")));
    d.line = Some(err.position.line as u32);
    d.col = Some(err.position.col as u32);
    d.suggestion = suggestion;
    d
}

/// 解析选项：启用 `implicit_some`，使 `lod_class: Stat` 这类写法直接落到 Option 字段（不必写 Some(...)）。
/// 这是对草案 §2.4 RON 示例的必要妥协：RON 0.8 默认要求显式 `Some(...)`。
pub fn ron_options() -> ron::Options {
    ron::Options::default().with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
}

pub fn parse_creature_file(file: &str, text: &str, diags: &mut Vec<Diag>) -> Option<CreatureDef> {
    match ron_options().from_str::<CreatureDef>(text) {
        Ok(d) => Some(d),
        Err(e) => {
            diags.push(parse_diag(file, &e, "E-PARSE-CREATURE"));
            None
        }
    }
}

pub fn parse_rule_file(file: &str, text: &str, diags: &mut Vec<Diag>) -> Vec<RuleDef> {
    match ron_options().from_str::<RuleFile>(text) {
        Ok(f) => f.rules,
        Err(e) => {
            diags.push(parse_diag(file, &e, "E-PARSE-RULE"));
            Vec::new()
        }
    }
}

pub fn parse_registry(file: &str, text: &str, diags: &mut Vec<Diag>) -> Option<Registry> {
    match ron_options().from_str::<Registry>(text) {
        Ok(r) => Some(r),
        Err(e) => {
            diags.push(parse_diag(file, &e, "E-PARSE-REGISTRY"));
            None
        }
    }
}

// ───────────────────────────── 合并 / 补丁 / 变体 ─────────────────────────────

pub fn union_tags(dst: &mut Vec<String>, src: &[String]) {
    for t in src {
        if !dst.iter().any(|x| x == t) {
            dst.push(t.clone());
        }
    }
}

/// 用 src 覆盖 dst 中“src 有值”的字段（对应草案：子覆盖父、结构体整体替换、列表整体替换）。
/// `variants` 不继承（父的变体只属于父）；`tags` 取并集（Neighborly 语义）。
fn overlay(dst: &mut CreatureDef, src: &CreatureDef) {
    macro_rules! ov {
        ($f:ident) => {
            if src.$f.is_some() {
                dst.$f = src.$f.clone();
            }
        };
    }
    ov!(lod_class);
    ov!(loc);
    ov!(taxonomy);
    ov!(sprite);
    ov!(palette);
    ov!(hp);
    ov!(armor);
    ov!(attack);
    ov!(xp);
    ov!(hunger_rate);
    ov!(thirst_rate);
    ov!(energy_rate);
    ov!(hunger_start);
    ov!(lifespan_days);
    ov!(mature_days);
    ov!(thermo);
    ov!(reproduce);
    ov!(diet);
    ov!(habitat);
    ov!(capacity);
    ov!(prey_of);
    ov!(brain);
    ov!(needs);
    ov!(locomotion);
    ov!(social);
    ov!(migration);
    ov!(perception);
    ov!(faction);
    ov!(temperament);
    ov!(myth);
    ov!(drops);
    ov!(tame);
    ov!(stages);
    ov!(source);
    union_tags(&mut dst.tags, &src.tags);
}

enum NumOp {
    Set(i64),
    Add(i64),
    Mul(Q12),
}

fn apply_num(cur: i64, op: &NumOp) -> i64 {
    match *op {
        NumOp::Set(v) => v,
        NumOp::Add(d) => cur.saturating_add(d),
        NumOp::Mul(f) => ((cur as i128 * f.0 as i128) / 4096) as i64,
    }
}

fn clamp_u32(v: i64) -> u32 {
    v.clamp(0, u32::MAX as i64) as u32
}

fn patch_num(def: &mut CreatureDef, path: &str, op: &NumOp) -> Result<(), String> {
    macro_rules! q12_field {
        ($f:ident, $sub:ident) => {{
            let s = def.$f.as_mut().ok_or_else(|| format!("字段 `{}` 未定义（父链里没有该字段），无法打补丁", stringify!($f)))?;
            s.$sub = Q12(apply_num(s.$sub.0 as i64, op) as i32);
            return Ok(());
        }};
    }
    match path {
        "hp" => {
            let cur = def.hp.ok_or("字段 `hp` 未定义，无法打补丁")?;
            def.hp = Some(clamp_u32(apply_num(cur as i64, op)));
        }
        "locomotion.walk" => q12_field!(locomotion, walk),
        "locomotion.run" => q12_field!(locomotion, run),
        "locomotion.swim" => q12_field!(locomotion, swim),
        "locomotion.fly" => q12_field!(locomotion, fly),
        "locomotion.climb" => q12_field!(locomotion, climb),
        "reproduce.gestation" => {
            let r = def.reproduce.as_mut().ok_or("字段 `reproduce` 未定义，无法打补丁")?;
            r.gestation = clamp_u32(apply_num(r.gestation as i64, op));
        }
        "reproduce.litter.0" => {
            let r = def.reproduce.as_mut().ok_or("字段 `reproduce` 未定义，无法打补丁")?;
            r.litter.0 = apply_num(r.litter.0 as i64, op).clamp(0, 255) as u8;
        }
        "reproduce.litter.1" => {
            let r = def.reproduce.as_mut().ok_or("字段 `reproduce` 未定义，无法打补丁")?;
            r.litter.1 = apply_num(r.litter.1 as i64, op).clamp(0, 255) as u8;
        }
        "capacity.global_cap" => {
            let c = def.capacity.as_mut().ok_or("字段 `capacity` 未定义，无法打补丁")?;
            c.global_cap = clamp_u32(apply_num(c.global_cap as i64, op));
        }
        "perception.sight_cells" => {
            let p = def.perception.as_mut().ok_or("字段 `perception` 未定义，无法打补丁")?;
            p.sight_cells = apply_num(p.sight_cells as i64, op).clamp(0, u16::MAX as i64) as u16;
        }
        "perception.smell" => {
            let p = def.perception.as_mut().ok_or("字段 `perception` 未定义，无法打补丁")?;
            p.smell = Q12(apply_num(p.smell.0 as i64, op) as i32);
        }
        "social.group_size.0" => {
            let s = def.social.as_mut().ok_or("字段 `social` 未定义，无法打补丁")?;
            s.group_size.0 = apply_num(s.group_size.0 as i64, op).clamp(0, 255) as u8;
        }
        "social.group_size.1" => {
            let s = def.social.as_mut().ok_or("字段 `social` 未定义，无法打补丁")?;
            s.group_size.1 = apply_num(s.group_size.1 as i64, op).clamp(0, 255) as u8;
        }
        "social.fear_range" => {
            let s = def.social.as_mut().ok_or("字段 `social` 未定义，无法打补丁")?;
            s.fear_range = apply_num(s.fear_range as i64, op).clamp(0, 255) as u8;
        }
        "temperament.aggression" => {
            let t = def.temperament.as_mut().ok_or("字段 `temperament` 未定义，无法打补丁")?;
            t.aggression = apply_num(t.aggression as i64, op).clamp(-128, 127) as i8;
        }
        "temperament.courage" => {
            let t = def.temperament.as_mut().ok_or("字段 `temperament` 未定义，无法打补丁")?;
            t.courage = Q12(apply_num(t.courage.0 as i64, op) as i32);
        }
        _ => {
            if let Some(ch) = path.strip_prefix("armor.") {
                let a = def.armor.as_mut().ok_or("字段 `armor` 未定义，无法打补丁")?;
                let slot = a.channel_mut(ch).ok_or_else(|| format!("`armor.{ch}` 不是合法护甲通道（bash/pierce/cut/fire/ice/poison/magic/holy）"))?;
                *slot = apply_num(*slot as i64, op).clamp(i16::MIN as i64, i16::MAX as i64) as i16;
                return Ok(());
            }
            if let Some(rest) = path.strip_prefix("attack[") {
                let (idx_s, tail) = rest.split_once("].").ok_or_else(|| format!("补丁路径 `{path}` 语法应为 `attack[<i>].<field>`"))?;
                let idx: usize = idx_s.parse().map_err(|_| format!("补丁路径 `{path}` 的下标不是数字"))?;
                let list = def.attack.as_mut().ok_or("字段 `attack` 未定义，无法打补丁")?;
                let n_attacks = list.len();
                let atk = list.get_mut(idx).ok_or_else(|| format!("attack[{idx}] 越界（当前只有 {n_attacks} 条攻击）"))?;
                match tail {
                    "damage_bonus" => atk.dmg.2 = apply_num(atk.dmg.2 as i64, op).clamp(i16::MIN as i64, i16::MAX as i64) as i16,
                    "cooldown" => atk.cooldown = apply_num(atk.cooldown as i64, op).clamp(0, u16::MAX as i64) as u16,
                    _ => return Err(format!("attack[{idx}] 不支持补丁字段 `{tail}`（可用：damage_bonus、cooldown）")),
                }
                return Ok(());
            }
            return Err(format!("未知补丁路径 `{path}`（数值路径见 model.rs PATCH_NUM_PATHS）"));
        }
    }
    Ok(())
}

fn patch_str(def: &mut CreatureDef, path: &str, value: &str) -> Result<(), String> {
    match path {
        "palette" => def.palette = Some(value.to_string()),
        "sprite" => def.sprite = Some(value.to_string()),
        "faction" => def.faction = Some(value.to_string()),
        "brain.base_state" => {
            let b = def.brain.as_mut().ok_or("字段 `brain` 未定义，无法打补丁")?;
            b.base_state = value.to_string();
        }
        "taxonomy.body_class" => {
            let t = def.taxonomy.as_mut().ok_or("字段 `taxonomy` 未定义，无法打补丁")?;
            t.body_class = BodyClass::from_str(value).ok_or_else(|| format!("`{value}` 不是合法 body_class（tiny/small/medium/large/huge/colossal）"))?;
        }
        "taxonomy.niche" => {
            let t = def.taxonomy.as_mut().ok_or("字段 `taxonomy` 未定义，无法打补丁")?;
            t.niche = match value {
                "Grazer" => Niche::Grazer,
                "Browser" => Niche::Browser,
                "Predator" => Niche::Predator,
                "Apex" => Niche::Apex,
                "Scavenger" => Niche::Scavenger,
                "Parasite" => Niche::Parasite,
                "Symbiont" => Niche::Symbiont,
                "Omnivore" => Niche::Omnivore,
                "FilterFeeder" => Niche::FilterFeeder,
                "Sapient" => Niche::Sapient,
                _ => return Err(format!("`{value}` 不是合法 niche")),
            };
        }
        "taxonomy.sapience" => {
            let t = def.taxonomy.as_mut().ok_or("字段 `taxonomy` 未定义，无法打补丁")?;
            t.sapience = Sapience::from_str(value).ok_or_else(|| format!("`{value}` 不是合法 sapience（Instinct/Smart/Sapient/Divine）"))?;
        }
        "taxonomy.faction_kind" => {
            let t = def.taxonomy.as_mut().ok_or("字段 `taxonomy` 未定义，无法打补丁")?;
            t.faction_kind = FactionKind::from_str(value).ok_or_else(|| format!("`{value}` 不是合法 faction_kind"))?;
        }
        _ => return Err(format!("未知字符串补丁路径 `{path}`（可用：{PATCH_STR_PATHS:?}）")),
    }
    Ok(())
}

pub fn apply_patch(def: &mut CreatureDef, op: &PatchOp) -> Result<(), String> {
    match op {
        PatchOp::ReplaceNum { path, value } => patch_num(def, path, &NumOp::Set(*value)),
        PatchOp::Relative { path, delta } => patch_num(def, path, &NumOp::Add(*delta)),
        PatchOp::Proportional { path, factor } => patch_num(def, path, &NumOp::Mul(*factor)),
        PatchOp::ReplaceStr { path, value } => patch_str(def, path, value),
        PatchOp::Append { path, value } => patch_list(def, path, value, true),
        PatchOp::Delete { path, value } => patch_list(def, path, value, false),
    }
}

fn patch_list(def: &mut CreatureDef, path: &str, value: &str, append: bool) -> Result<(), String> {
    let list = match path {
        "tags" => &mut def.tags,
        "habitat" => def.habitat.as_mut().ok_or("字段 `habitat` 未定义，无法打补丁")?,
        "prey_of" => def.prey_of.as_mut().ok_or("字段 `prey_of` 未定义，无法打补丁")?,
        _ => return Err(format!("未知列表补丁路径 `{path}`（可用：{PATCH_LIST_PATHS:?}）")),
    };
    if append {
        if !list.iter().any(|x| x == value) {
            list.push(value.to_string());
        }
    } else if let Some(pos) = list.iter().position(|x| x == value) {
        list.remove(pos);
    } else {
        return Err(format!("Delete 目标 `{value}` 不在列表 `{path}` 中"));
    }
    Ok(())
}

/// 检查补丁路径是否在可寻址白名单内（校验阶段用，不实际应用）。
pub fn patch_path_valid(op: &PatchOp) -> bool {
    match op {
        PatchOp::ReplaceNum { path, .. } | PatchOp::Relative { path, .. } | PatchOp::Proportional { path, .. } => {
            PATCH_NUM_PATHS.contains(&path.as_str())
                || (path.starts_with("armor.") && ["bash", "pierce", "cut", "fire", "ice", "poison", "magic", "holy"].contains(&&path[6..]))
                || path.starts_with("attack[0].")
                || path.starts_with("attack[1].")
        }
        PatchOp::ReplaceStr { path, .. } => PATCH_STR_PATHS.contains(&path.as_str()),
        PatchOp::Append { path, .. } | PatchOp::Delete { path, .. } => PATCH_LIST_PATHS.contains(&path.as_str()),
    }
}

pub fn patch_path_str(op: &PatchOp) -> &str {
    match op {
        PatchOp::ReplaceNum { path, .. }
        | PatchOp::ReplaceStr { path, .. }
        | PatchOp::Relative { path, .. }
        | PatchOp::Proportional { path, .. }
        | PatchOp::Append { path, .. }
        | PatchOp::Delete { path, .. } => path,
    }
}

// ───────────────────────────── 继承解析 ─────────────────────────────

#[derive(Default)]
pub struct CreatureSet {
    /// 所有已解析定义（含 abstract 模板；不含变体实例）。
    pub defs: Vec<Resolved>,
    /// 具体定义 + 变体实例（校验/引用/索引/生成用）。
    pub concrete: Vec<Resolved>,
    pub by_id: HashMap<String, usize>,
    pub concrete_by_id: HashMap<String, usize>,
    pub duplicates: Vec<String>,
    pub cycles: Vec<Vec<String>>,
}

pub fn resolve_creatures(raw: Vec<(String, CreatureDef)>, diags: &mut Vec<Diag>) -> CreatureSet {
    // 1) 建原始索引，检测重复 id
    let mut raw_by_id: HashMap<String, (String, CreatureDef)> = HashMap::new();
    let mut order: Vec<String> = Vec::new();
    for (file, def) in raw {
        if let Some(_prev) = raw_by_id.get(&def.id) {
            diags.push(
                Diag::error("E-DUP-ID", &file, Some(&def.id), "id", format!("生物 id `{}` 重复定义（另一处见 {}）", def.id, _prev.0))
                    .with_suggestion("每个 CreatureDef 的 id 必须全局唯一；变体请用 variants 展开为 `父id.变体名`"),
            );
            continue;
        }
        order.push(def.id.clone());
        raw_by_id.insert(def.id.clone(), (file, def));
    }

    // 2) 用显式栈做 DFS：检测缺失父与环；同时产出拓扑序
    #[derive(Clone, Copy, PartialEq)]
    enum Color {
        White,
        Gray,
        Black,
    }
    let mut color: HashMap<String, Color> = HashMap::new();
    let mut topo: Vec<String> = Vec::new();
    let mut missing_reported: HashSet<String> = HashSet::new();
    let mut cyclic: HashSet<String> = HashSet::new();
    let mut cycles: Vec<Vec<String>> = Vec::new();

    for start in &order {
        if color.get(start).copied().unwrap_or(Color::White) != Color::White {
            continue;
        }
        // 栈帧：(id, 下一个待访问父下标)
        let mut stack: Vec<(String, usize)> = vec![(start.clone(), 0)];
        color.insert(start.clone(), Color::Gray);
        while let Some((id, idx)) = stack.last().cloned() {
            let parents: Vec<String> = raw_by_id.get(&id).map(|(_, d)| d.extends.clone()).unwrap_or_default();
            if idx < parents.len() {
                stack.last_mut().unwrap().1 = idx + 1;
                let p = &parents[idx];
                if !raw_by_id.contains_key(p) {
                    if missing_reported.insert(format!("{id}->{p}")) {
                        let file = raw_by_id.get(&id).map(|(f, _)| f.clone()).unwrap_or_default();
                        let valid: Vec<&str> = order.iter().filter(|x| raw_by_id.contains_key(*x)).map(|s| s.as_str()).collect();
                        let mut d = Diag::error("E-EXTENDS-MISSING", &file, Some(&id), &format!("extends[{idx}]"), format!("父定义 `{p}` 不存在"));
                        if let Some(n) = nearest(p, valid) {
                            d = d.with_suggestion(format!("是否想写 `{n}`？或先定义 abstract 模板 `{p}`"));
                        } else {
                            d = d.with_suggestion("父定义可跨文件，但必须在同一加载集合内；模板需标注 abstract: true");
                        }
                        diags.push(d);
                    }
                    continue;
                }
                match color.get(p).copied().unwrap_or(Color::White) {
                    Color::White => {
                        color.insert(p.clone(), Color::Gray);
                        stack.push((p.clone(), 0));
                    }
                    Color::Gray => {
                        // 找到环：从栈中 p 的位置截取
                        if let Some(pos) = stack.iter().position(|(s, _)| s == p) {
                            let mut cyc: Vec<String> = stack[pos..].iter().map(|(s, _)| s.clone()).collect();
                            cyc.push(p.clone());
                            for c in &cyc[..cyc.len() - 1] {
                                cyclic.insert(c.clone());
                            }
                            let file = raw_by_id.get(&id).map(|(f, _)| f.clone()).unwrap_or_default();
                            diags.push(
                                Diag::error("E-EXTENDS-CYCLE", &file, Some(&id), "extends", format!("继承环: {}", cyc.join(" → ")))
                                    .with_suggestion("删除环上的某条 extends（至少一个定义必须是 abstract 模板且不再依赖子定义）"),
                            );
                            cycles.push(cyc);
                        }
                    }
                    Color::Black => {}
                }
            } else {
                color.insert(id.clone(), Color::Black);
                stack.pop();
                topo.push(id);
            }
        }
    }

    // 3) 按拓扑序合并（父先于子）
    let mut raw_defs: HashMap<String, CreatureDef> = HashMap::new();
    for id in &topo {
        if cyclic.contains(id) {
            continue;
        }
        let (file, own) = raw_by_id.get(id).cloned().unwrap();
        let mut merged = CreatureDef::default();
        for p in &own.extends {
            if let Some(pd) = raw_defs.get(p) {
                overlay(&mut merged, pd);
            }
        }
        // 子自身字段覆盖：用 overlay 但要保留子自己的 id/abstract/extends 与 variants
        let own_variants = own.variants.clone();
        overlay(&mut merged, &own);
        merged.id = own.id.clone();
        merged.is_abstract = own.is_abstract;
        merged.extends = own.extends.clone();
        merged.variants = own_variants;
        // 应用子自身 patch
        for (i, op) in own.patch.iter().enumerate() {
            if let Err(e) = apply_patch(&mut merged, op) {
                diags.push(
                    Diag::error("E-PATCH-APPLY", &file, Some(&own.id), &format!("patch[{i}] ({})", patch_path_str(op)), e)
                        .with_suggestion("补丁路径必须在 model.rs 的 PATCH_*_PATHS 白名单内，且目标字段在继承后已定义"),
                );
            }
        }
        raw_defs.insert(id.clone(), merged);
    }

    // 4) 展开 variants
    let mut set = CreatureSet { cycles, ..Default::default() };
    for id in &order {
        let Some(def) = raw_defs.get(id).cloned() else { continue };
        let file = raw_by_id.get(id).map(|(f, _)| f.clone()).unwrap_or_default();
        let idx = set.defs.len();
        set.by_id.insert(id.clone(), idx);
        set.defs.push(Resolved {
            id: id.clone(),
            origin: file.clone(),
            is_abstract: def.is_abstract,
            variant_of: None,
            def: def.clone(),
        });
        if def.is_abstract {
            continue;
        }
        let cidx = set.concrete.len();
        set.concrete_by_id.insert(id.clone(), cidx);
        set.concrete.push(Resolved {
            id: id.clone(),
            origin: file.clone(),
            is_abstract: false,
            variant_of: None,
            def: def.clone(),
        });
        let Some(variants) = &def.variants else { continue };
        let mut seen_names: HashSet<&str> = HashSet::new();
        for (vi, v) in variants.iter().enumerate() {
            if !seen_names.insert(v.name.as_str()) {
                diags.push(
                    Diag::error("E-VARIANT-DUP", &file, Some(id), &format!("variants[{vi}].name"), format!("变体名 `{}` 在同一父定义下重复", v.name))
                        .with_suggestion("variants.name 在父定义内必须唯一"),
                );
                continue;
            }
            let vpath = format!("variants[{vi}]");
            if v.name.is_empty() || !v.name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') {
                diags.push(
                    Diag::error("E-VARIANT-NAME", &file, Some(id), &format!("{vpath}.name"), format!("变体名 `{}` 必须是小写 snake_case", v.name))
                        .with_suggestion("例：white、dire、elite、high_elf"),
                );
            }
            let vid = format!("{id}.{}", v.name);
            let mut vdef = def.clone();
            vdef.id = vid.clone();
            vdef.variants = None;
            union_tags(&mut vdef.tags, &v.tags);
            for (pi, op) in v.patch.iter().enumerate() {
                if let Err(e) = apply_patch(&mut vdef, op) {
                    diags.push(
                        Diag::error("E-PATCH-APPLY", &file, Some(&vid), &format!("{vpath}.patch[{pi}] ({})", patch_path_str(op)), e)
                            .with_suggestion("变体补丁只能作用于 model.rs PATCH_*_PATHS 白名单路径，且目标字段在父定义中已定义"),
                    );
                }
            }
            if let Some(prev) = set.concrete_by_id.get(&vid) {
                let _ = prev;
                diags.push(
                    Diag::error("E-DUP-ID", &file, Some(&vid), &vpath, format!("变体展开 id `{vid}` 与已有生物/变体冲突"))
                        .with_suggestion("修改变体名，避免 `父id.变体名` 撞车"),
                );
                continue;
            }
            let ci = set.concrete.len();
            set.concrete_by_id.insert(vid.clone(), ci);
            set.concrete.push(Resolved {
                id: vid,
                origin: file.clone(),
                is_abstract: false,
                variant_of: Some(id.clone()),
                def: vdef,
            });
        }
    }
    // 记录重复（供摘要）
    for (file, def) in raw_by_id.values() {
        let _ = file;
        let _ = def;
    }
    set
}

/// 规则条目：来源文件 + 规则体（校验/索引/报告都带文件名）。
#[derive(Clone, Debug)]
pub struct RuleEntry {
    pub file: String,
    pub rule: RuleDef,
}
