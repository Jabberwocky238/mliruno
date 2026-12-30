//! `AffineVectorize`：affine 循环的超向量化（对应 MLIR 的 `-affine-super-vectorize`）。
//!
//! 同上游的做法：
//! - 先找"可并行"的 `affine.for`：没有迭代参数（或开了 `vectorize-reductions` 且迭代参数都是受支持的归约），
//!   体内只有 affine 读写 / 无副作用的 op / 分配，读写之间没有跨这一层的依赖（保守判定）。
//! - 按向量维数 n 匹配 n 层嵌套的模式 `For(For(..))`：每层要求循环可并行、体可向量化（无 `affine.if`、
//!   元素类型合法、只有 for/if 带 region、无 transfer、读写沿该层下标连续），并与 `test-fastest-varying` 对上。
//! - 匹配按相交分桶，每桶依次尝试（后序：内层先），第一个成功的就停。
//! - 向量化一个嵌套：先序遍历，在原根之后建新的循环嵌套（向量层步长乘向量长度），`affine.load` / `affine.store`
//!   变成 `vector.transfer_read` / `transfer_write`，常量变 splat，循环外的标量广播，其余 op 加宽成向量；
//!   归约循环的结果做 `vector.reduction`；失败时删掉新建的嵌套、原样保留。

mod cursor;
mod matched;
mod pattern;
mod vectorizer;

use functable::Executor;
use crate::analysis::{AffineLoops, Reduction};
use cursor::Cursor;
use crate::behaviors::Combiner as Kind;
use matched::Match;
use pattern::Pattern;
use vectorizer::Vectorizer;

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use mlircontext::OpId;
use mlirformat::dialects::affine;
use mlircontext::StaticSingleAssignment;

use crate::{Behaviors, Pass, PassCx, PassError};

/// 超向量化
pub struct AffineVectorize {
    sizes: Vec<i64>,
    fastest: Vec<i64>,
    reductions: bool,
    behaviors: Behaviors,
}

impl AffineVectorize {
    /// 虚拟向量长度 `sizes`（每维一个）
    pub fn new(sizes: Vec<i64>) -> Self {
        Self { sizes, fastest: Vec::new(), reductions: false, behaviors: Behaviors::upstream() }
    }

    /// 各向量维要对应的 memref 维（从最内维往外数，0 为最内维；`test-fastest-varying`）
    pub fn fastest_varying(mut self, dims: Vec<i64>) -> Self {
        self.fastest = dims;
        self
    }

    /// 用到的行为表（外部方言的组合运算往里登记）
    pub fn behaviors_mut(&mut self) -> &mut Behaviors {
        &mut self.behaviors
    }

    /// 向量化归约循环（`vectorize-reductions`，只支持一维）
    pub fn reductions(mut self, on: bool) -> Self {
        self.reductions = on;
        self
    }
}

impl<E: Executor + Sync> Pass<E> for AffineVectorize {
    fn name(&self) -> &str {
        "affine-super-vectorize"
    }

    fn run(&self, (_, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, root: OpId) -> Result<(), PassError> {
        if !self.fastest.is_empty() && self.fastest.len() != self.sizes.len() {
            return Err(PassError::new(Pass::<E>::name(self), "Fastest varying pattern specified with different size than the vector size."));
        }
        if self.reductions && self.sizes.len() != 1 {
            return Err(PassError::new(Pass::<E>::name(self), "Vectorizing reductions is supported only for 1-D vectors."));
        }
        if self.sizes.iter().any(|&s| s <= 0) {
            return Err(PassError::new(Pass::<E>::name(self), "Vectorization factor must be greater than zero."));
        }
        if self.sizes.is_empty() || self.sizes.len() > 3 {
            return Ok(());
        }
        let funcs: Vec<OpId> = ssa.op(root).preorder().filter(|&o| ssa.op(o).is::<mlirformat::dialects::func::FuncOp>()).collect();
        for f in funcs {
            self.vectorize_func(cx, ssa, f);
        }
        Ok(())
    }
}

impl AffineVectorize {
    fn vectorize_func(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, func: OpId) {
        let ctx = cx.ctx();
        let an = AffineLoops { cx, ssa, combine: self.behaviors.combine() };
        let mut parallel = BTreeSet::new();
        let mut reductions: BTreeMap<OpId, Vec<Reduction>> = BTreeMap::new();
        for l in ssa.op(func).postorder() {
            if !ssa.op(l).is::<affine::ForOp>() {
                continue;
            }
            if let Some(reds) = an.parallel(ctx, l, self.reductions) {
                parallel.insert(l);
                if !reds.is_empty() {
                    reductions.insert(l, reds);
                }
            }
        }
        let fastest = |i: usize| self.fastest.get(i).copied().unwrap_or(-1);
        let pattern = Pattern { an: &an, parallel: &parallel, fastest: &fastest, depth: self.sizes.len() };
        let matches = pattern.matches(func, 0, None);
        let buckets = Match::buckets(ssa, matches);
        for bucket in buckets {
            for m in bucket {
                let mut loop_dim = BTreeMap::new();
                m.assign(0, &mut loop_dim);
                let mut v = Vectorizer::new(cx, ssa, &self.behaviors, &self.sizes, &loop_dim, &reductions);
                if v.nest(ctx, m.op) {
                    break;
                }
            }
        }
    }
}
