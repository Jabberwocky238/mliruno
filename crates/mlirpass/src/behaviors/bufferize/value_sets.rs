//! 值的并查集：可以列出一个集合的全部成员（上游 `llvm::EquivalenceClasses<Value>`）。

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use mlircontext::ValueId;

/// 值的并查集；没登记过的值自成一个集合
#[derive(Debug, Default, Clone)]
pub(super) struct ValueSets {
    parent: BTreeMap<ValueId, ValueId>,
    /// 代表元 → 成员（按并入先后）
    members: BTreeMap<ValueId, Vec<ValueId>>,
}

impl ValueSets {
    /// 代表元
    pub(super) fn find(&self, v: ValueId) -> ValueId {
        let mut x = v;
        while let Some(&p) = self.parent.get(&x) {
            if p == x {
                break;
            }
            x = p;
        }
        x
    }

    /// 合并两个集合
    pub(super) fn union(&mut self, a: ValueId, b: ValueId) {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra == rb {
            return;
        }
        let mut mb = self.members.remove(&rb).unwrap_or_else(|| alloc::vec![rb]);
        let ma = self.members.entry(ra).or_insert_with(|| alloc::vec![ra]);
        ma.append(&mut mb);
        self.parent.insert(rb, ra);
        self.parent.entry(ra).or_insert(ra);
    }

    /// 同一集合
    pub(super) fn same(&self, a: ValueId, b: ValueId) -> bool {
        self.find(a) == self.find(b)
    }

    /// `v` 所在集合的全部成员
    pub(super) fn members(&self, v: ValueId) -> Vec<ValueId> {
        let r = self.find(v);
        self.members.get(&r).cloned().unwrap_or_else(|| alloc::vec![r])
    }
}
