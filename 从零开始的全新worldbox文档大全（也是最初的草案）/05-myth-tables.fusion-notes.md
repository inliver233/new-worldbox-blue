# 05 融合笔记：18 种神话 `StateTableDef` RON 清单、三组测试夹具与建议处置

> **附属文件**（主文件：`05-生物与神话生物AI.md`；R1 2026-12-17）。本文承载主文件放不下的长清单：其余 17 种神话生物的 `StateTableDef` 草案、类别模板、三组测试夹具样板、CR/SA/WX 修改建议逐条处置表与锚点索引。字段语义与校验规则见主文件 §6.2；数值 `【设计初值】` 待 M4 平衡测试与 20 章校验器复核。
>
> 约定：`Hunger(x)` 取 Q12（0–4096）；`DistTarget(<= n)` 为格；`NoTargetFor(t)/TicksInState(t)/NoNestFor(t)` 为 tick；`when: []` 只允许在 `on` 末条；`Despawn` 为内置终态（写 `Event::Myth{reason:"Despawn"}` 并移除）。所有 `Trans` 的副作用只入 `EffectQueue`，不直接写世界。

## 1. 17 种神话 `StateTableDef` 草案（`dragon` 全文见主文件 §6.2）

### 1.1 `ice_dragon` 冰龙（飞行掠食·冰元素）
```ron
StateTableDef(id: "sm_ice_dragon", initial: "Circle", think_period: 1, states: [
  StateDef(id: "Circle", altitude: (50, 100), on: [
    Trans(to: "Approach", when: [Any([Sees(Tag("prey")), Sees(Tag("vessel"))])], altitude: (30, 70), set_target: true),
    Trans(to: "Roost",    when: [Hunger(<= 819)], altitude: (0, 0)),
  ]),
  StateDef(id: "Approach", altitude: (30, 70), on: [
    Trans(to: "Breath", when: [DistTarget(<= 4), CanSenseTarget], altitude: (20, 40)),
    Trans(to: "Circle", when: [DistTarget(<= 3), Not(CanLandTarget)], altitude: (50, 50), reason: "NoLanding"),
  ]),
  StateDef(id: "Breath", altitude: (20, 40), on: [
    Trans(to: "Feed",   when: [TargetFrozen], altitude: (0, 0)),
    Trans(to: "Approach", when: [TicksInState(>= 6), Not(TargetFrozen)], altitude: (30, 30)),
  ], tick: [ ConeAttack(Target, "ice_breath", range: 4, freeze_q: 2048, ice_water_q: 1024) ]),
  StateDef(id: "Feed", altitude: (0, 0), on: [ Trans(to: "Roost", when: [Hunger(<= 819)], altitude: (0, 0)) ]),
  StateDef(id: "Roost", altitude: (0, 0), on: [
    Trans(to: "Circle", when: [Hunger(>= 1638)], altitude: (50, 50)),
    Trans(to: "Leave",  when: [NoNestFor(100)], altitude: (80, 100), reason: "NoPerch"),
  ]),
])
```

### 1.2 `wyvern` 双足飞龙（飞行掠食）
```ron
StateTableDef(id: "sm_wyvern", initial: "Patrol", think_period: 1, states: [
  StateDef(id: "Patrol", altitude: (40, 80), on: [
    Trans(to: "Dive",   when: [Hunger(>= 1434), Sees(Tag("prey")), DistTarget(<= 14)], altitude: (20, 40), set_target: true),
    Trans(to: "Return", when: [Hunger(<= 819)], altitude: (20, 40)),
  ]),
  StateDef(id: "Dive", altitude: (0, 20), on: [
    Trans(to: "Grab",   when: [DistTarget(<= 1), Altitude(<= 5), CanContactTarget], altitude: (0, 0)),
    Trans(to: "Patrol", when: [Not(CanReachTarget)], altitude: (40, 40), reason: "TargetUnreachable"),
    Trans(to: "Patrol", when: [TicksInState(>= 20)], altitude: (40, 40)),
  ]),
  StateDef(id: "Grab", altitude: (0, 0), on: [ Trans(to: "Carry", when: [TargetCarried], altitude: (20, 60)) ]),
  StateDef(id: "Carry", altitude: (20, 60), on: [ Trans(to: "Feed", when: [AtNest], altitude: (0, 0)) ]),
  StateDef(id: "Feed", altitude: (0, 0), on: [ Trans(to: "Patrol", when: [Hunger(<= 819)], altitude: (40, 40)) ]),
  StateDef(id: "Return", altitude: (20, 60), on: [ Trans(to: "Feed", when: [AtNest, Hunger(<= 1229)], altitude: (0, 0)), Trans(to: "Patrol", when: [TicksInState(>= 200)], altitude: (40, 40)) ]),
])
```

