//! `ConstantCopyElim`（`llvm-const-copy-elim`，同 LLVM InstCombine 的 `isOnlyCopiedFromConstantMemory`）：`llvm.alloca` 只被
//! 从同一个 `constant` 全局量整块复制进来（`memcpy`，内建或调用同名库函数），其余用处只是读（经 `getelementptr`，下标可以
//! 是变量）时，把它换成那个全局量的地址，删掉复制、`lifetime` 标记与 alloca 本身。
//!
//! Rust 的 `const` 数组（如字节分类表）按值用时常被整块拷到栈上再按下标读；换掉后栈帧变小、省掉每次的整块复制。
//! 要看模块里的全局量是不是 `constant`，只在模块层跑（各函数依次处理）。
//!
//! 同一层还做常量全局量的去虚化（LLVM 的 `ConstantFoldLoadFromConstPtr` + 调用提升）：
//! - 从 `constant` 全局量（初始化区域是 `insertvalue` 链拼出的 packed 结构体，即 Rust 的 vtable）的常量偏移处读指针，
//!   那个字段是 `addressof @f` 时，读换成 `addressof @f`；
//! - 被调者是 `addressof @f`（`@f` 是函数）的间接调用换成直接调用 `llvm.call @f`。
//!
//! `&mut dyn FnMut` 的闭包（hashbrown 探测循环里的键比较）内联进来后 vtable 地址就是常量，这样换成直接调用后
//! 下一轮内联再把闭包展开。

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, OpId, Type, ValueId};
use mlirformat::dialects::{builtin, llvm};
use mlirformat::{At, Exec, SsaCfg};

use super::super::super::conversions::Build;
use super::instcombine::cint;
use crate::alias::{agg, decompose, is_llvm_ptr, size_align, struct_layout, uses_of, Agg, LlvmLayout, UseKind};
use crate::{Pass, PassCx, PassError};

/// 只从常量全局量复制来的 alloca 换成全局量
#[derive(Default)]
pub struct ConstantCopyElim;

impl ConstantCopyElim {
    pub fn new() -> Self {
        Self
    }
}

/// 符号引用里的名字
fn sym(a: &Attribute<'_>) -> Option<String> {
    match a {
        Attribute::SymbolRef(path) if path.len() == 1 => Some(String::from(&*path[0])),
        _ => None,
    }
}


/// alloca 的字节数（元素是 `i8`、个数是常量时）
fn alloca_bytes(ssa: &SsaCfg<'_>, a: &llvm::AllocaOp) -> Option<u64> {
    matches!(&a.elem_type, Attribute::Type(t) if *t == Type::int(8)).then_some(())?;
    cint(ssa, a.array_size)
}

/// 常量全局量 `g`（packed 结构体、初始化区域是从 `undef` / `zero` 起的 `insertvalue` 链）里是 `addressof @f` 的字段：
/// （字节偏移，`f`）。别的形状给空表
fn pointer_fields(ssa: &SsaCfg<'_>, g: OpId) -> Vec<(i64, String)> {
    let mut out = Vec::new();
    let Some(gl) = ssa.op(g).get::<llvm::GlobalOp>().filter(|g| g.constant) else { return out };
    // 初始化要是最终的（同 LLVM 的 hasDefinitiveInitializer）：可被别处替换的链接方式不做
    let lk = match &gl.linkage {
        Attribute::Extended { ext, .. } => ext.body.as_deref().unwrap_or("").to_string(),
        _ => String::new(),
    };
    if ["weak", "linkonce", "common", "available_externally", "extern_weak"].iter().any(|k| lk.contains(k)) {
        return out;
    }
    let Some(Agg::Struct { packed: true, fields }) = agg(&gl.global_type) else { return out };
    let l = LlvmLayout { ptr_bits: 64 };
    let Some(lay) = struct_layout(&fields, true, |f| size_align(&l, f)) else { return out };
    let Some(&b) = ssa.region(gl.initializer).blocks().first() else { return out };
    let Some(ret) = ssa.block(b).last_op().and_then(|t| ssa.op(t).get::<llvm::ReturnOp>()) else { return out };
    let Some(&last) = ret.arg.first() else { return out };
    let mut v = last;
    // 从最后一次 insertvalue 往回走；同一字段只认最后写的那次
    let mut seen = BTreeSet::new();
    while let Some(iv) = ssa.value(v).defining::<llvm::InsertValueOp>() {
        let Attribute::DenseArray { values, .. } = &iv.position else { return Vec::new() };
        let [i] = &values[..] else { return Vec::new() };
        let Some(i) = i.parse::<usize>().ok().filter(|&i| i < fields.len()) else { return Vec::new() };
        if seen.insert(i) && is_llvm_ptr(&fields[i]) {
            if let Some(f) = ssa.value(iv.value).defining::<llvm::AddressOfOp>().and_then(|a| sym(&a.global_name)) {
                out.push((lay.offsets[i] as i64, f));
            }
        }
        v = iv.container;
    }
    out
}

