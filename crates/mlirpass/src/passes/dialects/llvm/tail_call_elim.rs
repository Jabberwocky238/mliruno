//! `TailCallElim`：自递归的尾调用改成循环（LLVM `TailCallElimPass`；mliruno 专有，`llvm-tailcallelim`）。
//!
//! - 尾调用位置：块以 `llvm.return v` 结束，或跳到只有 `llvm.return %arg`（`llvm.return`）的块；`v` 是紧挨着的对本函数的直接调用
//!   （无返回值时调用紧挨着终结符）。
//! - 累加：`v = OP(call, x)`（`OP` 为整数 `add` / `mul` / `and` / `or` / `xor`，`x` 不依赖这次调用）时，加一个累加参数，
//!   在回边上传 `acc OP x`，其余的返回改成返回 `acc OP 原值`（同 LLVM 的 accumulator recursion elimination）；一个函数只用一种 `OP`。
//! - 改法：原入口块当循环头，前面新插一个入口块，把函数参数（和累加的单位元）传给它；各尾调用位置换成跳回循环头。
//! - 函数里有 `llvm.alloca`（地址可能传给递归调用、每层要各自一份）或是变参函数时不改。

use mlirformat::dialects::llvm::LlvmFunc;
use crate::consts::CtxBuild;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{AttrData, OpId, RegionId, Traits, Ty, ValueId, TypeTrait};
use mlirformat::dialects::llvm;
use mlircontext::{At, StaticSingleAssignment};
use mlirformat::{SymbolOp, Table};

use crate::passes::conversions::Build;

use crate::passes::manager::{isolated_children, run_each};
use crate::{Pass, PassCx, PassError};

/// 自递归尾调用改循环
#[derive(Default)]
pub struct TailCallElim;

impl TailCallElim {
    pub fn new() -> Self {
        Self
    }
}

impl<E: Executor + Sync> Pass<E> for TailCallElim {
    fn name(&self) -> &str {
        "llvm-tailcallelim"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        let ctx = cx.ctx();
        if !ctx.has_trait(ssa.op(op).data(), Traits::IS_ISOLATED_FROM_ABOVE) || ssa.op(op).is::<mlirformat::dialects::builtin::ModuleOp>() {
            let children = isolated_children(ctx, ssa, op);
            return run_each((exec, cx), self, ssa, children);
        }
        let Some(f) = ssa.op(op).get::<llvm::LLVMFuncOp>() else { return Ok(()) };
        let symbols: Table<dyn SymbolOp> = Table::symbols();
        let Some(name) = symbols.symbol_name(ssa, op) else { return Ok(()) };
        if matches!(ctx.attr_data(f.function_type), AttrData::Type(t) if LlvmFunc::of(*t, ctx).map(|f| f.variadic) == Some(true)) {
            return Ok(());
        }
        eliminate(cx, ssa, f.body, &name);
        Ok(())
    }
}

/// 累加用的运算
#[derive(Clone, Copy, PartialEq, Eq)]
enum Acc {
    Add,
    Mul,
    And,
    Or,
    Xor,
}

impl Acc {
    fn of(ssa: &StaticSingleAssignment<'_>, o: OpId) -> Option<(Self, ValueId, ValueId)> {
        let op = ssa.op(o);
        if let Some(x) = op.get::<llvm::AddOp>() {
            Some((Self::Add, x.lhs, x.rhs))
        } else if let Some(x) = op.get::<llvm::MulOp>() {
            Some((Self::Mul, x.lhs, x.rhs))
        } else if let Some(x) = op.get::<llvm::AndOp>() {
            Some((Self::And, x.lhs, x.rhs))
        } else if let Some(x) = op.get::<llvm::OrOp>() {
            Some((Self::Or, x.lhs, x.rhs))
        } else if let Some(x) = op.get::<llvm::XOrOp>() {
            Some((Self::Xor, x.lhs, x.rhs))
        } else {
            None
        }
    }

    /// 单位元（`w` 位）
    fn identity(self, w: u32) -> i64 {
        match self {
            Self::Add | Self::Or | Self::Xor => 0,
            Self::Mul => 1,
            Self::And => if w >= 64 { -1 } else { (1i64 << w) - 1 },
        }
    }

    /// 在 `at` 处建 `lhs OP rhs`（不带溢出标志）
    fn build(self, b: &mut Build<'_, '_>, lhs: ValueId, rhs: ValueId, ty: Ty, at: At) -> ValueId {
        match self {
            Self::Add => b.value(&llvm::AddOp { lhs, rhs, res: ty, ..Default::default() }, at),
            Self::Mul => b.value(&llvm::MulOp { lhs, rhs, res: ty, ..Default::default() }, at),
            Self::And => b.value(&llvm::AndOp { lhs, rhs, res: ty, ..Default::default() }, at),
            Self::Or => b.value(&llvm::OrOp { lhs, rhs, res: ty, ..Default::default() }, at),
            Self::Xor => b.value(&llvm::XOrOp { lhs, rhs, res: ty, ..Default::default() }, at),
        }
    }
}