### 1.3 `roc` 鹏（巨鸟/巨兽）
```ron
StateTableDef(id: "sm_roc", initial: "Soar", think_period: 1, states: [
  StateDef(id: "Soar", altitude: (200, 300), on: [
    Trans(to: "Swoop",    when: [Hunger(>= 1434), Sees(Tag("sheep")), DistTarget(<= 40)], altitude: (5, 60), set_target: true),
    Trans(to: "Migrate",  when: [SeasonChanged], altitude: (300, 300)),
  ]),
  StateDef(id: "Swoop", altitude: (0, 5), on: [
    Trans(to: "Carry", when: [DistTarget(<= 1), Altitude(<= 5), CanContactTarget, Not(TagTarget("cave_dweller"))], altitude: (0, 0)),
    Trans(to: "Soar",  when: [Not(SeesTarget)], altitude: (200, 300), reason: "TargetLost"),
    Trans(to: "Soar",  when: [TicksInState(>= 30)], altitude: (200, 200)),
  ]),
  StateDef(id: "Carry", altitude: (0, 200), on: [ Trans(to: "Feed", when: [AtNest], altitude: (200, 200)) ]),
  StateDef(id: "Feed", altitude: (200, 200), on: [ Trans(to: "Soar", when: [Hunger(<= 819)], altitude: (200, 300)) ]),
  StateDef(id: "Migrate", altitude: (300, 300), on: [ Trans(to: "Soar", when: [AtMapEdge], altitude: (200, 300)) ]),
])
```

### 1.4 `griffin` 狮鹫（飞行掠食；护巢）
```ron
StateTableDef(id: "sm_griffin", initial: "Patrol", think_period: 1, states: [
  StateDef(id: "Patrol", altitude: (40, 100), on: [
    Trans(to: "Swoop", when: [Hunger(>= 1434), Sees(Tag("prey")), DistTarget(<= 12)], altitude: (10, 30), set_target: true),
    Trans(to: "Dive",  when: [NestThreatened], altitude: (0, 10), set_target: true),
    Trans(to: "Return", when: [Hunger(<= 819)], altitude: (20, 60)),
  ]),
  StateDef(id: "Swoop", altitude: (0, 10), on: [
    Trans(to: "Carry",  when: [DistTarget(<= 1), Altitude(<= 5), CanContactTarget], altitude: (0, 0)),
    Trans(to: "Patrol", when: [Not(SeesTarget), TicksInState(>= 20)], altitude: (40, 40), reason: "TargetLost"),
  ]),
  StateDef(id: "Dive", altitude: (0, 10), on: [
    Trans(to: "Feed",   when: [TargetKilled], altitude: (0, 0)),
    Trans(to: "Patrol", when: [Not(NestThreatened)], altitude: (40, 40)),
  ], tick: [ Attack(Target, "talons") ]),
  StateDef(id: "Carry", altitude: (0, 60), on: [ Trans(to: "Feed", when: [AtNest], altitude: (0, 0)) ]),
  StateDef(id: "Feed", altitude: (0, 0), on: [ Trans(to: "Patrol", when: [Hunger(<= 819)], altitude: (40, 40)) ]),
  StateDef(id: "Return", altitude: (20, 60), on: [ Trans(to: "Patrol", when: [AtNest, TicksInState(>= 40)], altitude: (40, 40)) ]),
])
```

### 1.5 `phoenix` 凤凰（元素·火/飞行）
```ron
StateTableDef(id: "sm_phoenix", initial: "Roam", think_period: 1, states: [
  StateDef(id: "Roam", altitude: (40, 150), on: [
    Trans(to: "Ignite", when: [InBiome("volcano", "meadow"), Not(Weather("rain")), Not(Weather("thunderstorm"))], altitude: (10, 30)),
  ]),
  StateDef(id: "Ignite", altitude: (0, 30), on: [
    Trans(to: "Roam", when: [TicksInState(>= 40)], altitude: (40, 80)),
    Trans(to: "Ashes", when: [Health(<= 0), Not(HasFlag("reborn_used"))], altitude: (0, 0)),
    Trans(to: "Despawn", when: [Health(<= 0), HasFlag("reborn_used")], altitude: (0, 0), reason: "FinalDeath"),
  ], tick: [ IgniteNeighbors(radius: 2, p_q: 1638) ]),
  StateDef(id: "Ashes", altitude: (0, 0), on: [
    Trans(to: "Roam", when: [TicksInState(>= 200), Not(Weather("rain"))], altitude: (40, 60), set_flag: "reborn_used", reason: "Reborn"),
    Trans(to: "Despawn", when: [TicksInState(>= 600)], altitude: (0, 0), reason: "AshesCold"),
  ]),
])
```

