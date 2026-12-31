//! 读写之间跨循环迭代的依赖（保守判定）。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{OpId, ValueId};
use mlirformat::{AffineExpr, AffineMap};

use super::AffineLoops;

/// 两次读写之间跨循环 `l` 的依赖（保守：判不了就当有）
///
/// 下标展开成叶子值上的仿射式。定义在 `l` 之外的叶子两边共用；`l` 及其内层的归纳变量等两边各一份。
/// 某一维的差恒为非零常数、或 GCD 判定无整数解时无依赖；某一维的差恰为 `c·(iv_src − iv_dst)` 时依赖不跨 `l` 的迭代。
pub(crate) struct Deps<'q, 'r, 's, 'a> {
    pub(crate) an: &'q AffineLoops<'r, 's, 'a>,
    pub(crate) l: OpId,
}

impl Deps<'_, '_, '_, '_> {
    pub(crate) fn may_depend(&self, a: OpId, b: OpId) -> bool {
        let ctx = self.an.ssa.ctx();
        let an = self.an;
        let (Some((ma, map_a, ops_a, wa)), Some((mb, map_b, ops_b, wb))) = (an.access(ctx, a), an.access(ctx, b)) else { return true };
        if ma != mb || (!wa && !wb) {
            return false;
        }
        let mut leaves = Vec::new();
        let ea = self.exprs(&map_a, &ops_a, &mut leaves);
        let eb = self.exprs(&map_b, &ops_b, &mut leaves);
        if ea.len() != eb.len() {
            return true;
        }
        let n = leaves.len();
        // 变量：叶子 i 在 src 中为 i，在 dst 中若是私有的则为 n + i
        let private: Vec<bool> = leaves.iter().map(|&v| an.defined_inside(v, self.l)).collect();
        let iv = an.iv(self.l);
        let ivp = leaves.iter().position(|&v| v == iv);
        let mut not_carried = false;
        for (x, y) in ea.iter().zip(&eb) {
            let (Some((fx, lx)), Some((fy, ly))) = (x.flatten(n as u32, 0), y.flatten(n as u32, 0)) else { continue };
            if lx != 0 || ly != 0 {
                continue;
            }
            let mut coef = vec![0i64; 2 * n];
            for i in 0..n {
                coef[i] += fx[i];
                let j = if private[i] { n + i } else { i };
                coef[j] -= fy[i];
            }
            let c = fx[n] - fy[n];
            let g = coef.iter().fold(0u64, |g, &k| AffineExpr::gcd(g, k.unsigned_abs()));
            if g == 0 {
                if c != 0 {
                    return false;
                }
                continue;
            }
            if c % (g as i64) != 0 {
                return false;
            }
            if let Some(p) = ivp
                && c == 0
                && coef.iter().enumerate().all(|(k, &v)| v == 0 || k == p || k == n + p)
                && coef[p] != 0
                && coef[p] == -coef[n + p]
            {
                not_carried = true;
            }
        }
        !not_carried
    }

    fn exprs(&self, m: &AffineMap, ops: &[ValueId], leaves: &mut Vec<ValueId>) -> Vec<AffineExpr> {
        let ctx = self.an.ssa.ctx();
        let nd = m.dims as usize;
        let es: Vec<AffineExpr> = ops.iter().map(|&o| self.an.compose(ctx, o, leaves)).collect();
        if es.len() < nd {
            return Vec::new();
        }
        m.results.iter().map(|r| r.replace(&es[..nd], &es[nd..])).collect()
    }
}
