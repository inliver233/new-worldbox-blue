//! C-02 系统 ID / 8 阶段 / 分频注册表与计数预算（演示子集）。
//!
//! 权威来源：`CONTRACTS-R0.md` §2.1–2.3、`PERF_BUDGET.md` §3.3。
//! 任务书的 8 阶段命名与 C-02 的 8 个 `Phase` 顺序不同；本原型按任务书命名建 Stage，
//! 并在 `stage_of`/`contract_phase` 中给出与 C-02 的映射。周期一律经 `due()` 判定，禁止散落 `tick % N`。

use crate::rng::splitmix64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SystemId(pub u16);

impl SystemId {
    pub const WORLDGEN: Self = Self(0x0001);
    pub const COMMAND_INPUT: Self = Self(0x0002);
    pub const FIRE: Self = Self(0x0010);
    pub const WATER: Self = Self(0x0011);
    pub const PERCEPTION: Self = Self(0x0020);
    pub const PLANNING: Self = Self(0x0030);
    pub const PATH: Self = Self(0x0032);
    pub const JOB_CLAIM: Self = Self(0x0034);
    pub const ADJUDICATE: Self = Self(0x0040);
    pub const MOVE: Self = Self(0x0050);
    pub const ECOLOGY: Self = Self(0x0060);
    pub const VEGETATION: Self = Self(0x0061);
    pub const SETTLEMENT: Self = Self(0x0065);
    pub const JOB_CYCLE: Self = Self(0x0066);
    pub const ECONOMY: Self = Self(0x0068);
    pub const REALM: Self = Self(0x0069);
    pub const SEASON: Self = Self(0x0074);
    pub const HASH: Self = Self(0x0086);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stagger {
    None,
    IdMod,
    Hash(u32),
}

#[derive(Clone, Copy, Debug)]
pub struct FreqSpec {
    pub sym: &'static str,
    pub sys: SystemId,
    pub variant: u8,
    pub period: u32,
    pub stagger: Stagger,
    pub phase_in_step: u8, // C-02 阶段 1..=8
    pub budget_key: &'static str,
}

pub const SALT_PERCEPTION: u32 = 0x5045_5243; // "PERC"
pub const SALT_PLANNING: u32 = 0x504C_414E; // "PLAN"

/// 分频注册表（周期值与 C-02/SYS 表一致；未实现的系统未列入，见 README）。
pub const FREQ_TABLE: &[FreqSpec] = &[
    FreqSpec {
        sym: "COMMAND_INPUT",
        sys: SystemId::COMMAND_INPUT,
        variant: 0,
        period: 1,
        stagger: Stagger::None,
        phase_in_step: 1,
        budget_key: "BUD-CMD",
    },
    FreqSpec {
        sym: "FIRE",
        sys: SystemId::FIRE,
        variant: 0,
        period: 1,
        stagger: Stagger::None,
        phase_in_step: 2,
        budget_key: "BUD-ENV-A",
    },
    FreqSpec {
        sym: "WATER",
        sys: SystemId::WATER,
        variant: 0,
        period: 1,
        stagger: Stagger::None,
        phase_in_step: 2,
        budget_key: "BUD-ENV-A",
    },
    FreqSpec {
        sym: "PERCEPTION",
        sys: SystemId::PERCEPTION,
        variant: 0,
        period: 2,
        stagger: Stagger::Hash(SALT_PERCEPTION),
        phase_in_step: 3,
        budget_key: "BUD-PER",
    },
    FreqSpec {
        sym: "PERCEPTION",
        sys: SystemId::PERCEPTION,
        variant: 1,
        period: 3,
        stagger: Stagger::Hash(SALT_PERCEPTION),
        phase_in_step: 3,
        budget_key: "BUD-PER",
    },
    FreqSpec {
        sym: "PERCEPTION",
        sys: SystemId::PERCEPTION,
        variant: 2,
        period: 4,
        stagger: Stagger::Hash(SALT_PERCEPTION),
        phase_in_step: 3,
        budget_key: "BUD-PER",
    },
    FreqSpec {
        sym: "PLANNING",
        sys: SystemId::PLANNING,
        variant: 0,
        period: 2,
        stagger: Stagger::Hash(SALT_PLANNING),
        phase_in_step: 4,
        budget_key: "BUD-PLAN",
    },
    FreqSpec {
        sym: "PLANNING",
        sys: SystemId::PLANNING,
        variant: 1,
        period: 3,
        stagger: Stagger::Hash(SALT_PLANNING),
        phase_in_step: 4,
        budget_key: "BUD-PLAN",
    },
    FreqSpec {
        sym: "PLANNING",
        sys: SystemId::PLANNING,
        variant: 2,
        period: 4,
        stagger: Stagger::Hash(SALT_PLANNING),
        phase_in_step: 4,
        budget_key: "BUD-PLAN",
    },
    FreqSpec {
        sym: "PATH",
        sys: SystemId::PATH,
        variant: 0,
        period: 1,
        stagger: Stagger::None,
        phase_in_step: 4,
        budget_key: "BUD-PATH",
    },
    FreqSpec {
        sym: "JOB_CLAIM",
        sys: SystemId::JOB_CLAIM,
        variant: 0,
        period: 4,
        stagger: Stagger::IdMod,
        phase_in_step: 4,
        budget_key: "BUD-PLAN",
    },
    FreqSpec {
        sym: "ADJUDICATE",
        sys: SystemId::ADJUDICATE,
        variant: 0,
        period: 1,
        stagger: Stagger::None,
        phase_in_step: 5,
        budget_key: "BUD-ADJ",
    },
    FreqSpec {
        sym: "MOVE",
        sys: SystemId::MOVE,
        variant: 0,
        period: 1,
        stagger: Stagger::None,
        phase_in_step: 6,
        budget_key: "BUD-MOVE",
    },
    FreqSpec {
        sym: "ECOLOGY",
        sys: SystemId::ECOLOGY,
        variant: 0,
        period: 4,
        stagger: Stagger::IdMod,
        phase_in_step: 7,
        budget_key: "BUD-CYC",
    },
    FreqSpec {
        sym: "VEGETATION",
        sys: SystemId::VEGETATION,
        variant: 0,
        period: 10,
        stagger: Stagger::IdMod,
        phase_in_step: 7,
        budget_key: "BUD-CYC",
    },
    FreqSpec {
        sym: "SETTLEMENT",
        sys: SystemId::SETTLEMENT,
        variant: 0,
        period: 16,
        stagger: Stagger::IdMod,
        phase_in_step: 7,
        budget_key: "BUD-CYC",
    },
    FreqSpec {
        sym: "JOB_CYCLE",
        sys: SystemId::JOB_CYCLE,
        variant: 0,
        period: 16,
        stagger: Stagger::IdMod,
        phase_in_step: 7,
        budget_key: "BUD-CYC",
    },
    FreqSpec {
        sym: "ECONOMY",
        sys: SystemId::ECONOMY,
        variant: 0,
        period: 40,
        stagger: Stagger::IdMod,
        phase_in_step: 7,
        budget_key: "BUD-CYC",
    },
    // 政治/政权条目按 C-02/SYS 表登记周期（40 tick，IdMod realm_id）；本原型只验证注册表，不执行政治模拟。
    FreqSpec {
        sym: "REALM",
        sys: SystemId::REALM,
        variant: 0,
        period: 40,
        stagger: Stagger::IdMod,
        phase_in_step: 7,
        budget_key: "BUD-CYC",
    },
    FreqSpec {
        sym: "SEASON",
        sys: SystemId::SEASON,
        variant: 0,
        period: 100,
        stagger: Stagger::None,
        phase_in_step: 7,
        budget_key: "BUD-CYC",
    },
    FreqSpec {
        sym: "HASH",
        sys: SystemId::HASH,
        variant: 0,
        period: 50,
        stagger: Stagger::None,
        phase_in_step: 8,
        budget_key: "BUD-EVT",
    },
];

/// 查注册表；未登记的组合 panic（加载期校验语义）。
pub fn spec(sys: SystemId, variant: u8) -> &'static FreqSpec {
    FREQ_TABLE
        .iter()
        .find(|s| s.sys == sys && s.variant == variant)
        .unwrap_or_else(|| panic!("未登记的 FreqSpec: {:?} variant {}", sys, variant))
}

