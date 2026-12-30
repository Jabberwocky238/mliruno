//! 行为 `Bits`：整数值的位——**已知位**（结果高几位一定是 0、是不是自己低几位的符号扩展）与**所需位**（使用者只看
//! 操作数的低几位）。按具体 op 结构体实现（[`Bits`]），注册表 [`BitsTable`] 由用到它的 pass 保存；分析不限方言：
//! - [`BitsTable::known`]：前向，块参数取各前驱传来的值的交汇，乐观初值迭代到不动点（不收敛则全当未知）；
//! - [`BitsTable::demanded`]：后向，从使用者往回推到不动点；
//! - 窄寄存器（如 aarch64 的 `w`：写入清高 32 位）登记成数据（[`BitsTable::narrow`]），分析统一按结果类型收紧已知位，
//!   不必每个 op 各写一遍。
//!
//! 用到它的：机器层的扩展消除（`aarch64-ext-elim`、`x86-ext-elim`，共用 [`BitsTable::eliminate_funcs`]）。

#[cfg(feature = "dialect-aarch64")]
mod aarch64;
#[cfg(feature = "dialect-x86")]
mod x86;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::marker::PhantomData;

use mlircontext::{IdMap, Op, OpId, RegionId, Ty, TypeData, ValueId, Context};
use mlircontext::StaticSingleAssignment;
use mlirformat::{Entry, Table, Typed};

use super::BranchTable;

/// 一个值的已知位：`zero` 位往上都是 0；`sign`：值等于自己低 `sign` 位的符号扩展。都是 64 时什么也不知道
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Known {
    pub(crate) zero: u8,
    pub(crate) sign: u8,
}

impl Known {
    /// 什么也不知道
    pub(crate) const UNKNOWN: Known = Known { zero: 64, sign: 64 };
    /// 还没算到（乐观初值：值是 0）
    const BOTTOM: Known = Known { zero: 0, sign: 1 };

    /// 低 `w` 位零扩展来的
    pub(crate) fn zext(w: u8) -> Self {
        Known { zero: w.min(64), sign: (w + 1).min(64) }
    }

    /// 低 `w` 位符号扩展来的
    pub(crate) fn sext(w: u8) -> Self {
        Known { zero: 64, sign: w.min(64) }
    }

    /// 常量
    pub(crate) fn constant(v: u64) -> Self {
        let zero = (64 - v.leading_zeros()) as u8;
        let sign = if (v as i64) < 0 { (65 - v.leading_ones()) as u8 } else { (zero + 1).min(64) };
        Known { zero, sign }
    }

    /// 交汇：取较宽者
    pub(crate) fn join(self, o: Known) -> Known {
        Known { zero: self.zero.max(o.zero), sign: self.sign.max(o.sign) }
    }
}

/// 分析中途各值的已知位（[`Bits::known`] 经它问操作数）
pub(crate) struct KnownMap {
    map: IdMap<ValueId, Known>,
    /// 没记的值：迭代中是乐观初值，分析结果里是未知
    default: Known,
}

impl KnownMap {
    pub(crate) fn get(&self, v: ValueId) -> Known {
        self.map.get(&v).copied().unwrap_or(self.default)
    }
}

/// 扩展：把 `src` 的低 `width` 位零 / 符号扩展到整个寄存器
#[derive(Clone, Copy)]
pub(crate) struct Ext {
    pub(crate) src: ValueId,
    pub(crate) width: u8,
    pub(crate) signed: bool,
}

/// 整数位的行为（缺省：什么也不知道、要全部位）
pub(crate) trait Bits<'a>: Op {
    /// 结果（第一个）的已知位；操作数的已知位经 `k` 问
    fn known(&self, _ssa: &StaticSingleAssignment<'_>, _k: &KnownMap) -> Known {
        Known::UNKNOWN
    }

    /// 结果只被看低 `r` 位时，操作数 `v` 要看低几位
    fn demand(&self, _v: ValueId, _r: u8) -> u8 {
        64
    }

    /// 是不是扩展（`uxtb` / `sxtw` 一类）
    fn ext(&self) -> Option<Ext> {
        None
    }

    /// 常量物化：结果的确切值；`prev` 是 [`Bits::constant_input`] 那个操作数的常量值（`movk` 改的前一个值）
    fn constant(&self, _prev: Option<u64>) -> Option<u64> {
        None
    }

    /// 常量物化链里的前一个值（`movk` 的 `rd_in`）
    fn constant_input(&self) -> Option<ValueId> {
        None
    }
}

