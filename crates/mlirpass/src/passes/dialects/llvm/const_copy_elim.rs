//! `ConstantCopyElim`（`llvm-const-copy-elim`，同 LLVM InstCombine 的 `isOnlyCopiedFromConstantMemory`）：`llvm.alloca` 只被
//! 从同一个 `constant` 全局量整块复制进来（`memcpy`，内建或调用同名库函数），其余用处只是读（经 `getelementptr`，下标可以
//! 是变量）时，把它换成那个全局量的地址，删掉复制、`lifetime` 标记与 alloca 本身。
//!
//! Rust 的 `const` 数组（如字节分类表）按值用时常被整块拷到栈上再按下标读；换掉后栈帧变小、省掉每次的整块复制。
//! 要看模块里的全局量是不是 `constant`，只在模块层跑（各函数依次处理）。

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, OpId, Type, ValueId};
use mlirformat::dialects::{builtin, llvm};
use mlirformat::{At, Exec, SsaCfg};

use super::super::super::conversions::Build;
use super::instcombine::cint;
use crate::{Pass, PassCx, PassError};

/// 只从常量全局量复制来的 alloca 换成全局量
#[derive(Default)]
pub struct ConstantCopyElim;

impl ConstantCopyElim {
    pub fn new() -> Self {
        Self
    }
}

fn not_volatile(a: &Attribute<'_>) -> bool {
    match a {
        Attribute::Bool(b) => !b,
        Attribute::Int { lit, .. } => matches!(lit.trim(), "0" | "false"),
        _ => false,
    }
}

/// 符号引用里的名字
fn sym(a: &Attribute<'_>) -> Option<String> {
    match a {
        Attribute::SymbolRef(path) if path.len() == 1 => Some(String::from(&*path[0])),
        _ => None,
    }
}

/// `o` 是复制（`memcpy`）时的（目的、源、长度）
fn copy_of(ssa: &SsaCfg<'_>, o: OpId) -> Option<(ValueId, ValueId, ValueId)> {
    if let Some(m) = ssa.op(o).get::<llvm::MemcpyOp>() {
        return not_volatile(&m.is_volatile).then_some((m.dst, m.src, m.len));
    }
    let c = ssa.op(o).get::<llvm::CallOp>()?;
    if c.callee.as_ref().and_then(sym).as_deref() != Some("memcpy") || c.nobuiltins.is_some() {
        return None;
    }
    let [d, s, n] = c.callee_operands[..] else { return None };
    Some((d, s, n))
}

/// alloca 的字节数（元素是 `i8`、个数是常量时）
fn alloca_bytes(ssa: &SsaCfg<'_>, a: &llvm::AllocaOp) -> Option<u64> {
    matches!(&a.elem_type, Attribute::Type(t) if *t == Type::int(8)).then_some(())?;
    cint(ssa, a.array_size)
}