/// C-02/FREQ 的 `due` 纯函数（逐字照契约公式）。
#[inline]
pub fn due(spec: &FreqSpec, tick: u64, entity: u64, seed: u64) -> bool {
    let p = spec.period as u64;
    if p <= 1 {
        return true;
    }
    let off = match spec.stagger {
        Stagger::None => 0,
        Stagger::IdMod => entity % p,
        Stagger::Hash(s) => {
            splitmix64(seed ^ entity.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (s as u64)) % p
        }
    };
    tick % p == off
}

#[inline]
pub fn due_sys(sys: SystemId, variant: u8, tick: u64, entity: u64, seed: u64) -> bool {
    due(spec(sys, variant), tick, entity, seed)
}

/// 任务书 8 阶段（顺序即执行序）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Stage {
    InputCmd = 0,
    Perception = 1,
    Ai = 2,
    JobMove = 3,
    Path = 4,
    WorldCa = 5,
    ClimateEco = 6,
    StatsHash = 7,
}

pub const STAGE_COUNT: usize = 8;

impl Stage {
    pub const ALL: [Stage; STAGE_COUNT] = [
        Stage::InputCmd,
        Stage::Perception,
        Stage::Ai,
        Stage::JobMove,
        Stage::Path,
        Stage::WorldCa,
        Stage::ClimateEco,
        Stage::StatsHash,
    ];