/// 一个尾调用位置
struct Site {
    /// 块的终结符（`llvm.return` 或跳到返回块的 `llvm.br`）
    term: OpId,
    call: OpId,
    /// 累加：（运算 op，另一个操作数）
    acc: Option<(OpId, Acc, ValueId)>,
}

/// 块 `b` 只有一个 `llvm.return`，返回它唯一的参数（或什么都不返回）
fn is_return_block(ssa: &StaticSingleAssignment<'_>, b: mlircontext::BlockId) -> bool {
    let mut ops = ssa.block(b).ops();
    let (Some(o), None) = (ops.next(), ops.next()) else { return false };
    let Some(r) = ssa.op(o).get::<llvm::ReturnOp>() else { return false };
    match (r.arg.as_slice(), ssa.block(b).args()) {
        ([], []) => true,
        ([v], [a]) => v == a,
        _ => false,
    }
}

/// 对本函数的直接调用
fn self_call(ssa: &StaticSingleAssignment<'_>, o: OpId, name: &str) -> bool {
    let ctx = ssa.ctx();
    ssa.op(o).get::<llvm::CallOp>().is_some_and(|c| matches!(c.callee.map(|x| ctx.attr_data(x)), Some(AttrData::SymbolRef(p)) if p.len() == 1 && ctx.sym_str(p[0]) == name) && c.var_callee_type.is_none() && c.op_bundle_operands.is_empty())
}

/// 块里终结符前的那个 op
fn before(ssa: &StaticSingleAssignment<'_>, o: OpId) -> Option<OpId> {
    ssa.op(o).prev()
}

/// 块 `b` 是不是尾调用位置
fn site(ssa: &StaticSingleAssignment<'_>, b: mlircontext::BlockId, name: &str) -> Option<Site> {
    let ctx = ssa.ctx();
    let term = ssa.block(b).last_op()?;
    // 返回的值（无返回值时为 None）
    let ret: Option<ValueId> = if let Some(r) = ssa.op(term).get::<llvm::ReturnOp>() {
        match r.arg.as_slice() {
            [] => None,
            [v] => Some(*v),
            _ => return None,
        }
    } else if let Some(br) = ssa.op(term).get::<llvm::BrOp>() {
        if !is_return_block(ssa, br.dest) {
            return None;
        }
        match br.dest_operands.as_slice() {
            [] => None,
            [v] => Some(*v),
            _ => return None,
        }
    } else {
        return None;
    };
    let prev = before(ssa, term)?;
    let Some(v) = ret else {
        // 无返回值：调用紧挨着终结符
        return self_call(ssa, prev, name).then_some(Site { term, call: prev, acc: None });
    };
    if ssa.value(v).defining_op() != Some(prev) || ssa.value(v).uses().len() != 1 {
        return None;
    }
    if self_call(ssa, prev, name) {
        return Some(Site { term, call: prev, acc: None });
    }
    // 累加：v = OP(call, x)，调用紧挨着 OP
    let (k, lhs, rhs) = Acc::of(ssa, prev)?;
    ctx.scalar_int_width(ssa.value(v).ty())?;
    let call = before(ssa, prev)?;
    if !self_call(ssa, call, name) {
        return None;
    }
    let r = *ssa.op(call).results().first()?;
    if ssa.value(r).uses().len() != 1 {
        return None;
    }
    let x = if lhs == r && rhs != r {
        rhs
    } else if rhs == r && lhs != r {
        lhs
    } else {
        return None;
    };
    Some(Site { term, call, acc: Some((prev, k, x)) })
}