/// 见模块文档的去虚化：常量全局量里的函数指针字段的读换成 `addressof`，被调者是 `addressof` 函数的间接调用换成直接调用
fn devirtualize(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, all: &[OpId]) {
    let mut table: BTreeMap<String, Vec<(i64, String)>> = BTreeMap::new();
    let mut funcs: BTreeSet<String> = BTreeSet::new();
    for &o in all {
        if let Some(f) = ssa.op(o).get::<llvm::LLVMFuncOp>() {
            if let Attribute::Str { lit, .. } = &f.sym_name {
                funcs.insert(String::from(&**lit));
            }
        } else if let Some(g) = ssa.op(o).get::<llvm::GlobalOp>() {
            let fs = pointer_fields(ssa, o);
            if !fs.is_empty() {
                table.insert(g.sym_name.clone(), fs);
            }
        }
    }
    if table.is_empty() {
        return;
    }
    // 读：地址 = addressof @g + 常量偏移，读一个指针
    for &o in all {
        let Some(ld) = ssa.op(o).get::<llvm::LoadOp>() else { continue };
        if ld.volatile_ || !is_llvm_ptr(&ld.res) || ld.ordering.is_some_and(|x| x != llvm::AtomicOrdering::NotAtomic) {
            continue;
        }
        let (base, off) = decompose(ssa, ld.addr);
        let Some(g) = ssa.value(base).defining::<llvm::AddressOfOp>().and_then(|a| sym(&a.global_name)) else { continue };
        let Some(f) = table.get(&g).and_then(|fs| fs.iter().find(|(x, _)| *x == off)).map(|(_, f)| f.clone()) else { continue };
        let a = llvm::AddressOfOp { global_name: Attribute::SymbolRef(alloc::vec![mlircontext::Str::from(f)]), res: ld.res.clone(), ..Default::default() };
        let new = Build::new(ssa, cx.dialects()).value(&a, At::Before(o));
        ssa.value_mut(ssa.op(o).result(0)).replace_all_uses(new);
        ssa.op_mut(o).erase();
    }
    // 间接调用：第一个被调者操作数是 addressof 一个函数
    for &o in all {
        if !ssa.op(o).exists() {
            continue;
        }
        let Some(c) = ssa.op(o).get::<llvm::CallOp>() else { continue };
        if c.callee.is_some() || c.var_callee_type.is_some() {
            continue;
        }
        let Some(&fp) = c.callee_operands.first() else { continue };
        let Some(f) = ssa.value(fp).defining::<llvm::AddressOfOp>().and_then(|a| sym(&a.global_name)).filter(|f| funcs.contains(f)) else { continue };
        let mut d = c.clone();
        d.callee = Some(Attribute::SymbolRef(alloc::vec![mlircontext::Str::from(f)]));
        d.callee_operands.remove(0);
        let new = Build::new(ssa, cx.dialects()).op(&d, At::Before(o));
        let (olds, news) = (ssa.op(o).results().to_vec(), ssa.op(new).results().to_vec());
        for (x, y) in olds.into_iter().zip(news) {
            ssa.value_mut(x).replace_all_uses(y);
        }
        ssa.op_mut(o).erase();
    }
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
        devirtualize(cx, ssa, &all);
        // 去虚化删过读与调用：重新收集
        let all: Vec<OpId> = ssa.op(op).preorder().collect();
        if consts.is_empty() {
            return Ok(());
        }
        let allocas: Vec<OpId> = all.into_iter().filter(|&o| ssa.op(o).is::<llvm::AllocaOp>()).collect();
        for a in allocas {
            let Some(al) = ssa.op(a).get::<llvm::AllocaOp>() else { continue };
            let Some(size) = alloca_bytes(ssa, &al) else { continue };
            let root = ssa.op(a).result(0);
            // 看全部用处：从同一个常量全局量整块复制进来的、读、getelementptr、lifetime
            let (mut copies, mut lifetimes) = (Vec::new(), Vec::new());
            let mut global: Option<(String, ValueId)> = None;
            let mut ok = true;
            for u in uses_of(ssa, root, &LlvmLayout { ptr_bits: 64 }) {
                match u.kind {
                    UseKind::Copy { dst: true, other, len, volatile: false, moved: false, .. } if u.ptr == root => {
                        let src = ssa.value(other).defining::<llvm::AddressOfOp>().and_then(|g| sym(&g.global_name));
                        let good = cint(ssa, len) == Some(size) && src.as_ref().is_some_and(|g| consts.contains(g));
                        let same = global.is_none() || matches!((&global, &src), (Some((g, _)), Some(n)) if g == n);
                        if !good || !same {
                            ok = false;
                            break;
                        }
                        if global.is_none() {
                            global = src.map(|g| (g, other));
                        }
                        copies.push(u.op);
                    }
                    UseKind::Load { volatile: false, .. } | UseKind::Gep => {}
                    UseKind::Lifetime => lifetimes.push(u.op),
                    _ => {
                        ok = false;
                        break;
                    }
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

    /// `&dyn Fn` 调用（vtable 是 packed 结构体常量）：读函数指针换成 addressof，间接调用换成直接调用；可写的全局量不动
    #[test]
    fn devirtualize_vtable_call() {
        let src = r#"module {
  llvm.func internal @call(%arg0: !llvm.ptr, %arg1: i64) -> i64 {
    llvm.return %arg1 : i64
  }
  llvm.mlir.global internal constant @vt() {addr_space = 0 : i32, alignment = 8 : i64} : !llvm.struct<packed (!llvm.array<24 x i8>, !llvm.ptr, !llvm.ptr)> {
    %0 = llvm.mlir.undef : !llvm.struct<packed (!llvm.array<24 x i8>, !llvm.ptr, !llvm.ptr)>
    %1 = llvm.mlir.constant(dense<0> : tensor<24xi8>) : !llvm.array<24 x i8>
    %2 = llvm.insertvalue %1, %0[0] : !llvm.struct<packed (!llvm.array<24 x i8>, !llvm.ptr, !llvm.ptr)>
    %3 = llvm.mlir.addressof @call : !llvm.ptr
    %4 = llvm.insertvalue %3, %2[1] : !llvm.struct<packed (!llvm.array<24 x i8>, !llvm.ptr, !llvm.ptr)>
    %5 = llvm.insertvalue %3, %4[2] : !llvm.struct<packed (!llvm.array<24 x i8>, !llvm.ptr, !llvm.ptr)>
    llvm.return %5 : !llvm.struct<packed (!llvm.array<24 x i8>, !llvm.ptr, !llvm.ptr)>
  }
  llvm.func @f(%d: !llvm.ptr, %x: i64) -> i64 {
    %vt = llvm.mlir.addressof @vt : !llvm.ptr
    %slot = llvm.getelementptr %vt[32] : (!llvm.ptr) -> !llvm.ptr, i8
    %fp = llvm.load %slot : !llvm.ptr -> !llvm.ptr
    %r = llvm.call %fp(%d, %x) : !llvm.ptr, (!llvm.ptr, i64) -> i64
    llvm.return %r : i64
  }
}
"#;
        let got = run(src);
        assert!(got.contains("llvm.call @call(") && !got.contains("llvm.call %"), "{got}");
        assert!(!got.contains("llvm.load"), "{got}");
    }
}
