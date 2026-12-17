use content_schema::demo;
use content_schema::generator;
use content_schema::index::{match_event, TagMask};
use content_schema::loader::{parse_creature_file, resolve_creatures, Diag, Level};
use content_schema::model::*;
use content_schema::pipeline::{self, Loaded};
use content_schema::smoke;
use std::collections::HashSet;
use std::path::Path;

fn load_main() -> Loaded {
    pipeline::finish(pipeline::read_and_parse_dir(Path::new("data")).expect("read data/"))
}

fn find<'a>(l: &'a Loaded, id: &str) -> &'a Resolved {
    let i = *l.creatures.concrete_by_id.get(id).unwrap_or_else(|| panic!("missing {id}"));
    &l.creatures.concrete[i]
}

#[test]
fn handwritten_data_validates_clean_and_covers_required_matrix() {
    let l = load_main();
    let errs: Vec<&Diag> = l.diags.iter().filter(|d| d.level == Level::Error).collect();
    let warns: Vec<&Diag> = l.diags.iter().filter(|d| d.level == Level::Warning).collect();
    assert!(errs.is_empty(), "unexpected errors: {:?}", errs.iter().map(|d| d.render()).collect::<Vec<_>>());
    assert!(warns.is_empty(), "unexpected warnings: {:?}", warns.iter().map(|d| d.render()).collect::<Vec<_>>());

    let n_abstract = l.creatures.defs.iter().filter(|d| d.is_abstract).count();
    let n_variants = l.creatures.concrete.iter().filter(|d| d.variant_of.is_some()).count();
    let n_base = l.creatures.concrete.len() - n_variants;
    assert_eq!(l.creatures.defs.len(), 53);
    assert_eq!(n_abstract, 8);
    assert_eq!(l.creatures.concrete.len(), 64);
    assert!(n_base >= 30, "need >=30 handwritten base CreatureDefs, got {n_base}");
    assert!(n_variants >= 10, "need variant instances, got {n_variants}");
    assert_eq!(l.rules.len(), 29);

    // LOD 0–3 全覆盖
    let lods: HashSet<String> = l.creatures.concrete.iter().map(|r| format!("{:?}", r.def.lod_class.unwrap())).collect();
    for want in ["Stat", "Herd", "Individual", "Hero"] {
        assert!(lods.contains(want), "missing LOD class {want}; got {lods:?}");
    }
    // 神话层级 0–4 全覆盖
    let tiers: HashSet<u8> = l.creatures.concrete.iter().filter_map(|r| r.def.taxonomy.map(|t| t.myth_tier)).collect();
    for t in 0..=4u8 {
        assert!(tiers.contains(&t), "missing myth_tier {t}");
    }
    // 至少一个多继承定义
    assert!(l.creatures.defs.iter().any(|d| d.def.extends.len() >= 2));
    // 规则 source 三类 + 模板均存在
    let kinds: HashSet<&'static str> = l.rules.iter().map(|e| smoke::source_tag(&e.rule.source)).collect();
    for k in ["Handwritten", "Template", "Derived", "Variant"] {
        assert!(kinds.contains(k), "missing rule source kind {k}");
    }
}