### 1.6 `vulture` 峰巅鹫（食腐·飞行）
```ron
StateTableDef(id: "sm_vulture", initial: "Perch", think_period: 1, states: [
  StateDef(id: "Perch", altitude: (0, 0), on: [
    Trans(to: "Soar",    when: [Hunger(>= 1638)], altitude: (150, 150)),
    Trans(to: "FindNest", when: [NestDestroyed], altitude: (150, 150)),
  ]),
  StateDef(id: "Soar", altitude: (150, 150), on: [
    Trans(to: "Dive", when: [CarrionSees], altitude: (0, 0), set_target: true),
    Trans(to: "Return", when: [Hunger(<= 819)], altitude: (150, 150)),
  ]),
  StateDef(id: "Dive", altitude: (0, 0), on: [
    Trans(to: "Eat",  when: [DistTarget(<= 1), CanContactTarget], altitude: (0, 0)),
    Trans(to: "Soar", when: [Not(ExistsTarget)], altitude: (150, 150), reason: "TargetGone"),
  ]),
  StateDef(id: "Eat", altitude: (0, 0), on: [ Trans(to: "Return", when: [Hunger(<= 819)], altitude: (150, 150)) ]),
  StateDef(id: "Return", altitude: (150, 150), on: [ Trans(to: "Perch", when: [AtNest], altitude: (0, 0)) ]),
  StateDef(id: "FindNest", altitude: (150, 150), on: [
    Trans(to: "Perch",   when: [NestFound], altitude: (0, 0)),
    Trans(to: "Despawn", when: [NoNestFor(300)], altitude: (150, 150), reason: "NoNest"),
  ]),
])
```

### 1.7 `kraken` 海怪（海怪）
```ron
StateTableDef(id: "sm_kraken", initial: "Lurk", think_period: 1, states: [
  StateDef(id: "Lurk", altitude: (0, 0), on: [
    Trans(to: "Surface", when: [Depth(>= 20), Any([Sees(Tag("vessel"), 24), HeardWake(Tag("vessel"), 24)])], set_target: true),
    Trans(to: "Surface", when: [Depth(>= 20), Sees(Tag("shark")), Hunger(>= 2048)], set_target: true),
  ]),
  StateDef(id: "Surface", on: [
    Trans(to: "Strike",   when: [Depth(>= 8), DistTarget(<= 2), TagTarget("vessel")], set_target: true),
    Trans(to: "Submerge", when: [Any([DistTarget(>= 40), TicksInState(>= 600), TargetGone])]),
  ], enter: [ ForEach(AllIn(16, Tag("fisher")), PushIntent("flee", Self, 600)) ]),
  StateDef(id: "Strike", on: [
    Trans(to: "Feed",     when: [Roll(<= 1434)], reason: "StrikeHit"),
    Trans(to: "Submerge", when: [Roll(> 1434)], reason: "KrakenMiss"),
  ], tick: [ StrikeVessel(Target, roll_bonus: 0) ]),
  StateDef(id: "Feed", on: [ Trans(to: "Submerge", when: [Hunger(<= 819)]) ]),
  StateDef(id: "Submerge", on: [ Trans(to: "Lurk", when: [Depth(>= 20)]) ]),
])
```
注：`Roll` 用 `stream(seed, PLANNING, myth_id, tick, SALT_STRIKE).below(4096)`；原表「`roll < 0.35 + 0.1×船级差`」以 `1434 + 410×船级差` 表达（`【设计初值】`）。

### 1.8 `leviathan` 利维坦（海怪/巨兽）
```ron
StateTableDef(id: "sm_leviathan", initial: "Lurk", think_period: 1, states: [
  StateDef(id: "Lurk", on: [
    Trans(to: "Surface", when: [Depth(>= 30), Any([Sees(Tag("vessel"), 28), Sees(Tag("whale"), 20)])], set_target: true),
  ]),
  StateDef(id: "Surface", on: [
    Trans(to: "Spout",   when: [TicksInState(>= 10)], reason: "Spout"),
    Trans(to: "Strike",  when: [DistTarget(<= 3), TagTarget("vessel")], set_target: true),
    Trans(to: "Dive",    when: [TargetGone, TicksInState(>= 300)]),
  ]),
  StateDef(id: "Spout", on: [ Trans(to: "Strike", when: [TicksInState(>= 20)], set_target: true), Trans(to: "Dive", when: [TicksInState(>= 60)]) ],
    tick: [ ForEach(AllIn(8, Tag("vessel")), PushIntent("flee", Self, 300)) ]),
  StateDef(id: "Strike", on: [
    Trans(to: "Feed", when: [TargetKilled]),
    Trans(to: "Dive", when: [TargetSunk], reason: "VesselSunk"),
  ], tick: [ StrikeVessel(Target, roll_bonus: 1024) ]),
  StateDef(id: "Feed", on: [ Trans(to: "Dive", when: [Hunger(<= 819)]) ]),
  StateDef(id: "Dive", on: [ Trans(to: "Lurk", when: [Depth(>= 30)]) ]),
])
```

### 1.9 `sea_serpent` 海蛇（海怪）
```ron
StateTableDef(id: "sm_sea_serpent", initial: "Swim", think_period: 1, states: [
  StateDef(id: "Swim", on: [ Trans(to: "Ambush", when: [Depth(>= 4), Any([Sees(Tag("person"), 6), Sees(Tag("livestock"), 6), Sees(Tag("vessel"), 8)])], set_target: true) ]),
  StateDef(id: "Ambush", on: [
    Trans(to: "Strike", when: [Depth(>= 4), DistTarget(<= 1), CanContactTarget], set_target: true),
    Trans(to: "Swim",   when: [TicksInState(>= 80), Not(SeesTarget)], reason: "TargetGone"),
  ]),
  StateDef(id: "Strike", on: [
    Trans(to: "Drag", when: [Roll(<= 2458)]),
    Trans(to: "Swim", when: [Roll(> 2458)], reason: "Miss"),
  ], tick: [ Attack(Target, "bite") ]),
  StateDef(id: "Drag", on: [
    Trans(to: "Feed", when: [Depth(>= 8)]),
    Trans(to: "Swim", when: [Not(CanReachTarget)], reason: "TargetEscaped"),
  ]),
  StateDef(id: "Feed", on: [ Trans(to: "Swim", when: [Hunger(<= 819)]) ]),
])
```