fn eliminate(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, body: RegionId, name: &str) {
    let ctx = cx.ctx();
    let blocks = ssa.region(body).blocks().to_vec();
    let Some(&entry) = blocks.first() else { return };
    if blocks.iter().any(|&b| ssa.block(b).ops().any(|o| ssa.op(o).preorder().any(|x| ssa.op(x).is::<llvm::AllocaOp>()))) {
        return;
    }
    let sites: Vec<Site> = blocks.iter().filter_map(|&b| site(ssa, b, name)).collect();
    if sites.is_empty() {
        return;
    }
    // 累加只用一种运算
    let mut kind: Option<Acc> = None;
    for s in &sites {
        if let Some((_, k, _)) = s.acc {
            if kind.is_some_and(|x| x != k) {
                return;
            }
            kind = Some(k);
        }
    }
    let ret_ty: Option<Ty> = sites.iter().find_map(|s| s.acc.map(|(o, _, _)| ssa.op(o).results().first().map(|&r| ssa.value(r).ty().clone()).expect("a result")));
    // 新入口：接函数参数，跳到原入口（成了循环头）
    let arg_tys: Vec<mlircontext::Ty> = ssa.block(entry).args().iter().map(|&a| ssa.value(a).ty()).collect();
    let new_entry = ssa.region_mut(body).insert_block(0);
    let mut init: Vec<ValueId> = arg_tys.into_iter().map(|t| ssa.block_mut(new_entry).add_arg(t, None)).collect();
    let acc = match (kind, &ret_ty) {
        (Some(k), Some(ty)) => {
            let w = ctx.scalar_int_width(*ty).unwrap_or(64);
            let id = k.identity(w);
            let value = if w == 1 { ctx.attr(AttrData::Bool(id & 1 == 1)) } else { ctx.attr(AttrData::int(id as i128, Some(ty.clone()))) };
            let h1 = ty;
            let c = Build::new(ssa, cx.dialects()).value(&llvm::ConstantOp { value, res: *h1, ..Default::default() }, At::End(new_entry));
            init.push(c);
            Some((k, { let h_ty = ty; ssa.block_mut(entry).add_arg(*h_ty, None) }, ty.clone()))
        }
        _ => None,
    };
    Build::new(ssa, cx.dialects()).op(&llvm::BrOp { dest: entry, dest_operands: init, ..Default::default() }, At::End(new_entry));
    // 尾调用位置换成跳回循环头
    for s in sites {
        let mut args = ssa.op(s.call).operands().to_vec();
        if let Some((k, a, ty)) = &acc {
            let next = match s.acc {
                Some((_, _, x)) => k.build(&mut Build::new(ssa, cx.dialects()), *a, x, ty.clone(), At::Before(s.term)),
                None => *a,
            };
            args.push(next);
        }
        Build::new(ssa, cx.dialects()).op(&llvm::BrOp { dest: entry, dest_operands: args, ..Default::default() }, At::Before(s.term));
        ssa.op_mut(s.term).erase();
        if let Some((o, _, _)) = s.acc {
            ssa.op_mut(o).erase();
        }
        ssa.op_mut(s.call).erase();
    }
    // 其余的返回：返回 acc OP 原值
    if let Some((k, a, ty)) = &acc {
        let rets: Vec<OpId> = ssa.region(body).blocks().iter().filter_map(|&b| ssa.block(b).last_op()).filter(|&t| ssa.op(t).is::<llvm::ReturnOp>()).collect();
        for t in rets {
            let Some(&v) = ssa.op(t).operands().first() else { continue };
            let n = k.build(&mut Build::new(ssa, cx.dialects()), *a, v, ty.clone(), At::Before(t));
            ssa.op_mut(t).set_operand(0, n);
        }
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use super::*;
    use crate::{InstCombine, PassManager};

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare(&mut ctx);
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        PassManager::new().add(TailCallElim::new()).add(InstCombine::new()).run((&crate::test_exec(), PassCx::new(&ctx, &ds)), &mut ssa).unwrap();
        ds.print((&crate::test_exec(), &ctx), &ssa, false)
    }

    /// fib：第二次调用经累加改成循环，第一次保留；基本情形返回 acc + n
    #[test]
    fn accumulator() {
        let src = r#"module {
  llvm.func @fib(%n: i64) -> i64 {
    %c1 = llvm.mlir.constant(1 : i64) : i64
    %c2 = llvm.mlir.constant(2 : i64) : i64
    %lt = llvm.icmp "ult" %n, %c2 : i64
    llvm.cond_br %lt, ^bb3(%n : i64), ^bb2
  ^bb2:
    %a = llvm.sub %n, %c1 : i64
    %x = llvm.call @fib(%a) : (i64) -> i64
    %b = llvm.sub %n, %c2 : i64
    %y = llvm.call @fib(%b) : (i64) -> i64
    %s = llvm.add %x, %y : i64
    llvm.br ^bb3(%s : i64)
  ^bb3(%r: i64):
    llvm.return %r : i64
  }
}
"#;
        let got = run(src);
        assert_eq!(got.matches("llvm.call @fib").count(), 1, "{got}");
        assert!(got.contains("llvm.br ^bb1(%arg0, %"), "{got}");
    }

    /// 无返回值、经返回块：尾调用改成跳回；有 alloca 的不改
    #[test]
    fn void_and_alloca() {
        let src = r#"module {
  llvm.func @h(%n: i32, %p: !llvm.ptr) {
    %c1 = llvm.mlir.constant(1 : i32) : i32
    %z = llvm.mlir.constant(0 : i32) : i32
    %e = llvm.icmp "eq" %n, %z : i32
    llvm.cond_br %e, ^bb2, ^bb1
  ^bb1:
    %m = llvm.sub %n, %c1 : i32
    llvm.store %m, %p : i32, !llvm.ptr
    llvm.call @h(%m, %p) : (i32, !llvm.ptr) -> ()
    llvm.br ^bb2
  ^bb2:
    llvm.return
  }
  llvm.func @k(%n: i32) {
    %c1 = llvm.mlir.constant(1 : i32) : i32
    %a = llvm.alloca %c1 x i32 : (i32) -> !llvm.ptr
    llvm.call @k(%n) : (i32) -> ()
    llvm.return
  }
}
"#;
        let got = run(src);
        assert_eq!(got.matches("llvm.call @h").count(), 0, "{got}");
        assert_eq!(got.matches("llvm.call @k").count(), 1, "{got}");
    }
}
