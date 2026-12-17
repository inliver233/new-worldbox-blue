;; 生物决策最小逻辑（WASM 版），与 src/logic.rhai 逐位一致；只用 i32 整数/定点（4096 = 1.0）
;; 内存布局（think 的 ptr 指向的事实块，24 个 i32 = 96 字节，小端）：
;;   +0  hunger      +4  health      +8  near_prey   +12 near_pred
;;   +16 prey_dist   +20 pred_dist   +24 energy      +28 tick_phase
;;   +32..+95  neighbors[0..8]：每项 8 字节 = (kind: i32, dist: i32)
;;     kind: 0=空 1=猎物(食草) 2=捕食者 3=同类 4=食物/植物
;; 返回：(action << 3) | dir；action: 0=闲逛/吃草 1=追猎 2=游荡 3=逃跑；dir: 0..7
(module
  (memory (export "memory") 1)

  (func (export "think") (param $p i32) (result i32)
    (local $i i32) (local $kind i32) (local $d i32) (local $closeness i32)
    (local $threat i32) (local $prey i32) (local $best i32) (local $best_dir i32)
    (local $flee_w i32) (local $flee_dir i32) (local $w i32) (local $s i32)
    (local $addr i32) (local $action i32) (local $dir i32)
    (local $hunger i32) (local $health i32) (local $near_pred i32)
    (local $pred_dist i32) (local $energy i32) (local $phase i32)

    (local.set $best (i32.const -1000000))
    (local.set $i (i32.const 0))
    (block $brk
      (loop $lp
        (br_if $brk (i32.ge_s (local.get $i) (i32.const 8)))
        (local.set $addr
          (i32.add (i32.add (local.get $p) (i32.const 32))
                   (i32.shl (local.get $i) (i32.const 3))))
        (local.set $kind (i32.load (local.get $addr)))
        (local.set $d (i32.load offset=4 (local.get $addr)))
        (if (i32.gt_s (local.get $d) (i32.const 255))
          (then (local.set $d (i32.const 255))))
        (local.set $closeness (i32.sub (i32.const 256) (local.get $d)))

        (if (i32.eq (local.get $kind) (i32.const 1))
          (then (local.set $prey
            (i32.add (local.get $prey)
                     (i32.mul (local.get $closeness) (i32.const 3))))))
        (if (i32.eq (local.get $kind) (i32.const 4))
          (then (local.set $prey (i32.add (local.get $prey) (local.get $closeness)))))
        (if (i32.eq (local.get $kind) (i32.const 2))
          (then
            (local.set $threat (i32.add (local.get $threat) (local.get $closeness)))
            (if (i32.gt_s (local.get $closeness) (local.get $flee_w))
              (then
                (local.set $flee_w (local.get $closeness))
                (local.set $flee_dir (local.get $i))))))

        (local.set $w (i32.const 0))
        (if (i32.eq (local.get $kind) (i32.const 1)) (then (local.set $w (i32.const 3))))
        (if (i32.eq (local.get $kind) (i32.const 2)) (then (local.set $w (i32.const -2))))
        (if (i32.eq (local.get $kind) (i32.const 3)) (then (local.set $w (i32.const 1))))
        (if (i32.eq (local.get $kind) (i32.const 4)) (then (local.set $w (i32.const 2))))
        (local.set $s
          (i32.add
            (i32.mul (local.get $w) (local.get $closeness))
            (i32.rem_s (i32.mul (local.get $i) (i32.const 37)) (i32.const 13))))
        (if (i32.gt_s (local.get $s) (local.get $best))
          (then
            (local.set $best (local.get $s))
            (local.set $best_dir (local.get $i))))
        (local.set $i (i32.add (local.get $i) (i32.const 1)))
        (br $lp)))

    (local.set $hunger (i32.load (local.get $p)))
    (local.set $health (i32.load offset=4 (local.get $p)))
    (local.set $near_pred (i32.load offset=12 (local.get $p)))
    (local.set $pred_dist (i32.load offset=20 (local.get $p)))
    (local.set $energy (i32.load offset=24 (local.get $p)))
    (local.set $phase (i32.load offset=28 (local.get $p)))

    (local.set $action (i32.const 0))
    (local.set $dir (local.get $best_dir))

    (if (i32.lt_s (local.get $health) (i32.const 200))
      (then
        (local.set $action (i32.const 3))
        (local.set $dir (local.get $flee_dir)))
      (else
        (if (i32.gt_s (local.get $threat) (i32.const 1200))
          (then
            (local.set $action (i32.const 3))
            (local.set $dir (local.get $flee_dir)))
          (else
            (if (i32.and
                  (i32.gt_s (local.get $hunger) (i32.const 700))
                  (i32.gt_s (local.get $prey) (i32.const 500)))
              (then
                (local.set $action (i32.const 1))
                (local.set $dir (local.get $best_dir)))
              (else
                (if (i32.and
                      (i32.lt_s (local.get $phase) (i32.const 120))
                      (i32.gt_s (local.get $energy) (i32.const 2048)))
                  (then
                    (local.set $action (i32.const 2))
                    (local.set $dir
                      (i32.rem_s
                        (i32.add
                          (i32.mul (local.get $phase) (i32.const 7))
                          (local.get $hunger))
                        (i32.const 8))))
                  (else
                    (if (i32.and
                          (i32.gt_s (local.get $near_pred) (i32.const 0))
                          (i32.lt_s (local.get $pred_dist) (i32.const 32)))
                      (then
                        (local.set $action (i32.const 3))
                        (local.set $dir (local.get $flee_dir))))))))))))

    (local.set $action (i32.and (local.get $action) (i32.const 7)))
    (i32.or (i32.shl (local.get $action) (i32.const 3)) (local.get $dir)))

  ;; 最小调用开销对照
  (func (export "nop") (result i32)
    (i32.const 7))

  ;; 忙循环：用于验证燃料计的确定性中止
  (func (export "spin") (result i32)
    (local $i i32)
    (local.set $i (i32.const 0))
    (loop $l
      (local.set $i (i32.add (local.get $i) (i32.const 1)))
      (br $l))
    (local.get $i))
)