### 1.10 `jiao` 蛟龙（水栖/海怪）
```ron
StateTableDef(id: "sm_jiao", initial: "Swim", think_period: 1, states: [
  StateDef(id: "Swim", on: [
    Trans(to: "Ambush", when: [InWaterConnected(depth: >= 4), Any([Sees(Tag("person"), 3), Sees(Tag("livestock"), 3)])], set_target: true),
    Trans(to: "Strand", when: [Depth(< 2)], reason: "LowWater"),
  ]),
  StateDef(id: "Ambush", on: [
    Trans(to: "Strike", when: [DistTarget(<= 1), CanContactTarget], set_target: true),
    Trans(to: "Swim",   when: [TicksInState(>= 120)]),
  ]),
  StateDef(id: "Strike", on: [ Trans(to: "Drag", when: [Roll(<= 2048)]), Trans(to: "Swim", when: [Roll(> 2048)], reason: "Miss") ]),
  StateDef(id: "Drag", on: [
    Trans(to: "Feed", when: [Depth(>= 8)]),
    Trans(to: "Swim", when: [Not(CanReachTarget)], reason: "TargetEscaped"),
  ]),
  StateDef(id: "Feed", on: [ Trans(to: "Swim", when: [Hunger(<= 819)]) ]),
  StateDef(id: "Strand", on: [ Trans(to: "Swim", when: [Depth(>= 4)]), Trans(to: "Despawn", when: [TicksInState(>= 1200)], reason: "StrandedDeath") ],
    tick: [ DamageSelf(1) ]),
])
```

### 1.11 `hydra` 九头蛇（多头·水陆）
```ron
StateTableDef(id: "sm_hydra", initial: "Lurk", think_period: 1, states: [
  StateDef(id: "Lurk", on: [ Trans(to: "Rise", when: [Any([Sees(Tag("person"), 8), Sees(Tag("livestock"), 8), Sees(Tag("vessel"), 6)])], set_target: true) ]),
  StateDef(id: "Rise", on: [
    Trans(to: "Bite", when: [DistTarget(<= 2), CanContactTarget], set_target: true),
    Trans(to: "Lurk", when: [Not(SeesTarget), TicksInState(>= 60)]),
  ]),
  StateDef(id: "Bite", on: [
    Trans(to: "Regrow", when: [HeadCut, Not(LastDamageIn("fire", "acid"))], set_target: true),
    Trans(to: "Feed",   when: [TargetKilled]),
    Trans(to: "Lurk",   when: [TicksInState(>= 30), Not(SeesTarget)]),
  ], tick: [ Attack(Target, "bite_multi") ]),
  StateDef(id: "Regrow", on: [ Trans(to: "Bite", when: [TicksInState(>= 60), Not(LastDamageIn("fire", "acid"))]),
                               Trans(to: "Die",  when: [HeadsLost(>= 7)], reason: "HydraSlain") ]),
  StateDef(id: "Feed", on: [ Trans(to: "Lurk", when: [Hunger(<= 819)]) ]),
  StateDef(id: "Die", on: [ Trans(to: "Despawn", when: [TicksInState(>= 1)]) ]),
])
```

### 1.12 `cyclops` 独眼巨人（陆上巨人）
```ron
StateTableDef(id: "sm_cyclops", initial: "Wander", think_period: 1, states: [
  StateDef(id: "Wander", on: [
    Trans(to: "SpotVillage", when: [Sees(Tag("village"), 30)], set_target: true),
    Trans(to: "Flee", when: [Any([Wounded(>= 2), StandingInHazard])]),
  ]),
  StateDef(id: "SpotVillage", on: [
    Trans(to: "March",  when: [VillagePop(> 0)], set_target: true),
    Trans(to: "Wander", when: [VillagePop(== 0)], reason: "EmptyVillage"),
  ], enter: [ Emit("Event::CyclopsMarch") ]),
  StateDef(id: "March", on: [
    Trans(to: "Smash", when: [DistBuild(<= 1)], set_target: true),
    Trans(to: "Flee",  when: [Any([Wounded(>= 2), StandingInHazard])]),
    Trans(to: "Wander", when: [VillagePop(== 0), Not(ExistsTarget)], reason: "Abandoned"),
  ]),
  StateDef(id: "Smash", on: [
    Trans(to: "Loot", when: [BuildDurability(<= 0)]),
    Trans(to: "Flee", when: [Any([Wounded(>= 2), StandingInHazard])]),
  ], tick: [ DamageBuild(Target, 25) ]),
  StateDef(id: "Loot", on: [ Trans(to: "Eat", when: [Any([CarriedFood(>= 20), StorageEmpty])]) ], tick: [ TransferFoodToHands(max: 20) ]),
  StateDef(id: "Eat", on: [ Trans(to: "Return", when: [Hunger(<= 819)]) ]),
  StateDef(id: "Return", on: [ Trans(to: "Wander", when: [DistFromVillage(>= 40)]) ]),
  StateDef(id: "Flee", on: [ Trans(to: "Wander", when: [Not(StandingInHazard), DistFromThreat(>= 20), TicksInState(>= 100)]) ]),
])
```

