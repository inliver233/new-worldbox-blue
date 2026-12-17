//! Hydrology primitives: Priority-Flood (draft 03 §4.4), distance BFS.
#![forbid(unsafe_code)]

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Output of Priority-Flood. `order` = pop order (parent before child).
#[derive(Clone, Debug)]
pub struct Drain {
    pub out: Vec<u32>,
    pub spill: Vec<i16>,
    pub order: Vec<u32>,
}

/// Priority-Flood fill from the map border (sea level `sea`, typically 0).
///
/// Key packing: `(spill as u64) << 32 | cell as u64` in a min-heap gives the
/// exact `(spill, cell)` total order required for deterministic tie-breaks.
/// Result is bit-identical to `BinaryHeap<Reverse<Q { spill, cell }>>`.
pub fn priority_flood(rock: &[i16], w: u32, h: u32, sea: i16) -> Drain {
    let n = (w * h) as usize;
    let mut out = vec![u32::MAX; n];
    let mut spill = vec![i16::MIN; n];
    let mut order: Vec<u32> = Vec::with_capacity(n);
    let mut heap: BinaryHeap<Reverse<u64>> = BinaryHeap::with_capacity(n / 4 + 1024);

    let mut seed = |c: u32, out: &mut [u32], spill: &mut [i16], heap: &mut BinaryHeap<Reverse<u64>>| {
        let ci = c as usize;
        if out[ci] != u32::MAX {
            return;
        }
        let sp = sea.max(rock[ci]);
        spill[ci] = sp;
        out[ci] = c;
        heap.push(Reverse(((sp as u64) << 32) | c as u64));
    };
    for x in 0..w {
        seed(x, &mut out, &mut spill, &mut heap);
        seed((h - 1) * w + x, &mut out, &mut spill, &mut heap);
    }
    for y in 0..h {
        seed(y * w, &mut out, &mut spill, &mut heap);
        seed(y * w + w - 1, &mut out, &mut spill, &mut heap);
    }
    while let Some(Reverse(key)) = heap.pop() {
        let lv = (key >> 32) as i16;
        let c = key as u32;
        order.push(c);
        let x = c % w;
        let y = c / w;
        // 4-neighbours (up/down/left/right)
        let mut visit = |nb: u32, out: &mut [u32], spill: &mut [i16], heap: &mut BinaryHeap<Reverse<u64>>| {
            let ni = nb as usize;
            if out[ni] != u32::MAX {
                return;
            }
            let sp = lv.max(rock[ni]);
            spill[ni] = sp;
            out[ni] = c;
            heap.push(Reverse(((sp as u64) << 32) | nb as u64));
        };
        if x > 0 {
            visit(c - 1, &mut out, &mut spill, &mut heap);
        }
        if x + 1 < w {
            visit(c + 1, &mut out, &mut spill, &mut heap);
        }
        if y > 0 {
            visit(c - w, &mut out, &mut spill, &mut heap);
        }
        if y + 1 < h {
            visit(c + w, &mut out, &mut spill, &mut heap);
        }
    }
    debug_assert_eq!(order.len(), n);
    Drain { out, spill, order }
}

/// Multi-source 4-neighbour BFS distance field (saturating u8, 255 = unreachable).
/// `is_src[i]` marks source cells (distance 0).
pub fn dist_bfs(is_src: &[u8], w: u32, h: u32) -> Vec<u8> {
    let n = (w * h) as usize;
    let mut dist = vec![u8::MAX; n];
    let mut queue: Vec<u32> = Vec::with_capacity(n / 4 + 16);
    for i in 0..n {
        if is_src[i] != 0 {
            dist[i] = 0;
            queue.push(i as u32);
        }
    }
    let mut head = 0usize;
    while head < queue.len() {
        let c = queue[head];
        head += 1;
        let d = dist[c as usize];
        if d == u8::MAX {
            continue;
        }
        let nd = d.saturating_add(1);
        let x = c % w;
        let y = c / w;
        let mut visit = |nb: u32, dist: &mut [u8], queue: &mut Vec<u32>| {
            let ni = nb as usize;
            if dist[ni] == u8::MAX {
                dist[ni] = nd;
                queue.push(nb);
            }
        };
        if x > 0 {
            visit(c - 1, &mut dist, &mut queue);
        }
        if x + 1 < w {
            visit(c + 1, &mut dist, &mut queue);
        }
        if y > 0 {
            visit(c - w, &mut dist, &mut queue);
        }
        if y + 1 < h {
            visit(c + w, &mut dist, &mut queue);
        }
    }
    dist
}

/// 4-neighbour indices helper (fixed order: W, E, N, S).
#[inline]
pub fn for_each_neighbor4(x: u32, y: u32, w: u32, h: u32, mut f: impl FnMut(u32)) {
    if x > 0 {
        f(y * w + x - 1);
    }
    if x + 1 < w {
        f(y * w + x + 1);
    }
    if y > 0 {
        f((y - 1) * w + x);
    }
    if y + 1 < h {
        f((y + 1) * w + x);
    }
}
