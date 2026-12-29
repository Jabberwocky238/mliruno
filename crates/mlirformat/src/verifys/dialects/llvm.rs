//! llvm 方言要看上下文的约束，写在 op 的 `verify(..)` 里（SPEC 6.4）；上游 `LLVMOpBase.td`。报错同上游。

#![allow(non_camel_case_types)]

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Context, Interners, OpId, StaticSingleAssignment, Ty, ValueId};

use crate::{Body, ContextConstraint, Printer, StructParams, VerifyMsg};
use crate::traits::LlvmTy;

/// `llvm.return`：与所在 `llvm.func` 的返回类型一致
pub struct Return;

impl ContextConstraint<(&Vec<ValueId>,)> for Return {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (arg,): (&Vec<ValueId>,)) -> Result<(), crate::VerifyMsg> {
        let itn = ssa.cfg().interners();
        let Some(f) = ssa.op(op).ancestors().find_map(|o| ssa.op(o).get::<crate::dialects::llvm::LLVMFuncOp>()) else { return Ok(()) };
        let AttrData::Type(ft) = itn.attr_data(f.function_type) else { return Ok(()) };
        let Some(ret) = func_result(itn, *ft) else { return Ok(()) };
        let void = Body::name_ty(itn, ret) == Some("llvm.void");
        match (void, arg.first()) {
            (true, None) => Ok(()),
            (true, Some(_)) => Err(String::from("expected no operands").into()),
            (false, None) => Err(String::from("expected 1 operand").into()),
            (false, Some(v)) if ssa.value(*v).ty() != ret => Err(String::from("mismatching result types").into()),
            _ => Ok(()),
        }
    }
}