### 1.13 `troll_lord` 巨魔领主（陆上巨人）
```ron
StateTableDef(id: "sm_troll_lord", initial: "Patrol", think_period: 1, states: [
  StateDef(id: "Patrol", on: [
    Trans(to: "Charge", when: [Any([Sees(Tag("caravan"), 16), Sees(Tag("village"), 16), Sees(Tag("livestock"), 10)])], set_target: true),
    Trans(to: "Regenerate", when: [Wounded(>= 1), Not(InCombat), Not(LastDamageIn("fire", "acid"))]),
  ]),
  StateDef(id: "Charge", on: [
    Trans(to: "Smash", when: [DistBuild(<= 1)], set_target: true),
    Trans(to: "Charge", when: [DistTarget(<= 1), TagTarget("livestock")], set_target: true),
    Trans(to: "Patrol", when: [Not(SeesTarget), TicksInState(>= 200)]),
  ]),
  StateDef(id: "Smash", on: [
    Trans(to: "Loot", when: [BuildDurability(<= 0)]),
    Trans(to: "Regenerate", when: [Wounded(>= 1), Not(InCombat)]),
  ], tick: [ DamageBuild(Target, 18) ]),
  StateDef(id: "Loot", on: [ Trans(to: "Return", when: [CarriedFood(>= 10), StorageEmpty]) ], tick: [ TransferFoodToHands(max: 10) ]),
  StateDef(id: "Return", on: [ Trans(to: "Patrol", when: [AtLair]) ]),
  StateDef(id: "Regenerate", on: [
    Trans(to: "Patrol", when: [Wounded(== 0)]),
    Trans(to: "Flee",   when: [LastDamageIn("fire", "acid")], reason: "NoRegen"),
  ], tick: [ HealSelf(1) ]),
  StateDef(id: "Flee", on: [ Trans(to: "Patrol", when: [TicksInState(>= 120)]) ]),
])
```

### 1.14 `treant_lord` 树精领主（元素·植物）
```ron
StateTableDef(id: "sm_treant_lord", initial: "Rooted", think_period: 1, states: [
  StateDef(id: "Rooted", on: [
    Trans(to: "Awaken", when: [InBiome("ancient_forest"), Any([Sees(Tag("intruder"), 10), Sees(Tag("lumberjack"), 10)])], set_target: true),
  ]),
  StateDef(id: "Awaken", on: [
    Trans(to: "Entangle", when: [DistTarget(<= 4), Not(TargetOnFire)], set_target: true),
    Trans(to: "Rooted",   when: [Not(InBiome("ancient_forest")), reason: "LeftGrove"]),
    Trans(to: "Rooted",   when: [TargetOnFire], reason: "BurnedOut"),
  ]),
  StateDef(id: "Entangle", on: [
    Trans(to: "Smash", when: [TargetRooted, DistTarget(<= 1)]),
    Trans(to: "Awaken", when: [TicksInState(>= 20)]),
  ]),
  StateDef(id: "Smash", on: [ Trans(to: "Awaken", when: [TicksInState(>= 15)]) ], tick: [ Attack(Target, "branch") ]),
  StateDef(id: "Rooted", on: [ Trans(to: "Rooted", when: [], reason: "Dormant") ]),
])
```

### 1.15 `lich` 巫妖（亡灵）
```ron
StateTableDef(id: "sm_lich", initial: "Slumber", think_period: 1, states: [
  StateDef(id: "Slumber", on: [
    Trans(to: "Awaken", when: [Any([CorpseNear(12), Sees(Tag("person"), 10), Sees(Tag("army"), 12)])], set_target: true),
  ]),
  StateDef(id: "Awaken", on: [
    Trans(to: "RaiseDead", when: [CorpseNear(8), Not(InHolyGround)], set_target: true),
    Trans(to: "Cast",      when: [DistTarget(<= 8), TagTarget("person")], set_target: true),
    Trans(to: "Retreat",   when: [Any([Day, InHolyGround]), Wounded(>= 1)], reason: "SunlightOrHoly"),
  ]),
  StateDef(id: "RaiseDead", on: [ Trans(to: "Awaken", when: [TicksInState(>= 20)]), Trans(to: "Retreat", when: [Any([Day, InHolyGround])]) ],
    tick: [ RaiseCorpse(Target, max: 3) ]),
  StateDef(id: "Cast", on: [ Trans(to: "Awaken", when: [TicksInState(>= 12)]), Trans(to: "Retreat", when: [Wounded(>= 2)]) ],
    tick: [ BoltAttack(Target, "shadow_bolt", range: 8) ]),
  StateDef(id: "Retreat", on: [ Trans(to: "Slumber", when: [AtLair, Not(Sees(Tag("person"), 10))]) ]),
])
```

