//! `LinalgToStandard`：缓冲区语义的 linalg 结构化 op 换成对库函数的 `func.call`（MLIR 的 `-convert-linalg-to-std`，
//! `LinalgToStandard.cpp`）。
//!
//! - 函数名：`linalg.generic` 取 `library_call`；命名 op 按 op 名与各操作数类型拼（上游 `generateLibraryCallName`，
//!   如 `linalg_matmul_viewsxsxf32_viewsxsxf32_viewsxsxf32`）；
//! - 模块里还没有这个函数时，在模块最后一个 op 之前补私有声明（参数的 memref 换成全动态的 strided 布局，带
//!   `llvm.emit_c_interface`）；
//! - 调用处各 memref 操作数先 `memref.cast` 成全动态布局。
//!
//! 同上游是完全转换：有结果（张量语义）或拼不出名字的 op 报错。

use mlirformat::{Shaped, Printer};
use alloc::string::String;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{Attr, AttrData, TypeData, OpId, Ty, ValueId, Context};
use mlirformat::dialects::{func, linalg, memref};
use mlircontext::{At, StaticSingleAssignment};

use super::Build;
use crate::passes::GeneralizeTable;
use crate::{BufferAnalysis, LayoutMap, Pass, PassCx, PassError};

/// linalg 结构化 op 换成库函数调用
pub struct LinalgToStandard {
    table: GeneralizeTable,
}

impl Default for LinalgToStandard {
    fn default() -> Self {
        Self { table: GeneralizeTable::upstream() }
    }
}

/// 全动态 strided 布局（保留内存空间）
fn dynamic_layout(ctx: &Context, t: Ty) -> Ty {
    if !Shaped::memref(t, ctx).is_some() {
        return t;
    }
    let space = Shaped::of(t, ctx).and_then(|s| s.memory_space(ctx));
    BufferAnalysis::memref_of(ctx, t, LayoutMap::FullyDynamic, space)
}

/// 类型拼进函数名（上游 `appendMangledType`）；拼不了为 `None`
fn mangle(ctx: &Context, t: Ty) -> Option<String> {
    match ctx.ty_data(t) {
        _ if let Some(s) = Shaped::of(t, ctx) && s.kind == mlircontext::ShapedKind::MemRef => {
            let mut out = String::from("view");
            for &d in &Shaped::dims_of(t, ctx)? {
                if d == i64::MIN {
                    out.push_str("sx");
                } else {
                    out.push_str(&alloc::format!("{d}x"));
                }
            }
            out.push_str(&mangle(ctx, s.elem)?);
            if let Some(space) = s.memory_space(ctx) {
                out.push_str(&alloc::format!("as{}", ctx.attr_data(space).as_i64()?));
            }
            Some(out)
        }
        _ if let Some(s) = Shaped::of(t, ctx) && s.kind == mlircontext::ShapedKind::Vector => {
            let dims: Vec<String> = Shaped::dims_of(t, ctx)?.iter().map(|d| alloc::format!("{d}")).collect();
            Some(alloc::format!("vector{}{}", dims.join("x"), mangle(ctx, s.elem)?))
        }
        TypeData::Integer { signedness: mlircontext::Signedness::Signless, .. } | &TypeData::Index | TypeData::Float(_) => Some(alloc::format!("{t}", t = Printer::type_text(ctx, t))),
        _ => None,
    }
}

impl<E: Executor + Sync> Pass<E> for LinalgToStandard {
    fn name(&self) -> &str {
        "convert-linalg-to-std"
    }

    fn anchor(&self) -> Option<&str> {
        Some("builtin.module")
    }

    fn run(&self, (_, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        let ctx = cx.ctx();
        let ops: Vec<OpId> = ssa.op(op).preorder().filter(|&o| o != op && (ssa.op(o).is::<linalg::Generic>() || self.table.contains(ssa.op(o).name()))).collect();
        let Some(&top) = ssa.op(op).regions().first().and_then(|&r| ssa.region(r).blocks().first()) else { return Ok(()) };
        let mut b = Build::new(ssa, cx.dialects());
        for o in ops {
            let name = match b.ssa.op(o).get::<linalg::Generic>() {
                Some(g) => match g.library_call.map(|x| ctx.attr_data(x)) {
                    Some(AttrData::Str { text: lit, .. }) => String::from(ctx.sym_str(*lit)),
                    _ => return Err(PassError::new(Pass::<E>::name(self), "No library call defined for op").at(o)),
                },
                None => {
                    let n = b.ssa.op(o).name().replace('.', "_");
                    let mut parts = Vec::new();
                    for &v in b.ssa.op(o).operands() {
                        let Some(m) = mangle(ctx, b.ssa.value(v).ty()) else { return Err(PassError::new(Pass::<E>::name(self), "No library call defined for op").at(o)) };
                        parts.push(m);
                    }
                    alloc::format!("{n}_{}", parts.join("_"))
                }
            };
            if !b.ssa.op(o).results().is_empty() {
                return Err(PassError::new(Pass::<E>::name(self), "Library call for linalg operation can be generated only for ops that have void return types").at(o));
            }
            let operands = b.ssa.op(o).operands().to_vec();
            let types: Vec<Ty> = operands.iter().map(|&v| dynamic_layout(ctx, b.ssa.value(v).ty())).collect();
            let exists = b.ssa.block(top).ops().any(|f| b.ssa.op(f).get::<func::FuncOp>().is_some_and(|f| f.sym_name == name));
            if !exists {
                let decl = func::FuncOp {
                    sym_name: name.clone(),
                    function_type: ctx.ty(TypeData::Function { inputs: types.clone().into(), results: Vec::new().into() }),
                    sym_visibility: Some(String::from("private")),
                    attrs: alloc::vec![(ctx.sym("llvm.emit_c_interface"), Attr::UNIT)],
                    ..Default::default()
                };
                let last = b.ssa.block(top).last_op();
                b.op(&decl, last.map_or(At::End(top), At::Before));
            }
            let mut args: Vec<ValueId> = Vec::new();
            for (&v, t) in operands.iter().zip(&types) {
                if b.ssa.value(v).ty() == *t {
                    args.push(v);
                } else {
                    args.push(b.value(&memref::CastOp { source: v, dest: *t, ..Default::default() }, At::Before(o)));
                }
            }
            let callee = AttrData::SymbolRef(alloc::vec![ctx.sym(&name)].into());
            b.op(&func::Call { callee: ctx.attr(callee), operands: args, ..Default::default() }, At::Before(o));
            b.ssa.op_mut(o).erase();
        }
        Ok(())
    }
}
