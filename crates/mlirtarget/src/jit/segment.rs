//! 段内分配：顺序分配，加按大小分级的空闲表复用回收的空间（SPEC 8.5.2）。只管偏移，不碰内存

use alloc::vec::Vec;

/// 空闲表的级数：第 `k` 级放大小在 `[2^(k + 4), 2^(k + 5))` 的空闲块（最小一级 16 字节起）
const CLASSES: usize = 28;

/// 一段地址（`[start, start + len)`）里的分配器
#[derive(Debug)]
pub(super) struct Segment {
    start: usize,
    len: usize,
    /// 顺序分配到哪了（相对 `start`）
    top: usize,
    /// 各级的空闲块（偏移，大小）
    free: Vec<Vec<(usize, usize)>>,
    /// 已分配出去的字节数（含对齐填充），为 0 时整段空了
    used: usize,
}

/// 大小所在的级
fn class(size: usize) -> usize {
    let bits = usize::BITS - size.max(16).leading_zeros();
    (bits as usize - 5).min(CLASSES - 1)
}

impl Segment {
    pub(super) fn new(start: usize, len: usize) -> Self {
        Self { start, len, top: 0, free: alloc::vec![Vec::new(); CLASSES], used: 0 }
    }

    /// 分配 `size` 字节、按 `align`（2 的幂）对齐，返回（在所在区里的偏移，实际占的字节数）；放不下为 `None`。
    /// 先在空闲表里从够大的级找，找不到再顺序分配
    pub(super) fn alloc(&mut self, size: usize, align: usize) -> Option<(usize, usize)> {
        let size = size.max(1).next_multiple_of(16);
        let align = align.max(16);
        for k in class(size)..CLASSES {
            let list = &mut self.free[k];
            let Some(i) = list.iter().position(|&(off, len)| {
                let at = (self.start + off).next_multiple_of(align) - self.start;
                at + size <= off + len
            }) else {
                continue;
            };
            let (off, len) = list.swap_remove(i);
            let at = (self.start + off).next_multiple_of(align) - self.start;
            // 头尾剩下的还回空闲表
            if at > off {
                self.give_back(off, at - off);
            }
            if at + size < off + len {
                self.give_back(at + size, off + len - at - size);
            }
            self.used += size;
            return Some((self.start + at, size));
        }
        let at = (self.start + self.top).next_multiple_of(align) - self.start;
        if at + size > self.len {
            return None;
        }
        if at > self.top {
            self.give_back(self.top, at - self.top);
        }
        self.top = at + size;
        self.used += size;
        Some((self.start + at, size))
    }

    /// 还回 `alloc` 给出的一块（`at` 为所在区里的偏移，`size` 为 `alloc` 给出的大小）；整段都空了返回 `true`
    /// （调用方可以把整段的物理页还给系统）
    pub(super) fn free(&mut self, at: usize, size: usize) -> bool {
        self.used -= size;
        if self.used == 0 {
            self.top = 0;
            self.free.iter_mut().for_each(Vec::clear);
            return true;
        }
        self.give_back(at - self.start, size);
        false
    }

    /// 整段的范围（所在区里的偏移，字节数）：整段空了时调用方据此归还物理页
    pub(super) fn range(&self) -> (usize, usize) {
        (self.start, self.len)
    }

    fn give_back(&mut self, off: usize, len: usize) {
        if len >= 16 {
            self.free[class(len)].push((off, len));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Segment;

    #[test]
    fn reuse_after_free() {
        let mut s = Segment::new(4096, 1 << 20);
        let (a, la) = s.alloc(100, 16).unwrap();
        let (b, lb) = s.alloc(300, 64).unwrap();
        assert_eq!(a, 4096);
        assert_eq!(b % 64, 0);
        assert!(b >= a + la);
        assert!(!s.free(a, la));
        // 同样大小的再要一块：复用刚还回的
        let (c, _) = s.alloc(100, 16).unwrap();
        assert_eq!(c, a);
        assert!(!s.free(c, la));
        assert!(s.free(b, lb), "全部还回后整段空了");
        assert_eq!(s.alloc(10, 16).unwrap().0, 4096);
    }

    #[test]
    fn full() {
        let mut s = Segment::new(0, 256);
        assert!(s.alloc(200, 16).is_some());
        assert!(s.alloc(100, 16).is_none());
    }
}