#[test]
fn inheritance_variants_and_patches_work() {
    let l = load_main();
    // 继承：狼从捕食者模板继承 mammal/carnivore 标签与本地化默认
    let wolf = find(&l, "wolf_grey");
    assert!(wolf.def.tags.contains(&"mammal".to_string()));
    assert!(wolf.def.tags.contains(&"pack".to_string()));
    assert_eq!(wolf.def.hp, Some(45));

    // 变体展开：wolf_grey.white 覆盖 hp/palette，标签并集
    let white = find(&l, "wolf_grey.white");
    assert_eq!(white.variant_of.as_deref(), Some("wolf_grey"));
    assert_eq!(white.def.hp, Some(40));
    assert_eq!(white.def.palette.as_deref(), Some("white"));
    assert!(white.def.tags.contains(&"rare".to_string()));
    assert!(white.def.tags.contains(&"mammal".to_string()));

    // 变体相对补丁 + 字符串补丁：dire hp=45+40=85，体型 Small→Large
    let dire = find(&l, "wolf_grey.dire");
    assert_eq!(dire.def.hp, Some(85));
    assert_eq!(dire.def.taxonomy.unwrap().body_class, BodyClass::Large);
    assert_eq!(dire.def.attack.as_ref().unwrap()[0].dmg.2, 6); // 狼自身重定义 bite bonus=3，再加 3

    // Delete 补丁：鱼群从食草模板继承了 mammal/ground，被 patch 移除
    let fish = find(&l, "fish_school");
    assert!(!fish.def.tags.contains(&"mammal".to_string()));
    assert!(!fish.def.tags.contains(&"ground".to_string()));
    assert!(fish.def.tags.contains(&"herbivore".to_string())); // 未被删除的父标签保留
    assert!(fish.def.tags.contains(&"fish".to_string()));

    // 多继承：bone_dragon = tpl_mythic_base + tpl_undead_base，子覆盖 hp/taxonomy
    let bd = find(&l, "bone_dragon");
    assert_eq!(bd.def.hp, Some(1900));
    assert!(bd.def.tags.contains(&"mythic".to_string()));
    assert!(bd.def.tags.contains(&"undead".to_string()));
    assert_eq!(bd.def.taxonomy.unwrap().myth_tier, 3);
    assert_eq!(bd.def.taxonomy.unwrap().faction_kind, FactionKind::Undead);
    // 变体的数值补丁与字符串补丁
    let frost = find(&l, "bone_dragon.frost");
    assert_eq!(frost.def.hp, Some(2200));
    assert_eq!(frost.def.armor.as_ref().unwrap().ice, 60);
    // Proportional 补丁：roc.storm 的 fly = 3.8 * 1.2
    let storm = find(&l, "roc.storm");
    let fly = storm.def.locomotion.as_ref().unwrap().fly;
    assert!((fly.as_f64() - 3.8 * 1.2).abs() < 0.01, "fly={fly}");
    // reindeer.tundra 的 Relative hp +15
    assert_eq!(find(&l, "reindeer.tundra").def.hp, Some(90));
}

