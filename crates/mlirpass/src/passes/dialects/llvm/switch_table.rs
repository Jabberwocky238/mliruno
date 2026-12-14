//! `SwitchToTable`（`llvm-switch-to-table`，同 LLVM SimplifyCFG 的 `SwitchToLookupTable`）：`llvm.switch` 的各个去向都只是
//! 给合流块传常量时，换成按下标读常量数组，连分支一起去掉。
//!
//! - 去向：合流块本身，或只有一条 `llvm.br ^合流(常量..)`、前驱都是这个 switch 的块；全部去向（含 default）汇到同一个合流块；
//! - case 至少 3 个，case 值的跨度 ≤ 256 且 ≤ case 数的两倍（够稠密）；default 是只有 `llvm.unreachable` 的块时没有缺省值；
//! - 每个合流参数一张表（`private constant` 全局量，跨度内没有 case 的位置填缺省值）；各去向传的同一个常量不建表；
//!   有缺省值时下标越界先钳到 0 再读（不越界读），读出的值再按越界选缺省值。
//!
//! 要在模块里加全局量，在模块层跑（各函数依次处理）。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, BlockId, Extended, OpId, Str, Type, ValueId};
use mlirformat::dialects::{builtin, llvm};
use mlirformat::{At, Exec, SsaCfg};

use super::super::super::conversions::{case_values, Build};
use crate::{BranchTable, Pass, PassCx, PassError};

/// case 值跨度的上限
const MAX_RANGE: i64 = 256;

/// switch 换成查表
#[derive(Default)]
pub struct SwitchToTable;

impl SwitchToTable {
    pub fn new() -> Self {
        Self
    }
}

/// 常量的字面量（整数或浮点；`dense<[..]>` 里的写法）
fn literal(ssa: &SsaCfg<'_>, v: ValueId) -> Option<String> {
    let c = ssa.value(v).defining::<llvm::ConstantOp>()?;
    match &c.value {
        Attribute::Int { lit, .. } | Attribute::Float { lit, .. } => Some(String::from(lit.trim())),
        Attribute::Bool(b) => Some(String::from(if *b { "1" } else { "0" })),
        _ => None,
    }
}

/// 去向 `t`（switch 的第 `k` 个后继）：最终的合流块与传给它的值
fn resolve(ssa: &SsaCfg<'_>, branches: &BranchTable, sw: OpId, k: usize, t: BlockId) -> Option<(BlockId, Vec<ValueId>)> {
    let blk = ssa.block(t);
    let only = blk.first_op().filter(|&o| Some(o) == blk.last_op());
    if let Some(br) = only.and_then(|o| ssa.op(o).get::<llvm::BrOp>())
        && blk.args().is_empty()
        && blk.preds().iter().all(|u| u.op == sw)
    {
        return Some((br.dest, br.dest_operands));
    }
    Some((t, branches.operands(ssa, sw, k)?))
}

/// 只有 `llvm.unreachable` 的块
fn unreachable_block(ssa: &SsaCfg<'_>, b: BlockId) -> bool {
    let blk = ssa.block(b);
    blk.first_op().is_some_and(|o| Some(o) == blk.last_op() && ssa.op(o).is::<llvm::UnreachableOp>())
}

