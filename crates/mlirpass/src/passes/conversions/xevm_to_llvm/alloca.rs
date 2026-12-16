//! 共享内存（地址空间 3）上定长的 `llvm.alloca` → 模块里的 internal 全局 `__global_alloca_<n>`
//! （上游 `AllocaToGlobalPattern`）

use alloc::format;
use alloc::vec;

use mlircontext::{Attribute, OpId, Str};
use mlirformat::At;
use mlirformat::dialects::llvm;

use super::super::Build;
use super::{ext, table_block};

/// 换掉了就返回 `true`；`next` 为下一个全局的编号
pub(super) fn lower(b: &mut Build<'_, '_>, o: OpId, next: &mut usize) -> bool {
    let Some(a) = b.ssa.op(o).get::<llvm::AllocaOp>() else { return false };
    let res = a.res.to_string();
    let Some(space) = res.strip_prefix("!llvm.ptr<").and_then(|r| r.strip_suffix('>')).and_then(|n| n.trim().parse::<u32>().ok()) else { return false };
    if space != 3 {
        return false;
    }
    let Some(n) = b.ssa.value(a.array_size).defining_op().and_then(|d| b.ssa.op(d).get::<llvm::ConstantOp>()).and_then(|c| c.value.int_value()) else { return false };
    let Some(top) = table_block(b.ssa, o) else { return false };
    let Attribute::Type(elem) = &a.elem_type else { return false };
    let inner = elem.to_string();
    let inner = inner.strip_prefix("!llvm.").unwrap_or(&inner);
    let name = format!("__global_alloca_{}", *next);
    *next += 1;
    let g = llvm::GlobalOp {
        global_type: mlirformat::Cursor::fixed_type(&format!("!llvm.array<{n} x {inner}>")),
        sym_name: name.clone(),
        linkage: ext("llvm.linkage", "<internal>"),
        alignment: Some(a.alignment.clone().unwrap_or_else(|| Attribute::of_int(0.into(), mlircontext::Type::int(64)))),
        addr_space: Some(Attribute::of_int(3.into(), mlircontext::Type::int(32))),
        ..Default::default()
    };
    b.op(&g, At::Start(top));
    let v = b.value(&llvm::AddressOfOp { global_name: Attribute::SymbolRef(vec![Str::from(name)]), res: a.res.clone(), ..Default::default() }, At::Before(o));
    b.ssa.op_mut(o).replace(&[v]);
    true
}
