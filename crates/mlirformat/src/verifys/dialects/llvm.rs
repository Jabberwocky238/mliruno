//! llvm 方言要看上下文的约束，写在 op 的 `verify(..)` 里（SPEC 6.4）；上游 `LLVMOpBase.td`。报错同上游。

#![allow(non_camel_case_types)]

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, AttrTrait, Context, OpId, StaticSingleAssignment, Ty, TypeTrait, ValueId};

use crate::dialects::dlti::DlSpec;
use crate::dialects::llvm::{BlockAddressAttr, LlvmArray, LlvmFunc, LlvmPtr, ModFlagBehavior, ModuleFlag};
use crate::dialects::rocdl::{BufferOobModeFlag, TBufferOobModeFlag};
use crate::{Const, ContextConstraint, Printer, VerifyMsg, Linkage};
use crate::traits::LlvmTy;

/// `llvm.return`：与所在 `llvm.func` 的返回类型一致
pub struct Return;

impl ContextConstraint<(&Vec<ValueId>,)> for Return {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (arg,): (&Vec<ValueId>,)) -> Result<(), crate::VerifyMsg> {
        let ctx = ssa.ctx();
        let Some(f) = ssa.op(op).ancestors().find_map(|o| ssa.op(o).get::<crate::dialects::llvm::LLVMFuncOp>()) else { return Ok(()) };
        let AttrData::Type(ft) = ctx.attr_data(f.function_type) else { return Ok(()) };
        let Some(f) = LlvmFunc::of(*ft, ctx) else { return Ok(()) };
        match (f.result, arg.first()) {
            (None, None) => Ok(()),
            (None, Some(_)) => Err(String::from("expected no operands").into()),
            (Some(_), None) => Err(String::from("expected 1 operand").into()),
            (Some(ret), Some(v)) if ssa.value(*v).ty() != ret => Err(String::from("mismatching result types").into()),
            _ => Ok(()),
        }
    }
}

/// 上游 `satisfiesLLVMModule`：所在的 op 是模块（`builtin.module`）
fn at_module_level(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Result<(), crate::VerifyMsg> {
    match ssa.op(op).parent_op() {
        Some(p) if !ssa.op(p).is::<crate::dialects::builtin::ModuleOp>() => Err(String::from("must appear at the module level").into()),
        _ => Ok(()),
    }
}

/// `llvm.linker_options`：只在模块里
pub struct LinkerOptions;

impl ContextConstraint<(&Attr,)> for LinkerOptions {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, _: (&Attr,)) -> Result<(), crate::VerifyMsg> {
        at_module_level(ssa, op)
    }
}

/// `llvm.module_flags`：只在模块里，每项是 `#llvm.mlir.module_flag`，非 require 的键不重复
pub struct ModuleFlags;

impl ContextConstraint<(&Attr,)> for ModuleFlags {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (flags,): (&Attr,)) -> Result<(), crate::VerifyMsg> {
        at_module_level(ssa, op)?;
        let ctx = ssa.ctx();
        let Some(xs) = Const::array_of(ctx, *flags) else { return Ok(()) };
        let mut seen: Vec<String> = Vec::new();
        for &f in xs {
            // 实现 ModuleFlagAttrInterface 的属性：#llvm.mlir.module_flag，以及 rocdl 的两种 OOB 模式（行为固定为 max）
            let (behavior, key) = if let Some(m) = ModuleFlag::of(f, ctx) {
                (m.behavior, m.key)
            } else if BufferOobModeFlag::of(f, ctx).is_some() {
                (ModFlagBehavior::max, String::from("amdgpu.buffer.oob.mode"))
            } else if TBufferOobModeFlag::of(f, ctx).is_some() {
                (ModFlagBehavior::max, String::from("amdgpu.tbuffer.oob.mode"))
            } else {
                return Err(String::from("expected a module flag attribute").into());
            };
            if behavior == ModFlagBehavior::require {
                continue;
            }
            if seen.contains(&key) {
                return Err(format!("expected module flag key '{key}' to be unique for non-require flags").into());
            }
            seen.push(key);
        }
        Ok(())
    }
}

/// `llvm.landingpad`：所在函数有 personality；没有 cleanup 时至少一个子句；非数组子句只能是 null / addressof / addressof 的 bitcast
pub struct Landingpad;

impl ContextConstraint<(&Vec<ValueId>, &bool)> for Landingpad {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (operands, cleanup): (&Vec<ValueId>, &bool)) -> Result<(), crate::VerifyMsg> {
        if let Some(f) = ssa.op(op).ancestors().find_map(|o| ssa.op(o).get::<crate::dialects::llvm::LLVMFuncOp>()) {
            if f.personality.is_none() {
                return Err(VerifyMsg::plain("llvm.landingpad needs to be in a function with a personality"));
            }
        }
        if !*cleanup && operands.is_empty() {
            return Err(VerifyMsg::plain("landingpad instruction expects at least one clause or cleanup attribute"));
        }
        for (i, &v) in operands.iter().enumerate() {
            if LlvmArray::of(ssa.value(v).ty(), ssa.ctx()).is_some() {
                continue;
            }
            let def = ssa.value(v).defining_op();
            let is = |o: Option<OpId>, name: &str| o.is_some_and(|o| ssa.op(o).name() == name);
            if is(def, "llvm.bitcast") {
                let arg = def.map(|d| ssa.op(d).operands()[0]);
                if arg.is_some_and(|a| is(ssa.value(a).defining_op(), "llvm.mlir.addressof")) {
                    continue;
                }
                return Err(VerifyMsg::plain("constant clauses expected"));
            }
            if is(def, "llvm.mlir.zero") || is(def, "llvm.mlir.addressof") {
                continue;
            }
            return Err(VerifyMsg::plain(format!("clause #{i} is not a known constant - null, addressof, bitcast")));
        }
        Ok(())
    }
}