### 1.16 `bone_dragon` 骨龙（亡灵·飞行）
```ron
StateTableDef(id: "sm_bone_dragon", initial: "Circle", think_period: 1, states: [
  StateDef(id: "Circle", altitude: (40, 120), on: [
    Trans(to: "Dive", when: [Any([Sees(Tag("person"), 18), Sees(Tag("army"), 18), CorpseNear(12)])], altitude: (10, 30), set_target: true),
    Trans(to: "Return", when: [NoCorpseNear(50), Not(SeesAny(Tag("person"), Tag("army")))], altitude: (40, 80)),
  ]),
  StateDef(id: "Dive", altitude: (0, 30), on: [
    Trans(to: "Breath", when: [DistTarget(<= 5)], altitude: (5, 15)),
    Trans(to: "Circle", when: [TicksInState(>= 25)], altitude: (40, 40), reason: "Miss"),
  ], enter: [ ForEach(AllIn(10, Tag("person")), ApplyEffect("feared", 1.0, 120)) ]),
  StateDef(id: "Breath", altitude: (5, 15), on: [ Trans(to: "Dive", when: [TicksInState(>= 8)]) ],
    tick: [ ConeAttack(Target, "plague_breath", range: 5, contagion_q: 1024) ]),
  StateDef(id: "Return", altitude: (40, 80), on: [
    Trans(to: "Circle", when: [Any([Sees(Tag("person"), 18), CorpseNear(8)])], altitude: (40, 40)),
    Trans(to: "Despawn", when: [AtLair], altitude: (0, 0)),
  ]),
])
```
注：骨龙无 `Feed` 边（不进食，`diet: []`）；神圣伤害在其 `armor` 表为负值（R-CR §6.5），击杀记 `DeathCause::Predated/Violence` 由 `kill` 统一。

### 1.17 `nine_tailed_fox` 九尾狐（多头/九尾·幻想）
```ron
StateTableDef(id: "sm_nine_tailed_fox", initial: "Roam", think_period: 1, states: [
  StateDef(id: "Roam", on: [
    Trans(to: "Disguise", when: [Sees(Tag("person"), 8), Not(HasFlag("revealed")), Hunger(>= 1229)], set_target: true),
    Trans(to: "Flee",     when: [Any([Sees(Tag("hunter"), 6), StandingInHazard])]),
  ]),
  StateDef(id: "Disguise", on: [
    Trans(to: "Trick", when: [DistTarget(<= 3)], set_target: true),
    Trans(to: "Roam",  when: [Not(SeesTarget), TicksInState(>= 40)]),
  ]),
  StateDef(id: "Trick", on: [
    Trans(to: "Charm", when: [DistTarget(<= 2), LineOfSightTarget, Not(HasEffectTarget("suspicious"))]),
    Trans(to: "Flee",  when: [HasEffectTarget("suspicious")], reason: "Revealed"),
    Trans(to: "Roam",  when: [TicksInState(>= 20)]),
  ], tick: [ StealFood(Target, max: 3) ]),
  StateDef(id: "Charm", on: [ Trans(to: "Flee", when: [TicksInState(>= 30)]), Trans(to: "Roam", when: [Not(CanSenseTarget)]) ],
    tick: [ ApplyEffect(Target, "charmed", 1.0, 120) ]),
  StateDef(id: "Flee", on: [ Trans(to: "Roam", when: [Not(Sees(Tag("hunter"), 10)), TicksInState(>= 80)]) ]),
])
```

## 2. 类别设计模板（新增第 19–20 种时照此填写）

| 类别 | 状态骨架 | 默认 `myth_tier`/层 | 关键数据参数 | 三组测试生成提示 |
|---|---|---|---|---|
| 飞行掠食 | `Patrol/Circle → Approach → LowAttack → Contact → Feed → Roost` | 3 / Air+Ground | `sight_cells 14–24`、`altitude (0,80–120)`、`hunger_start 1843`、低飞半径 10–12 | 触发=进入感知半径且低空；阻止=`altitude` 高于阈值/`!canLand`；迟到=目标被抢/已死 |
| 海怪 | `Lurk → Surface → Strike → Feed → Submerge` | 3 / Water | `depth_min 8–30`、`radius 16–28`、`roll 阈值 2048–2867` | 触发=船进半径且水深足；阻止=空港/船离港/浅水；迟到=判定前船沉 |
| 陆上巨人 | `Wander/Patrol → March → Smash → Loot → Eat → Return` | 2–3 / Ground | 村庄感知 16–30 格、每击耐久 18–25、`wound_rest 2` | 触发=见村且人口>0；阻止=人口 0/仓库空；迟到=建筑已被拆/粮已被搬空 |
| 亡灵 | `Slumber → Awaken → Raise/Cast → Attack → Retreat` | 2–3 / Ground 或 Air | 尸骸半径 8–12、神圣/白天削弱、`max_raise 3` | 触发=尸骸/活人接近；阻止=无尸骸/圣域/白天；迟到=尸骸已被净化 |
| 元素 | `Dormant/Roam → Manifest/Ignite → AreaEffect → Recharge` | 2–3 / 按元素 | 环境条件（群系/天气）、对偶克制（水/火/酸）、冷却 200–600 | 触发=环境条件满足；阻止=克制环境/雨；迟到=已进入冷却/克制已生效 |
| 巨兽/多头 | `Roam → Encounter → Phase(health) → Enrage → …` | 2–3 / 按体型 | `health_phase` 阈值、再生/斩首计数、cut 免疫标签 | 触发=接触/进入领地；阻止=克制伤害（火/酸/神圣）；迟到=阶段已切换/目标已死 |