    /// JSON key（ASCII）。
    pub const fn key(self) -> &'static str {
        match self {
            Stage::InputCmd => "input_cmd",
            Stage::Perception => "perception",
            Stage::Ai => "ai",
            Stage::JobMove => "job_move",
            Stage::Path => "path",
            Stage::WorldCa => "world_ca",
            Stage::ClimateEco => "climate_eco",
            Stage::StatsHash => "stats_hash",
        }
    }

    /// 任务书阶段名。
    pub const fn name(self) -> &'static str {
        match self {
            Stage::InputCmd => "Input/Cmd",
            Stage::Perception => "Perception",
            Stage::Ai => "AI",
            Stage::JobMove => "Job/Move",
            Stage::Path => "Path",
            Stage::WorldCa => "World/CA",
            Stage::ClimateEco => "Climate/Eco",
            Stage::StatsHash => "Stats/Hash",
        }
    }

    /// 映射到 C-02 的 Phase 编号与名称。
    pub const fn contract_phase(self) -> &'static str {
        match self {
            Stage::InputCmd => "1 Command",
            Stage::Perception => "3 Perception",
            Stage::Ai => "4 Planning（效用/需求）",
            Stage::JobMove => "5 Adjudicate + 6 Move（JobClaim/JobExec/Combat/Deferred）",
            Stage::Path => "4 Planning（PATH 子步；跨 tick 滞后服务）",
            Stage::WorldCa => "2 Environment（2a；2b 未实现）",
            Stage::ClimateEco => "7 Cycle（ECOLOGY/SETTLEMENT/JOB_CYCLE/ECONOMY/SEASON）",
            Stage::StatsHash => "8 Event（出生应用/STATS/HASH）",
        }
    }

    /// 对应 C-04 阶段的预算（ms，1024² 默认档）。Path 用典型 0.70（硬守卫 1.00）。
    pub const fn contract_budget_ms(self) -> f64 {
        match self {
            Stage::InputCmd => 0.05,   // C-04/STG-1
            Stage::Perception => 0.75, // C-04/STG-3
            Stage::Ai => 0.30,         // C-04/STG-4U
            Stage::JobMove => 0.65,    // C-04/STG-5 0.25 + STG-6 0.40
            Stage::Path => 0.70,       // C-04/STG-4P（守卫 1.00）
            Stage::WorldCa => 0.30,    // C-04/STG-2A（2b 0.50 不在本原型范围）
            Stage::ClimateEco => 0.35, // C-04/STG-7
            Stage::StatsHash => 0.15,  // C-04/STG-8
        }
    }
}

/// 固定工作量预算：纯计数（调用/实体/扩展/格访问），不看墙钟；耗尽即延后并计数，不静默丢。
#[derive(Clone, Copy, Debug)]
pub struct CountBudget {
    pub limit: u32,
    pub used: u32,
    pub hits: u32,
}

impl CountBudget {
    #[inline]
    pub fn new(limit: u32) -> Self {
        Self {
            limit,
            used: 0,
            hits: 0,
        }
    }

    #[inline]
    pub fn take(&mut self, n: u32) -> bool {
        if self.used.saturating_add(n) > self.limit {
            self.hits += 1;
            false
        } else {
            self.used += n;
            true
        }
    }

    #[inline]
    pub fn remaining(&self) -> u32 {
        self.limit.saturating_sub(self.used)
    }
}