/// `!llvm.func<ret (args)>` 的返回类型
fn func_result(itn: &Interners, ft: Ty) -> Option<Ty> {
    let body = LlvmTy::type_body(itn, ft, "llvm.func")?.trim().strip_prefix('<')?.strip_suffix('>')?.trim();
    let mut depth = 0i32;
    for (i, c) in body.char_indices() {
        match c {
            '<' | '[' | '{' => depth += 1,
            '>' | ']' | '}' => depth -= 1,
            '(' if depth == 0 => return LlvmTy::nested_type(itn, body[..i].trim()),
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
    }
    None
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
        let itn = ssa.cfg().interners();
        let Some(xs) = Body::array(itn, *flags) else { return Ok(()) };
        let mut seen: Vec<String> = Vec::new();
        for &f in xs {
            // 实现 ModuleFlagAttrInterface 的属性：#llvm.mlir.module_flag，以及 rocdl 的两种 OOB 模式（行为固定为 max）
            let (behavior, key) = if let Some(inner) = LlvmTy::dialect_word(itn, f, "llvm.mlir.module_flag") {
                let mut parts = inner.splitn(3, ',').map(str::trim);
                (parts.next().unwrap_or(""), parts.next().unwrap_or("").trim_matches('"'))
            } else if LlvmTy::dialect_word(itn, f, "rocdl.buffer_oob_mode_flag").is_some() {
                ("max", "amdgpu.buffer.oob.mode")
            } else if LlvmTy::dialect_word(itn, f, "rocdl.tbuffer_oob_mode_flag").is_some() {
                ("max", "amdgpu.tbuffer.oob.mode")
            } else {
                return Err(String::from("expected a module flag attribute").into());
            };
            if behavior == "require" {
                continue;
            }
            if seen.iter().any(|k| k == key) {
                return Err(format!("expected module flag key '{key}' to be unique for non-require flags").into());
            }
            seen.push(String::from(key));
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
            if Body::name_ty(ssa.cfg().interners(), ssa.value(v).ty()) == Some("llvm.array") {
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

impl ContextConstraint<(&Option<Attr>, &bool, &bool, &bool)> for Func {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (linkage, no_inline, always_inline, optimize_none): (&Option<Attr>, &bool, &bool, &bool)) -> Result<(), crate::VerifyMsg> {
        let l = linkage.and_then(|a| LlvmTy::dialect_word(ssa.cfg().interners(), a, "llvm.linkage")).unwrap_or("external");
        if l == "common" {
            return Err(String::from("functions cannot have 'common' linkage").into());
        }
        let o = ssa.op(op);
        let external = o.regions().first().is_none_or(|&r| ssa.region(r).blocks().is_empty());
        if external {
            if l != "external" && l != "extern_weak" {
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
    let Some(spec) = ssa.op(m).data().attr(ssa.cfg().interners(), "dlti.dl_spec") else { return 64 };
    let text = Printer::attr_text(ssa.cfg().interners(), spec);
    // 两种写法：`#dlti.dl_entry<!llvm.ptr, dense<[..]>>` 与 `#dlti.dl_spec<!llvm.ptr = dense<[..]>>`（地址空间 0，即后面不跟 `<`）
    let Some(i) = text.match_indices("!llvm.ptr").map(|(i, _)| i + "!llvm.ptr".len()).find(|&i| text[i..].trim_start().starts_with([',', '='])) else { return 64 };
    let Some(j) = text[i..].find("dense<[") else { return 64 };
    let rest = &text[i + j + "dense<[".len()..];
    let nums: Vec<u32> = rest.split(']').next().unwrap_or("").split(',').filter_map(|x| x.trim().parse().ok()).collect();
    nums.get(3).or(nums.first()).copied().unwrap_or(64)
}

/// `llvm.ptrtoaddr`：结果整数位宽等于数据布局里指针的下标位宽
pub struct PtrToAddr;

impl ContextConstraint<(Ty,)> for PtrToAddr {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (res,): (Ty,)) -> Result<(), crate::VerifyMsg> {
        let itn = ssa.cfg().interners();
        let Some(w) = LlvmTy::int_width(itn, LlvmTy::elem_of(itn, res)) else { return Ok(()) };
        let bits = ptr_index_bits(ssa, op);
        if w == bits { Ok(()) } else { Err(format!("bit-width of integer result type '{}' must match the pointer bitwidth ({bits}) specified in the datalayout", Printer::type_text(itn, LlvmTy::elem_of(itn, res))).into()) }
    }
}

/// `#llvm.blockaddress<function = @f, tag = <id = n>>` 里的函数名与标签号
fn block_addr(itn: &Interners, a: Attr) -> Option<(&str, &str)> {
    let f = crate::Cursor::parse_attr(itn, a.struct_param(itn, "function")?).ok()?;
    let AttrData::SymbolRef(path) = itn.attr_data(f) else { return None };
    let [f] = **path else { return None };
    let id = a.struct_nested_param(itn, "tag", "id")?;
    Some((itn.sym_str(f), id))
}

/// `llvm.blockaddress`：引用的函数里有同号的 `llvm.blocktag`
pub struct BlockAddress;

impl ContextConstraint<(&Attr,)> for BlockAddress {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (a,): (&Attr,)) -> Result<(), crate::VerifyMsg> {
        let missing = || String::from("expects an existing block label target in the referenced function");
        let itn = ssa.cfg().interners();
        let Some((f, id)) = block_addr(itn, *a) else { return Err(missing().into()) };
        let func = ssa.block(ssa.cfg().top()).ops().flat_map(|t| ssa.op(t).preorder()).find(|&o| {
            ssa.op(o).get::<crate::dialects::llvm::LLVMFuncOp>().is_some_and(|g| Body::str(itn, g.sym_name) == Some(f))
        });
        let Some(func) = func else { return Err(missing().into()) };
        let found = ssa.op(func).preorder().any(|o| {
            ssa.op(o).get::<crate::dialects::llvm::BlockTagOp>().is_some_and(|t| Printer::attr_text(itn, t.tag).split("id = ").nth(1).and_then(|x| x.split('>').next()).map(str::trim) == Some(id))
        });
        if found { Ok(()) } else { Err(missing().into()) }
    }
}