#[test]
fn cycle_and_missing_parent_are_reported_not_panicking() {
    let mut diags = Vec::new();
    let a = parse_creature_file("a.ron", r#"CreatureDef(id: "a", extends: ["b"], tags: ["mammal"])"#, &mut diags).unwrap();
    let b = parse_creature_file("b.ron", r#"CreatureDef(id: "b", extends: ["a"], tags: ["mammal"])"#, &mut diags).unwrap();
    let c = parse_creature_file("c.ron", r#"CreatureDef(id: "c", extends: ["nope"], tags: ["mammal"])"#, &mut Vec::new()).unwrap();
    let set = resolve_creatures(vec![("a.ron".into(), a), ("b.ron".into(), b), ("c.ron".into(), c)], &mut diags);
    let codes: HashSet<&str> = diags.iter().map(|d| d.code).collect();
    assert!(codes.contains("E-EXTENDS-CYCLE"), "diags: {:?}", diags.iter().map(|d| d.render()).collect::<Vec<_>>());
    assert!(codes.contains("E-EXTENDS-MISSING"));
    assert!(!set.cycles.is_empty());
    // 环上的定义不进入 resolved concrete
    assert!(set.concrete_by_id.get("a").is_none());
}

#[test]
fn parse_error_carries_file_line_col_and_suggestion() {
    let text = std::fs::read_to_string("data/invalid/creatures/bad_enum.ron").unwrap();
    let mut diags = Vec::new();
    assert!(parse_creature_file("bad_enum.ron", &text, &mut diags).is_none());
    let d = &diags[0];
    assert_eq!(d.code, "E-PARSE-CREATURE");
    assert_eq!(d.file, "bad_enum.ron");
    assert_eq!(d.line, Some(6));
    assert_eq!(d.col, Some(28));
    let hint = d.suggestion.clone().unwrap_or_default();
    assert!(hint.contains("Predator"), "hint={hint}, msg={}", d.message);
    // 行号确实指向 niche 那一行
    let line6 = text.lines().nth(5).unwrap();
    assert!(line6.contains("niche: Predatr"), "line6={line6}");
}

#[test]
fn invalid_fixture_diagnostics_cover_required_classes() {
    let diags = demo::collect_invalid_diags(Path::new("data"));
    let by_code = |code: &str| diags.iter().filter(|d| d.code == code).count();
    for code in [
        "E-PARSE-CREATURE",
        "E-EXTENDS-CYCLE",
        "E-EXTENDS-MISSING",
        "E-PATCH-APPLY",
        "E-PATCH-PATH",
        "E-VARIANT-NAME",
        "E-RANGE",
        "E-REF-TAG",
        "E-REF-BIOME",
        "E-REF-SPECIES",
        "E-REF-STATUS",
        "E-REF-FORAGE",
        "E-REF-EVENT",
        "E-REF-RULE-TEMPLATE",
        "E-RULE-CONST",
        "E-RULE-DOUBLE-NEG",
        "E-RULE-EMPTY",
        "E-REQUIRED",
        "E-DUP-ID",
        "E-STAGE-COVER",
        "E-ID-FORMAT",
        "E-LOC",
    ] {
        assert!(by_code(code) > 0, "expected diagnostic code {code}; got codes {:?}", {
            let mut c: Vec<&str> = diags.iter().map(|d| d.code).collect();
            c.sort();
            c.dedup();
            c
        });
    }
    // 每条错误至少有 修复建议 或 行:列
    for d in &diags {
        if d.level == Level::Error {
            assert!(
                d.suggestion.is_some() || (d.line.is_some() && d.col.is_some()),
                "error without hint or line:col: {}",
                d.render()
            );
        }
    }
    // 解析错误必须有 行:列
    for d in diags.iter().filter(|d| d.code.starts_with("E-PARSE")) {
        assert!(d.line.is_some() && d.col.is_some(), "parse error without position: {}", d.render());
    }
    // 若干条已有“最近合法值”建议
    let rendered: Vec<String> = diags.iter().map(|d| d.render()).collect();
    for needle in ["是否想写 `Predator`", "是否想写 `deer`", "是否想写 `carnivore`", "是否想写 `damaged`", "是否想写 `wolf_grey`", "是否想写 `tpl_grazer_base`"] {
        assert!(rendered.iter().any(|r| r.contains(needle)), "missing suggestion {needle}");
    }
    // 语义错误带条目 ID + 字段路径（渲染文本包含 [id] @ path）
    let rule_err = diags.iter().find(|d| d.file.contains("bad_rules.ron") && d.code == "E-REF-TAG").unwrap();
    assert_eq!(rule_err.entry.as_deref(), Some("r_bad_trigger"));
    assert_eq!(rule_err.path, "when.All[0].Tag");
}

#[test]
fn q12_fixed_point_roundtrip() {
    assert_eq!(Q12::from_f64(0.8).unwrap(), Q12(3277));
    assert_eq!(Q12::from_f64(0.0).unwrap(), Q12(0));
    assert_eq!(Q12::from_f64(1.0).unwrap(), Q12(4096));
    let q = Q12(3277);
    let s = ron::ser::to_string(&q).unwrap();
    let back: Q12 = ron::from_str(&s).unwrap();
    assert_eq!(back, q);
    // RON 里的十进制小数解析为 Q12 整数
    let rule: RuleDef = ron::Options::default()
        .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
        .from_str(r#"RuleDef(id: "r_x", on: Contact, when: Tag("mammal"), then: [NoOp], priority: 0, weight: 0.8, cooldown: 0, source: Handwritten)"#)
        .unwrap();
    assert_eq!(rule.weight, Q12(3277));
}

#[test]
fn index_is_frozen_in_priority_order_and_tick_rules_are_separate() {
    let l = load_main();
    let idx = &l.index;
    assert_eq!(idx.n_event_rules + idx.n_tick_rules + idx.n_other_rules, l.rules.len());
    assert!(!idx.ev_index.contains_key("tick"));
    assert!(idx.periodic.len() >= 4);
    let check = |list: &Vec<u32>| {
        for w in list.windows(2) {
            let (a, b) = (&l.rules[w[0] as usize].rule, &l.rules[w[1] as usize].rule);
            assert!(a.priority > b.priority || (a.priority == b.priority && a.id < b.id), "bad order: {}({}) before {}({})", a.id, a.priority, b.id, b.priority);
        }
    };
    for list in idx.ev_index.values() {
        check(list);
    }
    for (_, list) in &idx.periodic {
        check(list);
    }
    for list in idx.tag_index_subject.iter().chain(idx.tag_index_target.iter()) {
        check(list);
    }
    // 标签倒排确实包含 r_pack_hunt_large 在 pack / predator 上
    let pack_bit = l.reg_idx.tag_bit("pack").unwrap();
    let need = idx.need_subject.iter().position(|m| (m.0 & pack_bit) != 0).unwrap();
    assert!(idx.tag_index_subject[l.reg_idx.tags["pack"] as usize].contains(&(need as u32)));
    // 掩码覆盖：r_pack_hunt_large 需要 subject 的 pack 与 predator
    let r = l.rules.iter().position(|e| e.rule.id == "r_pack_hunt_large").unwrap() as u32;
    let pred_bit = l.reg_idx.tag_bit("predator").unwrap();
    assert!(idx.need_subject[r as usize].contains_all(TagMask(pack_bit)));
    assert!(idx.need_subject[r as usize].contains_all(TagMask(pred_bit)));
    // target 侧掩码：R-03 要求 Other 有 large_prey
    let lp = l.reg_idx.tag_bit("large_prey").unwrap();
    assert!(idx.need_target[r as usize].contains_all(TagMask(lp)));
}

#[test]
fn smoke_scenarios_hit_expected_rules() {
    let l = load_main();
    let res = smoke::run_smoke(&l, 5);
    assert_eq!(res.len(), 5);
    let has = |i: usize, id: &str| res[i].top.iter().any(|(rid, _, _, _)| rid == id);
    assert!(has(0, "r_pack_hunt_large"), "scenario 1: {:?}", res[0].top);
    assert!(has(0, "r_fire_fear"));
    assert!(has(1, "r_fire_elemental_water"));
    assert!(!has(1, "r_holy_vs_undead"));
    assert!(has(2, "r_holy_vs_undead"));
    assert!(has(3, "r_zombie_grapple") || has(3, "r_spread_plague_contact"), "scenario 4: {:?}", res[3].top);
    assert!(has(4, "r_dragon_breath_ignite"));
    // 排序：prio 降序，同 prio rule_id 升序
    for r in &res {
        for w in r.top.windows(2) {
            assert!(w[0].1 > w[1].1 || (w[0].1 == w[1].1 && w[0].0 < w[1].0));
        }
    }
}

#[test]
fn matching_is_deterministic() {
    let l = load_main();
    let sc = smoke::scenarios(&l);
    let q = &sc[0].ctx;
    let a = match_event(&l.index, &l.rules, q, &l.reg_idx, 5, 0x1234);
    let b = match_event(&l.index, &l.rules, q, &l.reg_idx, 5, 0x1234);
    assert_eq!(a.0, b.0);
    assert_eq!(a.1.matched_before_topk, b.1.matched_before_topk);
    // 不同上下文产生不同候选（不是常量）
    let c = match_event(&l.index, &l.rules, &sc[2].ctx, &l.reg_idx, 5, 0x1234);
    assert_ne!(a.0, c.0);
}

#[test]
fn generator_small_and_full_scale_validate_clean() {
    let main = load_main();
    let reg = main.reg.clone();
    for (n, m) in [(60usize, 120usize), (500, 5000)] {
        let g = generator::generate(&reg, n, m, 20261217);
        assert_eq!(g.creature_files.len(), n);
        assert_eq!(g.n_rules, m);
        let reg_text = generator::serialize_ron(&reg);
        let p = pipeline::parse_texts(("registry.ron", &reg_text), &g.creature_files, &g.rule_files);
        let parse_diags: Vec<String> = p.diags.iter().map(|d| d.render()).collect();
        assert!(parse_diags.is_empty(), "parse diags: {:?}", &parse_diags[..parse_diags.len().min(10)]);
        let l = pipeline::finish(p);
        let errs: Vec<String> = l.diags.iter().filter(|d| d.level == Level::Error).map(|d| d.render()).collect();
        assert!(errs.is_empty(), "gen {n}/{m} errors ({}): {:?}", errs.len(), &errs[..errs.len().min(10)]);
        assert_eq!(l.creatures.defs.len(), n);
        assert!(l.creatures.concrete.len() > n, "expected variant expansion");
        assert_eq!(l.rules.len(), m);
        assert!(l.index.n_tick_rules > 0 && l.index.n_event_rules > 0);
        // 生成数据确实带继承
        assert!(l.creatures.defs.iter().filter(|d| !d.is_abstract).any(|d| !d.def.extends.is_empty()));
        // 生成数据的规则匹配可用且返回有序 top-k
        let qs = content_schema::bench::make_queries(&l, 20, 7);
        for q in &qs {
            let (top, _) = match_event(&l.index, &l.rules, q, &l.reg_idx, 5, 99);
            assert!(top.len() <= 5);
            for w in top.windows(2) {
                let (x, y) = (&l.rules[w[0] as usize].rule, &l.rules[w[1] as usize].rule);
                assert!(x.priority > y.priority || (x.priority == y.priority && x.id < y.id));
            }
        }
    }
}
