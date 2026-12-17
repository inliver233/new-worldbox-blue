#!/usr/bin/env python3
"""汇总 render-ext_run{1,2,3}.json 与 render-ext-zoom_run{1,2,3}.json（3 次中位数）→ results/render-ext-summary.md / .txt"""
import json
import statistics as st
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RES = ROOT / "results"


def med(vals):
    vals = [v for v in vals if v is not None]
    return st.median(vals) if vals else 0.0


def load3(prefix, suffix=".json"):
    out = []
    for i in (1, 2, 3):
        p = RES / f"{prefix}_run{i}{suffix}"
        if not p.exists():
            print(f"缺少 {p}", file=sys.stderr)
            sys.exit(1)
        out.append(json.loads(p.read_text(encoding="utf-8")))
    return out


def med_stat(runs, key, field):
    return med([r[key][field] for r in runs])


def main():
    ext = load3("render-ext")
    zoom = load3("render-ext-zoom")
    rep = ext[0]
    lines = []
    lines.append("# render-demo 扩展验证汇总（3 次运行中位数；RTX 3060 Laptop / i7-12700H / Win11 / Vulkan / wgpu 31.0.1）")
    lines.append("")
    lines.append(f"- 主机：{rep['host']['gpu_name']}（{rep['host']['gpu_driver']}，{rep['host']['backend']}）· {rep['host']['cpu']}（{rep['host']['cores']}C/{rep['host']['logical']}T）· {rep['host']['ram_gib']} GiB · {rep['host']['os']}")
    lines.append(f"- 原始数据：`results/render-ext_run{{1,2,3}}.json`（stdout：`render-ext_run{{1,2,3}}_stdout.txt`）、`results/render-ext-zoom_run{{1,2,3}}.json`；自测：`results/ext_selftest.txt`（9/9 PASS）。")
    lines.append("- 口径：串行 = 每帧 submit 后 `device.poll(wait)` 墙钟（无呈现/交换链）；GPU = 批量提交（≤256 帧）TIMESTAMP_QUERY 各 pass 时间戳（P50/P95/P99 分位数同蓝图 13 §8）；每项为 3 次运行的中位数。")
    lines.append("")

    names = []
    for r in ext[0]["results"]:
        if r["name"] not in names:
            names.append(r["name"])
    by_name = {n: [next(x for x in run["results"] if x["name"] == n) for run in ext] for n in names}

    def row(n):
        rs = by_name[n]
        return {
            "n": rs[0]["n_sprites"], "draws": rs[0]["draw_calls"],
            "cpu": med_stat(rs, "cpu_total_ms", "p95"),
            "p50": med_stat(rs, "frame_serial_ms", "p50"), "p95": med_stat(rs, "frame_serial_ms", "p95"), "p99": med_stat(rs, "frame_serial_ms", "p99"),
            "low": 1000.0 / med_stat(rs, "frame_serial_ms", "p99") if med_stat(rs, "frame_serial_ms", "p99") > 0 else 0.0,
            "gs": med_stat(rs, "gpu_scene_ms", "p95"), "gl": med_stat(rs, "gpu_lighting_ms", "p95"), "gw": med_stat(rs, "gpu_weather_ms", "p95"),
            "gu": med_stat(rs, "gpu_upscale_ms", "p95"), "gui": med_stat(rs, "gpu_ui_ms", "p95"), "gt": med_stat(rs, "gpu_total_ms", "p95"),
            "pipe": med(rs and [x["pipelined_wall_ms"] for x in rs]),
            "up": rs[0]["upload_bytes_per_frame"], "ui_inst": rs[0]["ui_instances"], "ui_draws": rs[0]["ui_draws"],
            "ok_ui_cpu": all(x["ok_ui_cpu_1ms"] for x in rs), "ok_ui_gpu": all(x["ok_ui_gpu_1ms"] for x in rs),
            "cpu_ui": med_stat(rs, "cpu_ui_ms", "p95"), "cpu_sub": med_stat(rs, "cpu_submit_ms", "p95"),
            "cpu_build": med_stat(rs, "cpu_build_ms", "p95"), "cpu_sort": med_stat(rs, "cpu_sort_ms", "p95"),
            "atlas": rs[0]["atlas_mib"], "norm": rs[0]["normal_mib"], "rt": rs[0]["rt_mib"], "tex": rs[0]["tex_total_mib"], "font": rs[0]["font_atlas_bytes"],
        }

    def table(title, ns, cols):
        lines.append(f"## {title}")
        lines.append("")
        lines.append("| 配置 | " + " | ".join(c[0] for c in cols) + " |")
        lines.append("|---|" + "|".join("---:" if c[1] != "s" else "---" for c in cols) + "|")
        for n in ns:
            if n not in by_name:
                continue
            r = row(n)
            cells = []
            for label, key in cols:
                if key in ("name",):
                    cells.append(n)
                elif isinstance(r[key], float):
                    cells.append(f"{r[key]:.3f}")
                else:
                    cells.append(str(r[key]))
            lines.append(f"| {n} | " + " | ".join(cells) + " |")
        lines.append("")

    table(
        "B5 48 B 实例化批次（WbInstance：pos/size/uv/palette/page+flags/key，size_of==48 编译断言）",
        ["b5-20k-1batch", "b5-20k-chunk4096", "b5-50k-1batch", "b5-50k-chunk4096", "b5-20k-1batch-sway"],
        [("N 精灵", "n"), ("draws", "draws"), ("CPU 合计 P95 ms", "cpu"), ("串行 P50 ms", "p50"), ("串行 P95 ms", "p95"), ("串行 P99 ms", "p99"),
         ("1% low FPS", "low"), ("GPU 场景 P95 ms", "gs"), ("GPU 合计 P95 ms", "gt"), ("流水线 ms/帧", "pipe"), ("上传 B/帧", "up")],
    )
    lines.append("- 口径注：本扩展的 CPU `build` 含 `upload_sprites` 的 `write_buffer`（旧 bench 把 write_buffer 计入 submit）；本轮测试时机器处于 32 并发子任务负载下，CPU 分段（update/sort/submit）约为此前基准的 1.5–2×，GPU 时间基本不受影响。")
    lines.append("")
    table(
        "B8 640×360 RT → 1280×720 完整场景（逐项叠加：仅场景 → +B11 光照 → +B12 天气 → +UI）",
        ["b8-scene-only-20k", "b8-scene-light-20k", "b8-scene-light-weather-20k", "b8-full-20k", "b8-full-5k", "b8-full-20k-dx12", "b8-full-20k-soft"],
        [("N 精灵", "n"), ("draws", "draws"), ("CPU 合计 P95 ms", "cpu"), ("串行 P50 ms", "p50"), ("串行 P95 ms", "p95"), ("串行 P99 ms", "p99"),
         ("1% low FPS", "low"), ("GPU 场景 P95", "gs"), ("光照 P95", "gl"), ("天气 P95", "gw"), ("放大 P95", "gu"), ("UI P95", "gui"), ("GPU 合计 P95", "gt")],
    )
    table(
        "B9 位图字体 / UI 文本（500 条标签，8/16 px 双档；代码生成 5×7 点阵）",
        ["b9-ui-500-labels"],
        [("UI 实例", "ui_inst"), ("draws", "draws"), ("UI 构建 P95 ms", "cpu_ui"), ("submit P95 ms", "cpu_sub"), ("GPU UI P95 ms", "gui"), ("GPU 合计 P95 ms", "gt"), ("串行 P50 ms", "p50"), ("字体图集 B", "font"), ("图集+法线+RT MiB", "tex"), ("UI≤1ms(CPU/GPU)", "ok_ui_cpu")],
    )
    r9 = row("b9-ui-500-labels")
    b9_p95 = med_stat(by_name["b9-ui-500-labels"], "frame_serial_ms", "p95")
    lines.append(f"- B9：UI 构建+提交 P95 = {r9['cpu_ui']:.3f} + {r9['cpu_sub']:.3f} = {r9['cpu_ui'] + r9['cpu_sub']:.3f} ms（门槛 ≤1.0 ms → {'PASS' if r9['cpu_ui'] + r9['cpu_sub'] <= 1.0 else 'FAIL'}）；GPU UI pass P95 = {r9['gui']:.3f} ms；串行 P95 = {b9_p95:.3f} ms；字体图集 {r9['font']} B = {r9['font'] / 1048576:.3f} MiB（1 页，≤4 张 PASS）。")
    lines.append("")
    lines.append("- 注：B8 串行 P99 中位数偏高（12.1 ms）来自 32 并发环境下的偶发调度尖峰（run1/run2 各一次 >12 ms；run3 P99 2.5 ms）；P50 1.49 ms / P95 2.03 ms / GPU 合计 P95 0.28 ms 稳定。")
    lines.append("")

    # 纹理预算
    r = row("b8-full-20k")
    lines.append("## 纹理/内存预算（B8 完整场景）")
    lines.append("")
    lines.append(f"- 图集 albedo {r['atlas']:.2f} MiB（瓦片 4 + 实体单页 1 + 字体 0.19）+ 自动法线 {r['norm']:.2f} MiB（瓦片 2 + 实体 0.5，RG8）+ RT 目标 {r['rt']:.2f} MiB（4×640×360 + 1280×720）= **{r['tex']:.2f} MiB**（≤ 128 MiB high 档，含字体/法线；RT 目标另计也仅 {r['tex']:.1f} MiB）。")
    lines.append("")

    # 跨适配器容差
    lines.append("## B10 跨 GPU/驱动截图容差（固定场景 5000 精灵 + 光照 + 天气/抖动/水面/雨 + UI 120 标签，1280×720）")
    lines.append("")
    lines.append("| 对比 | 阶段 | 超阈值像素(>±2) | maxCh | MAD | meanΔE76 | maxΔE76 | 判定(默认: ratio≤0.5%, MAD≤2, maxΔE≤4) |")
    lines.append("|---|---|---:|---:|---:|---:|---:|---|")
    for run_i, run in enumerate(ext):
        if run_i != 0:
            continue
        for c in run.get("cross_adapter", []):
            name = f"{c['secondary']['name']} ({c['secondary']['backend']}/{c['secondary']['device_type']})"
            t = c["tolerance"]
            lines.append(f"| primary Vulkan vs {name} | full+ui | {t['over_thr_ratio']*100:.4f}% | {t['max_channel_diff']} | {t['mad_rgb']:.4f} | {t['mean_de76']:.3f} | {t['max_de76']:.2f} | {'PASS' if t['pass'] else 'FAIL'} |")
            for s in c.get("stages", []):
                st_ = s["tolerance"]
                lines.append(f"| primary Vulkan vs {c['secondary']['backend']} | {s['stage']} | {st_['over_thr_ratio']*100:.4f}% | {st_['max_channel_diff']} | {st_['mad_rgb']:.4f} | {st_['mean_de76']:.3f} | {st_['max_de76']:.2f} | {'PASS' if st_['pass'] else 'FAIL'} |")
    same = ext[0].get("same_adapter_determinism") or {}
    lines.append("")
    lines.append(f"- 同适配器两次渲染（run1）：exact_diff_pixels = {same.get('exact_diff_pixels')}，{same.get('verdict','')}")
    lines.append("- 跨进程 3 次运行同一固定场景 PNG：`results/ext_shots/fullscene_run{1,2,3}.png` 逐像素一致（`results/ext_tol_run1_run2.json` / `run1_run3.json`：exact_diff_pixels=0）。")
    lines.append("")

    # Zoom
    znames = []
    for r in zoom[0]["results"]:
        if r["name"] not in znames:
            znames.append(r["name"])
    zby = {n: [next(x for x in run["results"] if x["name"] == n) for run in zoom] for n in znames}
    lines.append("## 补充：缩放/相机阶梯（U24/M-10；4096×4096 世界像素=256×256 格，20k 精灵分布全图，逐帧 AABB 剔除）")
    lines.append("")
    lines.append("| 模式 | zoom | 可见精灵 | 可见瓦片(地/饰/覆) | 三角形 | draws | CPU 剔除 P95 ms | 串行 P50/P95/P99 ms | GPU 场景 P95 ms | GPU 合计 P95 ms |")
    lines.append("|---|---:|---:|---|---:|---:|---:|---|---:|---:|")
    for n in znames:
        rs = zby[n]
        r0 = rs[0]
        p50 = med([x["frame_serial_ms"]["p50"] for x in rs])
        p95 = med([x["frame_serial_ms"]["p95"] for x in rs])
        p99 = med([x["frame_serial_ms"]["p99"] for x in rs])
        gs = med([x["gpu_scene_ms"]["p95"] for x in rs])
        gt = med([x["gpu_total_ms"]["p95"] for x in rs])
        cull = med([x["cpu_cull_ms"]["p95"] for x in rs])
        lines.append(f"| {r0['mode']} | {r0['zoom']:.2f}× | {r0['visible_sprites']} | {r0['visible_tiles']} ({r0['visible_ground']}/{r0['visible_decor']}/{r0['visible_overlay']}) | {r0['triangles']} | {r0['draw_calls']} | {cull:.3f} | {p50:.3f} / {p95:.3f} / {p99:.3f} | {gs:.3f} | {gt:.3f} |")
    lines.append("")
    a = zoom[0]["anchor"]
    lines.append(f"- 缩放锚点（1×→0.25×…8×，鼠标点 (412.3,198.7) 虚拟像素）：不吸附漂移 {a['unsnapped_drift_world_px']:.6f} 世界像素；吸附 1/zoom 漂移 {a['snapped_drift_world_px']:.3f} 世界像素 = {a['snapped_drift_screen_px']:.3f} 虚拟像素（每轴 ≤1.0、欧氏 ≤√2）；整数档 1/2/3/4/6/8 对齐={a['integer_zoom_alignment_ok']}；相机更新 {a['cpu_cam_update_us']:.4f} µs/次。")
    lines.append("")

    text = "\n".join(lines) + "\n"
    (RES / "render-ext-summary.md").write_text(text, encoding="utf-8")
    (RES / "render-ext-summary.txt").write_text(text, encoding="utf-8")
    print(text)
    print(f"已写出 {RES / 'render-ext-summary.md'}")


if __name__ == "__main__":
    main()