impl Pass for ConstantCopyElim {
    fn name(&self) -> &str {
        "llvm-const-copy-elim"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        if !ssa.op(op).is::<builtin::ModuleOp>() {
            return Ok(());
        }
        let all: Vec<OpId> = ssa.op(op).preorder().collect();
        let consts: BTreeSet<String> = all.iter().filter_map(|&o| ssa.op(o).get::<llvm::GlobalOp>()).filter(|g| g.constant).map(|g| g.sym_name.clone()).collect();
        if consts.is_empty() {
            return Ok(());
        }
        let allocas: Vec<OpId> = all.into_iter().filter(|&o| ssa.op(o).is::<llvm::AllocaOp>()).collect();
        for a in allocas {
            let Some(al) = ssa.op(a).get::<llvm::AllocaOp>() else { continue };
            let Some(size) = alloca_bytes(ssa, &al) else { continue };
            let root = ssa.op(a).result(0);
            // 看全部用处：复制进来的、读、getelementptr、lifetime
            let (mut copies, mut lifetimes) = (Vec::new(), Vec::new());
            let mut global: Option<(String, ValueId)> = None;
            let mut ok = true;
            let mut work = alloc::vec![root];
            while let Some(v) = work.pop() {
                for u in ssa.value(v).uses() {
                    let o = u.op;
                    if let Some((d, s, n)) = copy_of(ssa, o) {
                        let src = ssa.value(s).defining::<llvm::AddressOfOp>().and_then(|g| sym(&g.global_name));
                        let good = v == root && d == root && s != root && cint(ssa, n) == Some(size) && src.as_ref().is_some_and(|g| consts.contains(g));
                        let same = match (&global, &src) {
                            (Some((g, _)), Some(n)) => g == n,
                            _ => true,
                        };
                        if !good || !same {
                            ok = false;
                            break;
                        }
                        if global.is_none() {
                            global = src.map(|g| (g, s));
                        }
                        copies.push(o);
                    } else if let Some(l) = ssa.op(o).get::<llvm::LoadOp>() {
                        if l.volatile_ || l.ordering.is_some() {
                            ok = false;
                            break;
                        }
                    } else if let Some(g) = ssa.op(o).get::<llvm::GEPOp>() {
                        if g.base != v {
                            ok = false;
                            break;
                        }
                        work.push(ssa.op(o).result(0));
                    } else if ssa.op(o).is::<llvm::LifetimeStartOp>() || ssa.op(o).is::<llvm::LifetimeEndOp>() {
                        lifetimes.push(o);
                    } else {
                        ok = false;
                        break;
                    }
                }
                if !ok {
                    break;
                }
            }
            let Some((_, src)) = global.filter(|_| ok && !copies.is_empty()) else { continue };
            // 换成全局量的地址（在 alloca 处新建一个 addressof，支配全部用处）
            let addr = ssa.value(src).defining::<llvm::AddressOfOp>().expect("上面认过");
            let new = Build::new(ssa, cx.dialects()).value(&addr, At::Before(a));
            for o in copies {
                for &r in &ssa.op(o).results().to_vec() {
                    ssa.value_mut(r).replace_all_uses(new);
                }
                ssa.op_mut(o).erase();
            }
            for o in lifetimes {
                ssa.op_mut(o).erase();
            }
            ssa.value_mut(root).replace_all_uses(new);
            ssa.op_mut(a).erase();
        }
        Ok(())
    }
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
        PassManager::new().add(ConstantCopyElim::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// 常量表整块拷到栈上再按下标读：直接读表；从可写的全局量拷的不动
    #[test]
    fn copy_from_constant_table() {
        let src = r#"module {
  llvm.mlir.global internal constant @tab(dense<1> : tensor<4xi8>) : !llvm.array<4 x i8>
  llvm.mlir.global internal @var(dense<1> : tensor<4xi8>) : !llvm.array<4 x i8>
  llvm.func @memcpy(!llvm.ptr, !llvm.ptr, i64) -> !llvm.ptr
  llvm.func @f(%i: i64) -> i8 {
    %c4 = llvm.mlir.constant(4 : i64) : i64
    %a = llvm.alloca %c4 x i8 : (i64) -> !llvm.ptr
    %t = llvm.mlir.addressof @tab : !llvm.ptr
    %r = llvm.call @memcpy(%a, %t, %c4) : (!llvm.ptr, !llvm.ptr, i64) -> !llvm.ptr
    %p = llvm.getelementptr %a[%i] : (!llvm.ptr, i64) -> !llvm.ptr, i8
    %x = llvm.load %p : !llvm.ptr -> i8
    llvm.return %x : i8
  }
  llvm.func @g(%i: i64) -> i8 {
    %c4 = llvm.mlir.constant(4 : i64) : i64
    %a = llvm.alloca %c4 x i8 : (i64) -> !llvm.ptr
    %t = llvm.mlir.addressof @var : !llvm.ptr
    %r = llvm.call @memcpy(%a, %t, %c4) : (!llvm.ptr, !llvm.ptr, i64) -> !llvm.ptr
    %p = llvm.getelementptr %a[%i] : (!llvm.ptr, i64) -> !llvm.ptr, i8
    %x = llvm.load %p : !llvm.ptr -> i8
    llvm.return %x : i8
  }
}
"#;
        let out = run(src);
        let f = out.split("llvm.func @g").next().unwrap();
        assert!(!f.contains("alloca") && !f.contains("llvm.call @memcpy"), "{out}");
        let g = out.split("llvm.func @g").nth(1).unwrap();
        assert!(g.contains("alloca") && g.contains("llvm.call @memcpy"), "{out}");
    }
}