/// [`BitsTable`] 的表项：知道具体类型
trait BitsHandler: Send + Sync {
    fn known(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, k: &KnownMap) -> Known;
    fn demand(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, v: ValueId, r: u8) -> u8;
    fn ext(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Ext>;
    fn constant(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, table: &BitsTable) -> Option<u64>;
}

impl<T: for<'a> Bits<'a>> BitsHandler for Typed<T> {
    fn known(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, k: &KnownMap) -> Known {
        ssa.op(op).get::<T>().map_or(Known::UNKNOWN, |t| t.known(ssa, k))
    }

    fn demand(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, v: ValueId, r: u8) -> u8 {
        ssa.op(op).get::<T>().map_or(64, |t| t.demand(v, r))
    }

    fn ext(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Ext> {
        ssa.op(op).get::<T>()?.ext()
    }

    fn constant(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, table: &BitsTable) -> Option<u64> {
        let t = ssa.op(op).get::<T>()?;
        let prev = match t.constant_input() {
            Some(v) => Some(table.constant(ssa, ssa.value(v).defining_op()?)?),
            None => None,
        };
        t.constant(prev)
    }
}

/// op `T` 的已知位与所需位由两个函数给，不是扩展也不是常量物化（见 [`BitsTable::on`]）
struct ByFn<T, K, D> {
    known: K,
    demand: D,
    _o: PhantomData<fn() -> T>,
}

impl<T: Op, K, D> BitsHandler for ByFn<T, K, D>
where
    K: Fn(&T, &KnownMap) -> Known + Send + Sync,
    D: Fn(&T, ValueId, u8) -> u8 + Send + Sync,
{
    fn known(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, k: &KnownMap) -> Known {
        ssa.op(op).get::<T>().map_or(Known::UNKNOWN, |t| (self.known)(&t, k))
    }

    fn demand(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, v: ValueId, r: u8) -> u8 {
        ssa.op(op).get::<T>().map_or(64, |t| (self.demand)(&t, v, r))
    }

    fn ext(&self, _: &StaticSingleAssignment<'_>, _: OpId) -> Option<Ext> {
        None
    }

    fn constant(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: &BitsTable) -> Option<u64> {
        None
    }
}

impl<T: for<'a> Bits<'a> + 'static> Entry<T> for dyn BitsHandler {
    fn entry() -> Box<Self> {
        Box::new(Typed::<T>::new())
    }
}

/// "整数位"的注册表：完整 op 名 → 实现；窄寄存器类型名 → 位数
#[derive(Default)]
pub(crate) struct BitsTable {
    table: Table<dyn BitsHandler>,
    narrow: Vec<(String, u8)>,
    /// 多结果的 op（值 + 标志）也按值结果的类型收紧已知位（[`BitsTable::narrow_multi`]）
    narrow_multi: bool,
}

impl BitsTable {
    /// aarch64 机器方言（`w` 寄存器 32 位）
    #[cfg(feature = "dialect-aarch64")]
    pub(crate) fn aarch64() -> Self {
        let mut t = Self::default();
        aarch64::register(&mut t);
        t
    }

    /// x86 机器方言（32 位形式的写清高 32 位）
    #[cfg(feature = "dialect-x86")]
    pub(crate) fn x86() -> Self {
        let mut t = Self::default();
        x86::register(&mut t);
        t
    }

    /// 登记 op `T`
    pub(crate) fn add<T: for<'a> Bits<'a> + 'static>(&mut self) -> &mut Self {
        self.table.add::<T>();
        self
    }

