//! 最小确定性序列化（入档）：LOD 档位/迟滞计数/`last_tick`/背景标量全部随存档保存。
//! 纯文本 canonical 格式（字段顺序固定、LE 无关、可校验和），用于验证「切换全部是逻辑状态、入档、可往返」。

use crate::model::{BgState, Group, SimMode};
use crate::rng::fnv1a;

pub const MAGIC: &str = "LODW1";

fn encode_one(g: &Group) -> String {
    format!(
        "{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
        g.id,
        g.pop,
        g.pop_acc,
        g.food,
        g.mood,
        g.housing,
        g.land_cap,
        g.r_q12,
        g.food_cap,
        g.last_tick,
        g.mode.to_u8(),
        g.dirty as u8,
        g.revision,
        g.streak_hot,
        g.streak_cold,
        g.focus as u8
    )
}

fn parse_one(line: &str) -> Option<Group> {
    let t: Vec<&str> = line.split_whitespace().collect();
    if t.len() != 16 {
        return None;
    }
    let p = |i: usize| -> Option<i64> { t[i].parse::<i64>().ok() };
    let id = u32::try_from(p(0)?).ok()?;
    let pop = i32::try_from(p(1)?).ok()?;
    let pop_acc = i32::try_from(p(2)?).ok()?;
    let food = p(3)?;
    let mood = i16::try_from(p(4)?).ok()?;
    let housing = i32::try_from(p(5)?).ok()?;
    let land_cap = i32::try_from(p(6)?).ok()?;
    let r_q12 = i32::try_from(p(7)?).ok()?;
    let food_cap = p(8)?;
    let last_tick = u64::try_from(p(9)?).ok()?;
    let mode = SimMode::from_u8(u8::try_from(p(10)?).ok()?)?;
    let dirty = u8::try_from(p(11)?).ok()? != 0;
    let revision = u32::try_from(p(12)?).ok()?;
    let streak_hot = u8::try_from(p(13)?).ok()?;
    let streak_cold = u8::try_from(p(14)?).ok()?;
    let focus = u8::try_from(p(15)?).ok()? != 0;
    Some(Group {
        id,
        pop,
        pop_acc,
        food,
        mood,
        housing,
        land_cap,
        r_q12,
        food_cap,
        last_tick,
        mode,
        dirty,
        revision,
        streak_hot,
        streak_cold,
        focus,
    })
}

/// 编码单个 group（单行，无校验和）。
pub fn encode_group(g: &Group) -> String {
    encode_one(g)
}

/// 解码单个 group（单行）。
pub fn decode_group(line: &str) -> Option<Group> {
    parse_one(line.trim())
}

/// 编码整个世界：`MAGIC n` 头 + n 行 + `# fnv1a <hex>` 尾校验（覆盖头与所有行）。
pub fn encode_world(gs: &[Group]) -> String {
    let mut body = String::with_capacity(gs.len() * 64 + 32);
    body.push_str(MAGIC);
    body.push(' ');
    body.push_str(&gs.len().to_string());
    body.push('\n');
    for g in gs {
        body.push_str(&encode_one(g));
        body.push('\n');
    }
    let sum = fnv1a(body.as_bytes());
    body.push_str(&format!("# fnv1a {:016x}\n", sum));
    body
}

/// 解码整个世界并校验尾部 FNV-1a；任何格式/校验失败返回 `None`。
pub fn decode_world(s: &str) -> Option<Vec<Group>> {
    let marker = "# fnv1a ";
    let pos = s.rfind(marker)?;
    let body = &s[..pos];
    let sum_txt = s[pos + marker.len()..].trim();
    let expect = u64::from_str_radix(sum_txt, 16).ok()?;
    if fnv1a(body.as_bytes()) != expect {
        return None;
    }
    let mut lines = body.lines();
    let header: Vec<&str> = lines.next()?.split_whitespace().collect();
    if header.len() != 2 || header[0] != MAGIC {
        return None;
    }
    let n: usize = header[1].parse().ok()?;
    let mut out = Vec::with_capacity(n);
    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        out.push(parse_one(line)?);
    }
    if out.len() != n {
        return None;
    }
    Some(out)
}

/// 背景态标量编码（rtsim 表口径：仅少量标量）。
pub fn encode_bg(bg: &BgState) -> String {
    format!("BG1 {} {} {} {} {}", bg.id, bg.pop_q12, bg.food, bg.mood, bg.last_tick)
}

pub fn decode_bg(s: &str) -> Option<BgState> {
    let t: Vec<&str> = s.split_whitespace().collect();
    if t.len() != 6 || t[0] != "BG1" {
        return None;
    }
    Some(BgState {
        id: t[1].parse().ok()?,
        pop_q12: t[2].parse().ok()?,
        food: t[3].parse().ok()?,
        mood: t[4].parse().ok()?,
        last_tick: t[5].parse().ok()?,
    })
}