impl Pass for SwitchToTable {
    fn name(&self) -> &str {
        "llvm-switch-to-table"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        if !ssa.op(op).is::<builtin::ModuleOp>() {
            return Ok(());
        }
        let branches = BranchTable::upstream();
        let funcs: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).is::<llvm::LLVMFuncOp>()).collect();
        let mut taken: Vec<String> = ssa.op(op).preorder().filter_map(|o| ssa.op(o).get::<llvm::GlobalOp>().map(|g| g.sym_name)).collect();
        for f in funcs {
            let fname = match ssa.op(f).get::<llvm::LLVMFuncOp>().map(|x| x.sym_name) {
                Some(Attribute::Str { lit, .. }) => String::from(&*lit),
                _ => continue,
            };
            let switches: Vec<OpId> = ssa.op(f).preorder().filter(|&o| ssa.op(o).is::<llvm::SwitchOp>()).collect();
            for sw in switches {
                let Some(s) = ssa.op(sw).get::<llvm::SwitchOp>() else { continue };
                let Some(vals) = case_values(&s.case_values) else { continue };
                if vals.len() < 3 || vals.len() != s.case_destinations.len() {
                    continue;
                }
                let (lo, hi) = (*vals.iter().min().expect("非空"), *vals.iter().max().expect("非空"));
                let Some(range) = hi.checked_sub(lo).and_then(|r| r.checked_add(1)) else { continue };
                if range > MAX_RANGE || range > 2 * vals.len() as i64 {
                    continue;
                }
                // 各去向：后继 0 是 default，之后依次是各 case
                let succs = ssa.op(sw).successors().to_vec();
                if succs.first() != Some(&s.default_destination) {
                    continue;
                }
                let has_default = !unreachable_block(ssa, s.default_destination);
                let mut merge: Option<BlockId> = None;
                let mut rows: Vec<Vec<ValueId>> = Vec::new();
                let mut ok = true;
                for (k, &t) in succs.iter().enumerate() {
                    if k == 0 && !has_default {
                        rows.push(Vec::new());
                        continue;
                    }
                    match resolve(ssa, &branches, sw, k, t) {
                        Some((m, ops)) if merge.is_none_or(|x| x == m) && ops.iter().all(|&v| literal(ssa, v).is_some()) => {
                            merge = Some(m);
                            rows.push(ops);
                        }
                        _ => {
                            ok = false;
                            break;
                        }
                    }
                }
                let Some(m) = merge.filter(|_| ok) else { continue };
                let tys: Vec<Type<'static>> = ssa.block(m).args().iter().map(|&a| mlircontext::IntoStatic::into_static(ssa.value(a).ty().clone())).collect();
                if tys.is_empty() || rows.iter().any(|r| !r.is_empty() && r.len() != tys.len()) {
                    continue;
                }
                // 每个参数：（各 case 的字面量，缺省的字面量）
                let x = s.value;
                // 跨度要在 switch 值的位宽里写得下（越界比较的常量）
                let Type::Integer { width, .. } = *ssa.value(x).ty() else { continue };
                if width < 63 && range >= 1i64 << width {
                    continue;
                }
                let at = At::Before(sw);
                let mut b = Build::new(ssa, cx.dialects());
                let xty = b.ty(x);
                let int = |b: &mut Build<'_, '_>, v: i64, t: &Type<'static>| b.value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from(format!("{v}")), ty: Some(t.clone()) }, res: t.clone(), ..Default::default() }, at);
                let idx = if lo == 0 {
                    x
                } else {
                    let c = int(&mut b, lo, &xty);
                    b.value(&llvm::SubOp { lhs: x, rhs: c, res: xty.clone(), ..Default::default() }, at)
                };
                let (inb, safe) = if has_default {
                    let n = int(&mut b, range, &xty);
                    let i1 = mlirformat::Cursor::fixed_type("i1");
                    let inb = b.value(&llvm::ICmpOp { predicate: llvm::ICmpPredicate::Ult, lhs: idx, rhs: n, res: i1, ..Default::default() }, at);
                    let z = int(&mut b, 0, &xty);
                    (Some(inb), b.value(&llvm::SelectOp { condition: inb, true_value: idx, false_value: z, res: xty.clone(), ..Default::default() }, at))
                } else {
                    (None, idx)
                };
                // 下标零扩展到 i64（gep 的下标按有符号扩展，窄的下标会被当成负数）
                let i64t = Type::int(64);
                let safe = if width < 64 { b.value(&llvm::ZExtOp { arg: safe, res: i64t, ..Default::default() }, at) } else { safe };
                let mut outs = Vec::new();
                for (j, ty) in tys.iter().enumerate() {
                    let lit = |v: ValueId| literal(b.ssa, v).expect("上面查过是常量");
                    let def = has_default.then(|| rows[0][j]);
                    let mut table: Vec<String> = (0..range).map(|_| def.map_or_else(|| lit(rows[1][j]), lit)).collect();
                    for (i, &v) in vals.iter().enumerate() {
                        table[(v - lo) as usize] = lit(rows[i + 1][j]);
                    }
                    // 各去向都是同一个常量：不建表
                    let all_same = table.iter().all(|t| *t == table[0]) && def.is_none_or(|d| lit(d) == table[0]);
                    if all_same {
                        outs.push(rows[1][j]);
                        continue;
                    }
                    let mut name = format!("__switch_table.{fname}");
                    let mut k = 0;
                    while taken.contains(&name) {
                        k += 1;
                        name = format!("__switch_table.{fname}.{k}");
                    }
                    taken.push(name.clone());
                    let gty = mlirformat::Cursor::fixed_type(&format!("!llvm.array<{range} x {ty}>"));
                    let data = mlirformat::Cursor::fixed_type(&format!("tensor<{range}x{ty}>"));
                    b.op(
                        &llvm::GlobalOp {
                            global_type: gty,
                            constant: true,
                            sym_name: name.clone(),
                            linkage: Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::from("llvm.linkage"), body: Some(Str::from("<private>")), params: Vec::new() }), ty: None },
                            value: Some(Attribute::Builtin { name: Str::from("dense"), body: Str::from(format!("<[{}]>", table.join(", "))), ty: Some(data) }),
                            ..Default::default()
                        },
                        At::Before(f),
                    );
                    let ptr = mlirformat::Cursor::fixed_type("!llvm.ptr");
                    let g = b.value(&llvm::AddressOfOp { global_name: Attribute::SymbolRef(alloc::vec![Str::from(name)]), res: ptr.clone(), ..Default::default() }, at);
                    let p = b.value(
                        &llvm::GEPOp {
                            base: g,
                            dynamic_indices: alloc::vec![safe],
                            raw_constant_indices: Attribute::DenseArray { ty: Type::int(32), values: alloc::vec![Str::from(format!("{}", i32::MIN))].into_boxed_slice() },
                            elem_type: Attribute::Type(ty.clone()),
                            res: ptr,
                            ..Default::default()
                        },
                        at,
                    );
                    let v = b.value(&llvm::LoadOp { addr: p, res: ty.clone(), ..Default::default() }, at);
                    outs.push(match (inb, def) {
                        (Some(c), Some(d)) => b.value(&llvm::SelectOp { condition: c, true_value: v, false_value: d, res: ty.clone(), ..Default::default() }, at),
                        _ => v,
                    });
                }
                b.op(&llvm::BrOp { dest: m, dest_operands: outs, ..Default::default() }, at);
                ssa.op_mut(sw).erase();
            }
        }
        Ok(())
    }
}