    /// 登记 op `T`，结果的已知位由 `known`、操作数的所需位由 `demand` 给（见 [`Bits`] 的同名方法）
    #[cfg(feature = "dialect-aarch64")]
    fn on<T: Op + 'static>(&mut self, known: impl Fn(&T, &KnownMap) -> Known + Send + Sync + 'static, demand: impl Fn(&T, ValueId, u8) -> u8 + Send + Sync + 'static) {
        self.table.push(Typed::<T>::name(), Box::new(ByFn { known, demand, _o: PhantomData }));
    }

    /// 类型名为 `name` 的值只有低 `bits` 位（写入时清高位，如 aarch64 的 `w`）
    pub(crate) fn narrow(&mut self, name: &str, bits: u8) -> &mut Self {
        self.narrow.push((String::from(name), bits));
        self
    }

    /// 多结果的 op（x86 的运算：值 + `eflags`）也按各结果的类型收紧已知位：窄寄存器的结果高位为 0，其余未知
    pub(crate) fn narrow_multi(&mut self) -> &mut Self {
        self.narrow_multi = true;
        self
    }

    fn width_of(&self, ctx: &Context, ty: Ty) -> Option<u8> {
        let TypeData::Extended { name, .. } = ctx.ty_data(ty) else { return None };
        self.narrow.iter().find(|(n, _)| n == ctx.sym_str(*name)).map(|&(_, b)| b)
    }

    /// `op` 是不是扩展
    pub(crate) fn ext(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Ext> {
        self.table.handler(ssa, op)?.ext(ssa, op)
    }

    /// `op` 物化的常量值（沿 `movk` 链往前）
    pub(crate) fn constant(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<u64> {
        self.table.handler(ssa, op)?.constant(ssa, op, self)
    }

    /// 区域 `region` 里各值的已知位（前向；块参数取各前驱传来的值的交汇；没有前驱的块参数未知）
    pub(crate) fn known(&self, ssa: &StaticSingleAssignment<'_>, region: RegionId, branches: &BranchTable) -> KnownMap {
        let ctx = ssa.ctx();
        let blocks = ssa.region(region).blocks().to_vec();
        let ops: Vec<OpId> = blocks.iter().flat_map(|&b| ssa.block(b).ops().collect::<Vec<_>>()).collect();
        let mut k = KnownMap { map: IdMap::default(), default: Known::BOTTOM };
        for _ in 0..64 {
            let mut changed = false;
            let mut set = |k: &mut KnownMap, v: ValueId, x: Known| {
                if k.map.get(&v) != Some(&x) {
                    k.map.insert(v, x);
                    changed = true;
                }
            };
            for &b in &blocks {
                let preds = ssa.block(b).preds();
                for (i, &a) in ssa.block(b).args().iter().enumerate() {
                    let mut x = if preds.is_empty() { Known::UNKNOWN } else { Known::BOTTOM };
                    for p in preds {
                        x = match branches.operands(ssa, p.op, p.index as usize).and_then(|vs| vs.get(i).copied()) {
                            Some(v) => x.join(k.get(v)),
                            None => Known::UNKNOWN,
                        };
                    }
                    set(&mut k, a, x);
                }
            }
            for &o in &ops {
                let rs = ssa.op(o).results().to_vec();
                if rs.len() != 1 {
                    for r in rs {
                        let x = match self.width_of(ctx, ssa.value(r).ty()) {
                            Some(w) if self.narrow_multi => Known::zext(w),
                            _ => Known::UNKNOWN,
                        };
                        set(&mut k, r, x);
                    }
                    continue;
                }
                let mut x = self.table.handler(ssa, o).map_or(Known::UNKNOWN, |h| h.known(ssa, o, &k));
                // 窄寄存器写入清高位。已知位一律按整个（64 位）寄存器看：高位清零后，op 在窄宽度里的符号扩展
                // 在整个寄存器上就不成立了（如 `ldrsb w` 的负数），所以只留零扩展
                if let Some(w) = self.width_of(ctx, ssa.value(rs[0]).ty()) {
                    x = Known::zext(x.zero.min(w));
                }
                set(&mut k, rs[0], x);
            }
            if !changed {
                k.default = Known::UNKNOWN;
                return k;
            }
        }
        // 没收敛：乐观值不可信，全当未知
        KnownMap { map: IdMap::default(), default: Known::UNKNOWN }
    }

    /// 区域 `region` 里各 op 结果的所需位（后向，从 0 往上涨到不动点；不认识的使用者要全部 64 位）
    pub(crate) fn demanded(&self, ssa: &StaticSingleAssignment<'_>, region: RegionId) -> IdMap<ValueId, u8> {
        let ops: Vec<OpId> = ssa.region(region).blocks().iter().flat_map(|&b| ssa.block(b).ops().collect::<Vec<_>>()).collect();
        let mut dem: IdMap<ValueId, u8> = IdMap::default();
        loop {
            let mut changed = false;
            for &o in ops.iter().rev() {
                if ssa.op(o).results().len() != 1 {
                    continue;
                }
                let v = ssa.op(o).results()[0];
                let mut d = 0u8;
                for u in ssa.value(v).uses() {
                    let r = if ssa.op(u.op).results().len() == 1 { dem.get(&ssa.op(u.op).results()[0]).copied().unwrap_or(0) } else { 64 };
                    d = d.max(self.table.handler(ssa, u.op).map_or(64, |h| h.demand(ssa, u.op, v, r)));
                    if d >= 64 {
                        break;
                    }
                }
                if dem.get(&v).copied().unwrap_or(0) != d {
                    dem.insert(v, d);
                    changed = true;
                }
            }
            if !changed {
                return dem;
            }
        }
    }

    /// 扩展消除（各机器方言的 ext-elim 共用）：`root` 里每个函数反复做 [`Self::eliminate`]，删一个扩展可能让另一个
    /// 也能删（链、所需位变小），做到不再变（至多 8 遍）
    pub(crate) fn eliminate_funcs(&self, ssa: &mut StaticSingleAssignment<'_>, root: OpId, branches: &BranchTable, replaceable: impl Fn(&StaticSingleAssignment<'_>, ValueId, ValueId) -> bool) {
        let funcs: Vec<OpId> = ssa.op(root).preorder().filter(|&o| ssa.op(o).is::<mlirformat::dialects::func::FuncOp>()).collect();
        for f in funcs {
            let Some(&region) = ssa.op(f).regions().first() else { continue };
            for _ in 0..8 {
                if !self.eliminate(ssa, region, branches, &replaceable) {
                    break;
                }
            }
        }
    }

    /// 扩展消除的一遍（`replaceable`：扩展的结果能不能直接换成源值）：先按已知位删、合并扩展链（都不改值本身），有改动就返回（下一遍重算）；
    /// 没有时再按所需位删（会改高位，已知位由此过时，所以放在最后）。有改动返回 `true`
    #[inline(never)]
    fn eliminate(&self, ssa: &mut StaticSingleAssignment<'_>, region: RegionId, branches: &BranchTable, replaceable: impl Fn(&StaticSingleAssignment<'_>, ValueId, ValueId) -> bool) -> bool {
        let ops: Vec<OpId> = ssa.region(region).blocks().iter().flat_map(|&b| ssa.block(b).ops().collect::<Vec<_>>()).collect();
        let known = self.known(ssa, region, branches);
        let mut changed = false;
        for &o in &ops {
            if !ssa.op(o).exists() {
                continue;
            }
            let Some(e) = self.ext(ssa, o) else { continue };
            let r = ssa.op(o).results()[0];
            let src: Known = known.get(e.src);
            let redundant = if e.signed { src.sign <= e.width } else { src.zero <= e.width };
            if redundant && replaceable(ssa, r, e.src) {
                ssa.value_mut(r).replace_all_uses(e.src);
                ssa.op_mut(o).erase();
                changed = true;
                continue;
            }
            // 扩展套扩展：内层扩展不少于 w 位时低 w 位不变，外层直接读内层的源
            if let Some(d) = ssa.value(e.src).defining_op()
                && let Some(inner) = self.ext(ssa, d)
                && inner.width >= e.width
                && replaceable(ssa, e.src, inner.src)
            {
                ssa.op_mut(o).set_operand(0, inner.src);
                if ssa.value(e.src).uses().is_empty() {
                    ssa.op_mut(d).erase();
                }
                changed = true;
            }
        }
        if changed {
            return true;
        }
        // 按所需位删：使用者都只看低 w 位。删掉的扩展的使用者改读源值，要的仍不多于 w 位，所以这一批彼此不冲突
        let dem = self.demanded(ssa, region);
        for &o in &ops {
            let Some(e) = self.ext(ssa, o) else { continue };
            let r = ssa.op(o).results()[0];
            if dem.get(&r).copied().unwrap_or(0) <= e.width && replaceable(ssa, r, e.src) {
                ssa.value_mut(r).replace_all_uses(e.src);
                ssa.op_mut(o).erase();
                changed = true;
            }
        }
        changed
    }
}