## 3. 三组测试夹具样板（`tests/fixtures/creatures/`）

```ron
// dragon_lowfly_block.ron —— 阻止组：龙 altitude 80，羊不反应
CreatureFixture(
  id: "dragon_lowfly_block",
  seed: 135, map_size: 512, ticks: 120,
  terrain_patch: [ /* 平地 + 草甸；无遮挡 */ ],
  entities: [
    (species: "dragon", pos: (100, 100), altitude: 80, hunger_q: 1843, state_table: "sm_dragon"),
    (species: "sheep",  pos: (106, 100), hunger_q: 1024),
  ],
  assert_events: [ (not_exists: Event::Myth { to: "LowFly" }), (not_exists: Event::Intent { actor: "sheep", goal: "Flee" }) ],
  assert_ledger: [ (predated: 0) ],
)
```
```ron
// wolf_hunt_late.ron —— 迟到组：鹿先被熊杀死，狼到达只走腐食
CreatureFixture(
  id: "wolf_hunt_late", seed: 136, map_size: 512, ticks: 400,
  entities: [
    (species: "bear", pos: (104, 100), hunger_q: 1843),
    (species: "deer", pos: (103, 100)), (species: "deer", pos: (103, 100)),
    (species: "wolf", pos: (95, 100), hunger_q: 1434), (species: "wolf", pos: (95, 101), hunger_q: 1434),
  ],
  assert_events: [ (count: Event::Death { cause: Predated { by: Bear } }, == 1), (exists: Event::Meal { species: "wolf", kind: Scavenge }) ],
  assert_ledger: [ (predated: 0), (starved: 0) ],
)
```
- 生成器为每条 `Hunt/Fear/Raid` 关系、每张 `StateTableDef` 生成 `_trigger/_block/_late` 三份；断言只引用稳定 ID/`EventKind`/`Ledger` 列，不读槽位；同夹具 1T vs 8T 决策序列哈希一致（`C-04/GATE-03`）。
- 龙低飞触发组、海怪翻船触发组与 `!canLand` 阻止组见主文件 §8.2 表；`dragon_lowfly_block` 即主文件表的「阻止」组细化。

## 4. 研究建议逐条处置（CR / SA / WX → 05 落点）

| 建议 | 处置 | 落点 |
|---|---|---|
| CR-01 扩展选型矩阵 | 采纳 | 主文件 §3.6 |
| CR-02 `ReactionTable` 升级（tag 前缀/新 kind/priority/cooldown/source） | 采纳 | §4.2 |
| CR-03 设计卡 → `CreatureDef` RON schema | 采纳 | §6.3、§8.1；schema 定义归 20 |
| CR-04 6 状态表 → `StateTableDef`，扩到 12–16 | 采纳并扩到 18（+2 储备） | §6.2、§6.4、本文件 §1 |
| CR-05 全章 `f32` → Q12 | 采纳 | §5.1、§2.2 |
| CR-06 感知字段进 `Perception` | 采纳 | §2.5（引用 20） |
| CR-07 `When` → 通用 `Condition` | 采纳；旧 9 变体保留为子集 | §4.2 |
| CR-08 `MythDef` 增 `immune/phases/aura/summon/altitude/rest_sites/state_table` | 采纳 | §6.1、§6.3 |
| CR-09 动画映射 → `AnimMap` 数据 + LOD 表现 | 采纳 | §7.2、§7.5 |
| CR-10 新增 LOD 节 | 采纳（模拟 L0–L3 与内容 `lod_class` 对账） | §3.4、D-05-03 |
| CR-11 规则 DSL 归 20，05 只消费 | 采纳 | §1.2、§4.2、§4.4 |
| CR-12 生境 26 条引用 `biomes.ron` | 采纳（引用 03/04） | §2.5 |
| CR-13 `biome_fauna.ron` 刷新表 | 归 20（05 只消费 `capacity`/`habitat`） | §2.5 |
| CR-14 40 物种 → 量产 300–600 | 采纳 | §8.5 |
| CR-15 营养级（杂食/寄生/共生） | 归 04/20；05 关系表支持 `Symbiosis/Parasite` | §4.2、§4.3 |
| CR-16 账本/事件增 `rule_id`/`cause` | 采纳 | §3.1、§3.4 |
| CR-17 NPP/能量流 | 归 04 | — |
| CR-18 通用 `SpreadDef` | 归 20/04；05 消费 | §4.1、§4.9 |
| CR-19 迁徙 → `RuleDef(on: season_changed)` | 采纳 | §5.7、§7.2 |
| CR-20 内容哈希/迁移/热重载 | 采纳（接口） | §8.5、Q-05-05 |
| CR-21 三层门禁进 14 章 | 采纳 | §8.3、§8.5、§12 |
| CR-22 术语统一 `CreatureDef`/`Fauna`/`Species` | 采纳 | §2.5、§10 |
| SA-10…SA-20 | 采纳（LOD/`Intent` 增字段/听觉排序/选型矩阵/抢占/关系 tag/boids 定点/状态表 RON/群体/模板/快照裁剪） | §3.4–§3.7、§4.6、§5.5–§5.6、§6.2、§7.4 |
| WX-23 `WeatherKind` 13 种与广播 | 采纳 | §4.1 |
| WX-24 `Cue::Hazard` 取代非法 `Cue::Weather(Tsunami/Volcano)` | 采纳 | §1.1、§4.1、§5.3 |
| WX-25 天气视距/听觉修正 | 采纳 | §4.1、§4.5、§4.6 |
| WX-26 `weatherwise` 来源 + 避寒潮/洪水意图 | 采纳 | §5.2 |
| WX-27 风漂移/雪位/洪水速度修正引用 09 | 采纳 | §5.6 |
| WX-28 `Event::Myth.source`、`max_active`/冷却、`Cue::Hazard` 边 | 采纳 | §6.1、§6.5 |
| WX-29 `Trail` 雨衰减 ×2、`Fear→HazardKind` 校验、灾害测试列 | 采纳 | §4.1、§4.3、§4.9、§8.2 |
| WX-30 环境噪声默认关闭 | 采纳 | §4.6 |

