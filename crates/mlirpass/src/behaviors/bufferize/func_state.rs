//! 函数边界的分析结果（上游 `FuncAnalysisState`）：每个 `func.func` 的哪些张量参数被读 / 写，
//! 哪些返回值与哪个参数等价、与哪些参数别名。调用处据此回答读写与别名。

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use mlircontext::OpId;

/// 函数边界的分析结果
#[derive(Debug, Default, Clone)]
pub struct FuncState {
    /// 分析过的函数：`true` 已分析完，`false` 正在分析
    analyzed: BTreeMap<OpId, bool>,
    /// 返回值下标 → 与之等价的参数下标
    equivalent: BTreeMap<OpId, BTreeMap<usize, usize>>,
    /// 参数下标 → 可能与之别名的返回值下标
    aliasing: BTreeMap<OpId, BTreeMap<usize, Vec<usize>>>,
    read: BTreeMap<OpId, BTreeSet<usize>>,
    written: BTreeMap<OpId, BTreeSet<usize>>,
}

impl FuncState {
    /// 开始分析函数 `f`（上游 `startFunctionAnalysis`）
    pub fn start(&mut self, f: OpId) {
        self.analyzed.insert(f, false);
        self.equivalent.entry(f).or_default();
        self.aliasing.entry(f).or_default();
        self.read.entry(f).or_default();
        self.written.entry(f).or_default();
    }

    /// 函数 `f` 分析完了
    pub fn finish(&mut self, f: OpId) {
        self.analyzed.insert(f, true);
    }

    /// 函数 `f` 已分析完（否则调用处按最保守回答）
    pub fn analyzed(&self, f: OpId) -> bool {
        self.analyzed.get(&f).copied().unwrap_or(false)
    }

    /// 与第 `ret` 个返回值等价的参数
    pub fn equivalent_arg(&self, f: OpId, ret: usize) -> Option<usize> {
        self.equivalent.get(&f)?.get(&ret).copied()
    }

    pub fn set_equivalent(&mut self, f: OpId, ret: usize, arg: usize) {
        self.equivalent.entry(f).or_default().insert(ret, arg);
    }

    /// 可能与第 `arg` 个参数别名的返回值
    pub fn aliasing_returns(&self, f: OpId, arg: usize) -> &[usize] {
        self.aliasing.get(&f).and_then(|m| m.get(&arg)).map_or(&[], Vec::as_slice)
    }

    pub fn add_aliasing(&mut self, f: OpId, arg: usize, ret: usize) {
        self.aliasing.entry(f).or_default().entry(arg).or_default().push(ret);
    }

    /// 第 `arg` 个参数被读
    pub fn reads(&self, f: OpId, arg: usize) -> bool {
        self.read.get(&f).is_some_and(|s| s.contains(&arg))
    }

    /// 第 `arg` 个参数被写
    pub fn writes(&self, f: OpId, arg: usize) -> bool {
        self.written.get(&f).is_some_and(|s| s.contains(&arg))
    }

    pub fn set_access(&mut self, f: OpId, arg: usize, read: bool, written: bool) {
        if read {
            self.read.entry(f).or_default().insert(arg);
        }
        if written {
            self.written.entry(f).or_default().insert(arg);
        }
    }
}
