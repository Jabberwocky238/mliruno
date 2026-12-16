//! `SwitchToTable`（`llvm-switch-to-table`，同 LLVM SimplifyCFG 的 `SwitchToLookupTable`）：`llvm.switch` 的各个去向都只是
//! 给合流块传常量时，换成按下标读常量数组，连分支一起去掉。
//!
//! - 去向：合流块本身，或只有一条 `llvm.br ^合流(常量..)`、前驱都是这个 switch 的块；全部去向（含 default）汇到同一个合流块；
//! - case 至少 3 个，case 值的跨度 ≤ 256 且 ≤ case 数的两倍（够稠密）；default 是只有 `llvm.unreachable` 的块时没有缺省值；
//! - 每个合流参数一张表（`private constant` 全局量，跨度内没有 case 的位置填缺省值）；各去向传的同一个常量不建表；
//!   有缺省值时下标越界先钳到 0 再读（不越界读），读出的值再按越界选缺省值；
//! - 同 LLVM 按 known bits 判下标必在表内：switch 值无符号的上界 M 已知（`and` 常量、`zext`、`urem` / `lshr` 常量）、case 都非负、
//!   0..=M 够稠密时，表从 0 排到 M（没有 case 的位置填缺省值），不做越界检查（rustc 的 `match b & 7 { 0.. 6, _ }`）。
//!
//! 要在模块里加全局量，在模块层跑（各函数依次处理）。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{ApInt, Attribute, BlockId, Extended, OpId, Scalar, Str, Type, ValueId};
use mlirformat::ConstQuery;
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
    let ty = &c.res;
    match &c.value {
        a @ Attribute::Int { .. } => Some(Scalar::Int(a.int_at(ssa.interners().legacy_type(*ty))?).print(ssa.interners().legacy_type(*ty))),
        a @ Attribute::Float { .. } => Some(Scalar::Float(a.float_at(ssa.interners().legacy_type(*ty))?).print(ssa.interners().legacy_type(*ty))),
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

/// 整数值 `v` 无符号的上界（看不出时取位宽的全 1）
fn umax(ssa: &SsaCfg<'_>, v: ValueId, depth: u32) -> Option<u64> {
    let w = ssa.value(v).ty().scalar_int_width()?;
    let all = ApInt::low_bits(u64::MAX, w);
    if let Some(c) = ssa.const_u64(v) {
        return Some(c);
    }
    if depth == 0 {
        return Some(all);
    }
    let sub = |x: ValueId| umax(ssa, x, depth - 1).unwrap_or(all);
    let m = if let Some(a) = ssa.value(v).defining::<llvm::AndOp>() {
        sub(a.lhs).min(sub(a.rhs))
    } else if let Some(z) = ssa.value(v).defining::<llvm::ZExtOp>() {
        sub(z.arg)
    } else if let Some(r) = ssa.value(v).defining::<llvm::URemOp>() {
        match ssa.const_u64(r.rhs) {
            Some(c) if c > 0 => sub(r.lhs).min(c - 1),
            _ => all,
        }
    } else if let Some(r) = ssa.value(v).defining::<llvm::LShrOp>() {
        match ssa.const_u64(r.rhs) {
            Some(k) if k < u64::from(w) => sub(r.lhs) >> k,
            _ => all,
        }
    } else {
        all
    };
    Some(m.min(all))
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
                let (mut lo, hi) = (*vals.iter().min().expect("非空"), *vals.iter().max().expect("非空"));
                let Some(mut range) = hi.checked_sub(lo).and_then(|r| r.checked_add(1)) else { continue };
                // 下标必在表内：表排满 0..=M（缺省值也算一个去向，算稠密时多算一个）
                let has_default = !unreachable_block(ssa, s.default_destination);
                let covered = has_default
                    && lo >= 0
                    && umax(ssa, s.value, 6).is_some_and(|m| {
                        let m = m as i64;
                        m >= hi && m < MAX_RANGE && m + 1 <= 2 * (vals.len() as i64 + 1)
                    });
                if covered {
                    lo = 0;
                    range = umax(ssa, s.value, 6).expect("上面算过") as i64 + 1;
                }
                if range > MAX_RANGE || range > 2 * vals.len() as i64 + i64::from(covered) * 2 {
                    continue;
                }
                // 各去向：后继 0 是 default，之后依次是各 case
                let succs = ssa.op(sw).successors().to_vec();
                if succs.first() != Some(&s.default_destination) {
                    continue;
                }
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
                if !covered && width < 63 && range >= 1i64 << width {
                    continue;
                }
                let at = At::Before(sw);
                let mut b = Build::new(ssa, cx.dialects());
                let xty = b.ty(x);
                let int = |b: &mut Build<'_, '_>, v: i64, t: &Type<'static>| b.value(&llvm::ConstantOp { value: Attribute::of_int(v as i128, t.clone()), res: b.ssa.interners().legacy_ty(t), ..Default::default() }, at);
                let idx = if lo == 0 {
                    x
                } else {
                    let c = int(&mut b, lo, &xty);
                    b.value(&llvm::SubOp { lhs: x, rhs: c, res: b.ssa.interners().legacy_ty(&xty), ..Default::default() }, at)
                };
                let (inb, safe) = if has_default && !covered {
                    let n = int(&mut b, range, &xty);
                    let i1 = mlirformat::Cursor::fixed_type("i1");
                    let h_res = b.ssa.interners().legacy_ty(&i1);
                    let inb = b.value(&llvm::ICmpOp { predicate: llvm::ICmpPredicate::Ult, lhs: idx, rhs: n, res: h_res, ..Default::default() }, at);
                    let z = int(&mut b, 0, &xty);
                    (Some(inb), b.value(&llvm::SelectOp { condition: inb, true_value: idx, false_value: z, res: b.ssa.interners().legacy_ty(&xty), ..Default::default() }, at))
                } else {
                    (None, idx)
                };
                // 下标零扩展到 i64（gep 的下标按有符号扩展，窄的下标会被当成负数）
                let i64t = Type::int(64);
                let h_res = b.ssa.interners().legacy_ty(&i64t);
                let safe = if width < 64 { b.value(&llvm::ZExtOp { arg: safe, res: h_res, ..Default::default() }, at) } else { safe };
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
                    // 表的元素压成装得下所有值的最窄整数（同 LLVM SwitchLookupTable 收窄元素类型）：取数 ldrb / ldrh、下标不用 ×8，
                    // 读出后零 / 符号扩展回原类型
                    let (ety, ext) = narrow_table(ty, &table);
                    let gty = mlirformat::Cursor::fixed_type(&format!("!llvm.array<{range} x {ety}>"));
                    let data = mlirformat::Cursor::fixed_type(&format!("tensor<{range}x{ety}>"));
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
                    let h_res = b.ssa.interners().legacy_ty(&ptr);
                    let g = b.value(&llvm::AddressOfOp { global_name: Attribute::SymbolRef(alloc::vec![Str::from(name)]), res: h_res, ..Default::default() }, at);
                    let h_res = b.ssa.interners().legacy_ty(&ptr);
                    let p = b.value(
                        &llvm::GEPOp {
                            base: g,
                            dynamic_indices: alloc::vec![safe],
                            raw_constant_indices: Attribute::dense_array(32, &[i32::MIN]),
                            elem_type: Attribute::Type(ety.clone()),
                            res: h_res,
                            ..Default::default()
                        },
                        at,
                    );
                    let h_res = b.ssa.interners().legacy_ty(&ety);
                    let v = b.value(&llvm::LoadOp { addr: p, res: h_res, ..Default::default() }, at);
                    let v = match ext {
                        Some(false) => b.value(&llvm::ZExtOp { arg: v, res: b.ssa.interners().legacy_ty(&ty), ..Default::default() }, at),
                        Some(true) => b.value(&llvm::SExtOp { arg: v, res: b.ssa.interners().legacy_ty(&ty), ..Default::default() }, at),
                        None => v,
                    };
                    outs.push(match (inb, def) {
                        (Some(c), Some(d)) => b.value(&llvm::SelectOp { condition: c, true_value: v, false_value: d, res: b.ssa.interners().legacy_ty(&ty), ..Default::default() }, at),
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

/// 表元素的类型：整数 `ty` 的各值都装得下 8 / 16 / 32 位（比 `ty` 窄）时取最窄的——无符号装得下用零扩展（`Some(false)`），
/// 只有有符号装得下用符号扩展（`Some(true)`）；不收窄为 `(ty, None)`
fn narrow_table(ty: &Type<'static>, table: &[String]) -> (Type<'static>, Option<bool>) {
    let Type::Integer { width, .. } = *ty else { return (ty.clone(), None) };
    let vals: Option<Vec<i128>> = table.iter().map(|t| t.trim().parse::<i128>().ok()).collect();
    let Some(vals) = vals else { return (ty.clone(), None) };
    for n in [8u32, 16, 32] {
        if n >= width {
            break;
        }
        let umax = (1i128 << n) - 1;
        if vals.iter().all(|&v| (0..=umax).contains(&v)) {
            return (Type::int(n), Some(false));
        }
        let (smin, smax) = (-(1i128 << (n - 1)), (1i128 << (n - 1)) - 1);
        if vals.iter().all(|&v| (smin..=smax).contains(&v)) {
            return (Type::int(n), Some(true));
        }
    }
    (ty.clone(), None)
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use super::*;
    use crate::PassManager;

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(SwitchToTable::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// `match b & 7 { 0..=6 => .., _ => 37 }`：下标的上界 7 已知，表排满 0..=7（7 填缺省值），不做越界检查
    #[test]
    fn known_range_no_check() {
        let src = r#"module {
  llvm.func @f(%b: i8) -> i64 {
    %c7 = llvm.mlir.constant(7 : i8) : i8
    %x = llvm.and %b, %c7 : i8
    llvm.switch %x : i8, ^d [
      0: ^m(%k3 : i64),
      1: ^m(%k7 : i64),
      2: ^m(%k11 : i64),
      3: ^m(%k19 : i64),
      4: ^m(%k23 : i64),
      5: ^m(%k29 : i64),
      6: ^m(%k31 : i64)
    ]
  ^d:
    llvm.br ^m(%k37 : i64)
  ^m(%r: i64):
    llvm.return %r : i64
  }
}
"#;
        // 常量定义在入口块前面（switch 的去向参数要支配）
        let src = src.replace(
            "    %c7 = llvm.mlir.constant(7 : i8) : i8\n",
            "    %c7 = llvm.mlir.constant(7 : i8) : i8\n    %k3 = llvm.mlir.constant(3 : i64) : i64\n    %k7 = llvm.mlir.constant(7 : i64) : i64\n    %k11 = llvm.mlir.constant(11 : i64) : i64\n    %k19 = llvm.mlir.constant(19 : i64) : i64\n    %k23 = llvm.mlir.constant(23 : i64) : i64\n    %k29 = llvm.mlir.constant(29 : i64) : i64\n    %k31 = llvm.mlir.constant(31 : i64) : i64\n    %k37 = llvm.mlir.constant(37 : i64) : i64\n",
        );
        let got = run(&src);
        assert!(!got.contains("llvm.switch"), "{got}");
        assert!(got.contains("[3, 7, 11, 19, 23, 29, 31, 37]"), "{got}");
        // 值都装得下 u8：表压成 i8，读出后零扩展
        assert!(got.contains("!llvm.array<8 x i8>") && got.contains("llvm.zext"), "{got}");
        assert!(!got.contains("llvm.icmp") && !got.contains("llvm.select"), "{got}");
    }
}
