// 生物决策最小逻辑（Rhai 版），与 src/logic.wat 逐位一致；只用整数/定点（4096 = 1.0）
// 参数：8 个只读事实 + neighbors（16 个整数：8 组 (kind, dist)）
//   kind: 0=空 1=猎物(食草) 2=捕食者 3=同类 4=食物/植物
// 返回：(action << 3) | dir；action: 0=闲逛/吃草 1=追猎 2=游荡 3=逃跑；dir: 0..7

fn think(hunger, health, near_prey, near_pred, prey_dist, pred_dist, energy, tick_phase, neighbors) {
    let threat = 0;
    let prey_score = 0;
    let best_dir = 0;
    let best_score = -1000000;
    let flee_w = 0;
    let flee_dir = 0;
    let i = 0;
    while i < 8 {
        let kind = neighbors[i * 2];
        let d = neighbors[i * 2 + 1];
        if d > 255 { d = 255; }
        let closeness = 256 - d;

        if kind == 1 { prey_score += closeness * 3; }
        if kind == 4 { prey_score += closeness; }
        if kind == 2 {
            threat += closeness;
            if closeness > flee_w {
                flee_w = closeness;
                flee_dir = i;
            }
        }

        let w = 0;
        if kind == 1 {
            w = 3;
        } else if kind == 2 {
            w = -2;
        } else if kind == 3 {
            w = 1;
        } else if kind == 4 {
            w = 2;
        }
        let s = w * closeness + (i * 37) % 13;
        if s > best_score {
            best_score = s;
            best_dir = i;
        }
        i += 1;
    }

    let action = 0;
    let dir = best_dir;
    if health < 200 {
        action = 3;
        dir = flee_dir;
    } else if threat > 1200 {
        action = 3;
        dir = flee_dir;
    } else if hunger > 700 && prey_score > 500 {
        action = 1;
        dir = best_dir;
    } else if tick_phase < 120 && energy > 2048 {
        action = 2;
        dir = (tick_phase * 7 + hunger) % 8;
    } else if near_pred > 0 && pred_dist < 32 {
        action = 3;
        dir = flee_dir;
    }
    let out = (action << 3) | dir;
    out
}

// 最小调用开销对照
fn nop() {
    7
}

// 有限步数的长循环：用于验证 max_operations 的确定性中止
fn spin() {
    let x = 0;
    while x < 100000000000 {
        x += 1;
    }
    x
}

// 跨刻状态验证：读写 Scope 里的全局变量 mem / calls（每个实现实例一个 Scope）
fn think_stateful(hunger) {
    mem += hunger;
    calls += 1;
    mem % 1000
}
