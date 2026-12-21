//! 共享内存（地址空间 3）上定长的 `llvm.alloca` → 模块里的 internal 全局 `__global_alloca_<n>`
//! （上游 `AllocaToGlobalPattern`）

use alloc::format;
use alloc::vec;

use mlircontext::{Attribute, OpId, Str};
use mlirformat::At;
use mlirformat::dialects::llvm::{self, LlvmArray, LlvmType};

use crate::passes::conversions::Build;
use super::{ext, table_block};

/// 换掉了就返回 `true`；`next` 为下一个全局的编号
pub(super) fn lower(b: &mut Build<'_, '_>, o: OpId, next: &mut usize) -> bool {
    let Some(a) = b.ssa.op(o).get::<llvm::AllocaOp>() else { return false };
    let ptr = b.ssa.interners().legacy_type(a.res).clone();
    if ptr.llvm_ptr_space() != Some(3) {
        return false;
    }
    let Some(n) = b.ssa.value(a.array_size).defining_op().and_then(|d| b.ssa.op(d).get::<llvm::ConstantOp>()).and_then(|c| c.value.as_i64()) else { return false };
    let Some(top) = table_block(b.ssa, o) else { return false };
    let Attribute::Type(elem) = &a.elem_type else { return false };
    let name = format!("__global_alloca_{}", *next);
    *next += 1;
    let g = llvm::GlobalOp {
        global_type: LlvmArray { len: u64::try_from(n).unwrap_or(0), elem: elem.to_static() }.to_type(),
        sym_name: name.clone(),
        linkage: ext("llvm.linkage", "<internal>"),
        alignment: Some(a.alignment.clone().unwrap_or_else(|| Attribute::of_int(0.into(), mlircontext::Type::int(64)))),
        addr_space: Some(Attribute::of_int(3.into(), mlircontext::Type::int(32))),
        ..Default::default()
    };
    b.op(&g, At::Start(top));
    let h_res = b.ssa.interners().legacy_ty(&ptr);
    let v = b.value(&llvm::AddressOfOp { global_name: Attribute::SymbolRef(vec![Str::from(name)]), res: h_res, ..Default::default() }, At::Before(o));
    b.ssa.op_mut(o).replace(&[v]);
    true
}