/// `llvm.func`：链接方式、内联属性的搭配、函数里 landingpad / resume 的类型一致
pub struct Func;

impl ContextConstraint<(&Option<Linkage>, &bool, &bool, &bool)> for Func {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (linkage, no_inline, always_inline, optimize_none): (&Option<Linkage>, &bool, &bool, &bool)) -> Result<(), crate::VerifyMsg> {
        let l = linkage.unwrap_or(Linkage::External);
        if l == Linkage::Common {
            return Err(String::from("functions cannot have 'common' linkage").into());
        }
        let o = ssa.op(op);
        let external = o.regions().first().is_none_or(|&r| ssa.region(r).blocks().is_empty());
        if external {
            if l != Linkage::External && l != Linkage::ExternWeak {
                return Err(String::from("external functions must have 'external' or 'extern_weak' linkage").into());
            }
            return Ok(());
        }
        if *no_inline && *always_inline {
            return Err(VerifyMsg::plain("no_inline and always_inline attributes are incompatible"));
        }
        if *optimize_none && !*no_inline {
            return Err(String::from("with optimize_none must also be no_inline").into());
        }
        let mut seen: Option<Ty> = None;
        for x in o.preorder().skip(1) {
            let (ty, msg) = match ssa.op(x).name() {
                "llvm.landingpad" => (ssa.value(ssa.op(x).results()[0]).ty(), "'llvm.landingpad' should have a consistent result type inside a function"),
                "llvm.resume" => (ssa.value(ssa.op(x).operands()[0]).ty(), "'llvm.resume' should have a consistent input type inside a function"),
                _ => continue,
            };
            match seen {
                None => seen = Some(ty),
                Some(t) if t != ty => return Err(VerifyMsg::plain(msg)),
                _ => {}
            }
        }
        Ok(())
    }
}

/// 所在模块的数据布局里地址空间 0 指针的下标位宽（`!llvm.ptr` 的 `dense<[大小, abi, pref(, 下标)]>`）；缺省 64
fn ptr_index_bits(ssa: &StaticSingleAssignment<'_>, op: OpId) -> u32 {
    let Some(m) = ssa.op(op).ancestors().find(|&o| ssa.op(o).is::<crate::dialects::builtin::ModuleOp>()) else { return 64 };
    let Some(spec) = ssa.op(m).data().attr(ssa.ctx(), "dlti.dl_spec") else { return 64 };
    let sizes = DlSpec::of(spec, ssa.ctx()).and_then(|s| s.type_entry(ssa.ctx(), LlvmPtr::default().ty(ssa.ctx()))).and_then(|a| Const::of(ssa.ctx(), a)?.ints(ssa.ctx())).unwrap_or_default();
    sizes.get(3).or(sizes.first()).and_then(|&n| u32::try_from(n).ok()).unwrap_or(64)
}

/// `llvm.ptrtoaddr`：结果整数位宽等于数据布局里指针的下标位宽
pub struct PtrToAddr;

impl ContextConstraint<(Ty,)> for PtrToAddr {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (res,): (Ty,)) -> Result<(), crate::VerifyMsg> {
        let ctx = ssa.ctx();
        let Some(w) = LlvmTy::int_width(ctx, LlvmTy::elem_of(ctx, res)) else { return Ok(()) };
        let bits = ptr_index_bits(ssa, op);
        if w == bits { Ok(()) } else { Err(format!("bit-width of integer result type '{}' must match the pointer bitwidth ({bits}) specified in the datalayout", Printer::type_text(ctx, LlvmTy::elem_of(ctx, res))).into()) }
    }
}

/// `llvm.blockaddress`：引用的函数里有同号的 `llvm.blocktag`
pub struct BlockAddress;

impl ContextConstraint<(&BlockAddressAttr,)> for BlockAddress {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (a,): (&BlockAddressAttr,)) -> Result<(), crate::VerifyMsg> {
        let missing = || String::from("expects an existing block label target in the referenced function");
        let ctx = ssa.ctx();
        let AttrData::SymbolRef(path) = ctx.attr_data(a.function) else { return Err(missing().into()) };
        let [f] = **path else { return Err(missing().into()) };
        let func = ssa.block(ssa.cfg().top()).ops().flat_map(|t| ssa.op(t).preorder()).find(|&o| {
            ssa.op(o).get::<crate::dialects::llvm::LLVMFuncOp>().is_some_and(|g| Const::str_of(ctx, g.sym_name) == Some(ctx.sym_str(f)))
        });
        let Some(func) = func else { return Err(missing().into()) };
        let found = ssa.op(func).preorder().any(|o| {
            ssa.op(o).get::<crate::dialects::llvm::BlockTagOp>().is_some_and(|t| t.tag == a.tag)
        });
        if found { Ok(()) } else { Err(missing().into()) }
    }
}