// 每 tick 的计数预算上限（1024² 默认档设计值；详见 README）。
pub const CMD_BUDGET: u32 = 32; // 命令条数/tick
pub const PERCEPTION_BUDGET: u32 = 2048; // 感知实体查询次数/tick
pub const AI_BUDGET: u32 = 8192; // needs 更新 + 决策评估次数/tick
pub const JOB_MOVE_BUDGET: u32 = 4096; // Job/Move 实体动作 + 认领次数/tick
pub const PATH_EXPANSION_BUDGET: u32 = 4096; // A* 扩展节点总数/tick
pub const PATH_PER_REQUEST_CAP: u32 = 384; // 单请求扩展上限（C-04/BUD-PATH）
pub const PATH_MAX_PENDING: usize = 512;
pub const WORLD_CA_CELL_BUDGET: u32 = 262_144; // World/CA 格访问总数/tick
pub const FIRE_CELL_BUDGET: u32 = 1024; // 火：Burns 条目处理上限/tick
pub const VEG_CHUNK_BUDGET: u32 = 24; // 植被：到期活跃块上限/tick
pub const WATER_CHUNK_BUDGET: u32 = 4; // 水：淡水活跃块扫描上限/tick
pub const CLIMATE_ECO_BUDGET: u32 = 8192; // 生态检查 + 聚落/经济工作单元/tick
pub const STATS_HASH_BUDGET: u32 = 8192; // 统计 + 出生应用 + 哈希工作单元/tick

#[derive(Clone, Copy, Debug, Default)]
pub struct BudgetStat {
    pub limit: u32, // 最近一次上限（各 tick 常量）
    pub ticks: u64,
    pub sum_used: u64,
    pub max_used: u32,
    pub exhausted_ticks: u64,
}

impl BudgetStat {
    pub fn observe(&mut self, limit: u32, used: u32, exhausted: bool) {
        self.limit = limit;
        self.ticks += 1;
        self.sum_used += used as u64;
        if used > self.max_used {
            self.max_used = used;
        }
        if exhausted {
            self.exhausted_ticks += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn freq_registry_matches_contract_periods() {
        assert_eq!(spec(SystemId::COMMAND_INPUT, 0).period, 1);
        assert_eq!(spec(SystemId::FIRE, 0).period, 1);
        assert_eq!(spec(SystemId::WATER, 0).period, 1);
        assert_eq!(spec(SystemId::PERCEPTION, 0).period, 2);
        assert_eq!(spec(SystemId::PERCEPTION, 1).period, 3);
        assert_eq!(spec(SystemId::PERCEPTION, 2).period, 4);
        assert_eq!(spec(SystemId::ECOLOGY, 0).period, 4);
        assert_eq!(spec(SystemId::SETTLEMENT, 0).period, 16);
        assert_eq!(spec(SystemId::ECONOMY, 0).period, 40);
        assert_eq!(spec(SystemId::REALM, 0).period, 40);
        assert_eq!(spec(SystemId::HASH, 0).period, 50);
        assert_eq!(spec(SystemId::VEGETATION, 0).period, 10);
    }

    #[test]
    fn due_idmod_and_none_and_hash() {
        let seed = 135u64;
        let s4 = spec(SystemId::ECOLOGY, 0);
        for e in 0..32u64 {
            for t in 0..12u64 {
                assert_eq!(due(s4, t, e, seed), t % 4 == e % 4);
            }
        }
        let s1 = spec(SystemId::MOVE, 0);
        assert!(due(s1, 7, 123, seed));
        let sh = spec(SystemId::PERCEPTION, 0);
        // 周期 2：每个实体应在连续 2 tick 中恰好到期 1 次
        let mut due_count = 0;
        for t in 0..2u64 {
            if due(sh, t, 42, seed) {
                due_count += 1;
            }
        }
        assert_eq!(due_count, 1);
        // Hash 错峰与纯取模不同（至少存在一个实体偏移不等于 entity%period）
        let hash_off = (0..20u64).any(|e| {
            let t0 = (0..2u64).find(|&t| due(sh, t, e, seed)).unwrap();
            t0 != e % 2
        });
        assert!(hash_off);
    }

    #[test]
    fn count_budget_never_exceeds_limit() {
        let mut b = CountBudget::new(10);
        assert!(b.take(4));
        assert!(b.take(6));
        assert_eq!(b.used, 10);
        assert!(!b.take(1));
        assert_eq!(b.used, 10);
        assert_eq!(b.hits, 1);
    }
}