## 5. 锚点抽检索引（≥10；均已在 `repos/` 核对存在）

| # | 锚点 | 用于 |
|---:|---|---|
| 1 | `06-rim-rs:crates/rimworld_sim/src/think.rs:222-575` | ThinkTree 只读选择器（§3.6） |
| 2 | `06-rim-rs:crates/rimworld_sim/src/camera.rs:30-42` | 镜头 LOD 反例（§3.4） |
| 3 | `06-rim-rs:crates/rimworld_sim/src/reservation.rs:48-348` | 声明式预留（§5.5） |
| 4 | `06-rim-rs:crates/rimworld_sim/src/hash.rs:8-39` | 哈希错峰（§3.5） |
| 5 | `07-keeperrl:monster_ai.cpp:1224-1262` | 效用行为栈（§3.6） |
| 6 | `07-keeperrl:data_free/game_config/creatures.txt:1294-1337` | `RED_DRAGON` 字段（§6.3） |
| 7 | `14-space-station-14:Content.Server/NPC/HTN/HTNPlanJob.cs:39` | HTN 4 ms 队列（§3.6） |
| 8 | `01-ashfolk:src/content/animals.ts:19-152` | 动物内容字段（§3.7） |
| 9 | `01-ashfolk:src/simulation/society/jobs/flee-job.ts:10` | `DANGER_AWARENESS = 70`（§4.1） |
| 10 | `16-veloren:rtsim/src/ai/mod.rs:150` | Action 组合子（§3.6） |
| 11 | `27-neighborly:src/neighborly/life_event.py:288-318` | 人生事件否决算术平均（§3.6） |
| 12 | `09-goblin-camp:Source/Task/JobManager.cpp:376-518` | ≤20 有界匈牙利（§5.5） |
| 13 | `18-cataclysm-dda:src/horde_entity.h:18-45` | 离屏代理定长（§3.4） |
| 14 | `08-dwarfcorp:DwarfCorp/TaskManagement/Act.cs:20-70` | 协程行为树（§3.6） |
| 15 | `10-project-porcupine:Assets/Scripts/Models/Job/JobQueue.cs:114-153` | 先删后判反例（§5.5） |
| 16 | `32-worldbox-mcp:reports/32-worldbox-mcp/REPORT.md:295,305` | 322 `ActorAsset`/线性扫描反例（第三方观察，§3.7） |
| 17 | `synthesis/blueprint/research-content-creature-rules.md` §1.2/§2.2/§3.2/§4.2/§6.1/§7.2 | 六轴/12 组/DSL/稀疏/量产/成本估算 |
| 18 | `synthesis/blueprint/research-sim-ai-pathfinding-perf.md` §2.5/§3.1/§7.2 | LOD 四档/选型矩阵/SA-10…20 |
| 19 | `synthesis/blueprint/research-weather-disaster-powers.md` §5.4/§8.3 | 神话召唤/ WX-23…30 |
| 20 | `synthesis/blueprint/evidence-ledger.md` EV-09、EV-15；`PERF_BUDGET.md` EV-P08/P09/P15 | 前作证据/原型数字 |

> 完。本文件为 `05-生物与神话生物AI.md` 的附属长表，不单独修改其他蓝图章节。
