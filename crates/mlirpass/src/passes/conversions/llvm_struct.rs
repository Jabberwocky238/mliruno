//! 具名 `!llvm.struct` 的类型转换（MLIR `LLVMTypeConverter::convertIdentifiedStructType` 与字面结构体的
//! `convertStructType`）：元素按 [`LlvmTypes::convert`] 转；有变化时具名结构体改名为 `_Converted.<原名>`，体里对自己的
//! 引用一起改名。没有变化时原样保留。
//!
//! 上游的具名结构体在 Context 里按名字唯一：`_Converted.<名>` 已有、体不同时转换失败。这里类型是文本，没有全局表，
//! 改由用到它的 pass 收集模块里出现过的具名结构体定义（[`identified_defs`]），再用 [`clashes`] 判断冲突。

use mlircontext::TypeData;
use mlirformat::dialects::llvm::LlvmFunc;
use mlirformat::dialects::llvm::LlvmArray;
use mlircontext::{Ty, Context, TypeTrait};
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use mlirformat::dialects::llvm::LlvmStruct;

use super::LlvmTypes;


/// 结构体的元素里原样保留、不转换的 llvm 类型
const LLVM_KEEP: [&str; 9] = ["llvm.ptr", "llvm.array", "llvm.vec", "llvm.func", "llvm.void", "llvm.token", "llvm.label", "llvm.metadata", "llvm.target"];

impl LlvmTypes {
    /// `!llvm.struct<..>` 按元素转换后的类型；没有变化（或不是结构体）为 `None`，调用方沿用原类型，不复制。
    /// `renames` 是外层正在转换的具名结构体的改名。有没有变化比的是 `Type` 本身，不经打印
    fn struct_conv(&self, ctx: &Context, t: Ty, renames: &mut Vec<(String, String)>) -> Option<Ty> {
        let LlvmStruct { name, packed, opaque, fields } = LlvmStruct::of(t, ctx)?;
        let Some(fields) = fields else {
            // 只写名字的引用 / opaque：外层改了名就跟着改
            let to = name.as_ref().and_then(|n| renames.iter().rev().find(|(from, _)| from == n)).map(|(_, to)| to.clone())?;
            return Some(LlvmStruct { name: Some(to), packed, opaque, fields: None }.ty(ctx));
        };
        let Some(n) = name else {
            let out = self.struct_fields(ctx, &fields, renames)?;
            return Some(LlvmStruct { name: None, packed, opaque, fields: Some(merge(fields, out)) }.ty(ctx));
        };
        // 先不改名转一遍：没有变化就原样
        renames.push((n.clone(), n.clone()));
        let same = self.struct_fields(ctx, &fields, renames);
        renames.pop();
        same?;
        let to = format!("_Converted.{n}");
        renames.push((n, to.clone()));
        let out = self.struct_fields(ctx, &fields, renames).unwrap_or_else(|| alloc::vec![None; fields.len()]);
        renames.pop();
        Some(LlvmStruct { name: Some(to), packed, opaque, fields: Some(merge(fields, out)) }.ty(ctx))
    }

    /// 各字段转换后的类型（没变的为 `None`）；全都没变时为 `None`
    fn struct_fields(&self, ctx: &Context, fields: &[Ty], renames: &mut Vec<(String, String)>) -> Option<Vec<Option<Ty>>> {
        let out: Vec<Option<Ty>> = fields.iter().map(|e| self.struct_elem(ctx, *e, renames)).collect();
        out.iter().any(Option::is_some).then_some(out)
    }

    /// 结构体的一个元素转换后的类型；没变为 `None`
    fn struct_elem(&self, ctx: &Context, e: Ty, renames: &mut Vec<(String, String)>) -> Option<Ty> {
        if LlvmStruct::of(e, ctx).is_some() {
            return self.struct_conv(ctx, e, renames);
        }
        if matches!(ctx.ty_data(e), TypeData::Extended { name, .. } if LLVM_KEEP.contains(&ctx.sym_str(*name))) {
            return None;
        }
        Some(self.convert(ctx, e)).filter(|c| *c != e)
    }

    /// `!llvm.struct<..>` 转换后的类型；不用转为 `None`
    pub(super) fn convert_struct(&self, ctx: &Context, ty: Ty) -> Option<Ty> {
        self.struct_conv(ctx, ty, &mut Vec::new()).filter(|out| *out != ty)
    }
}

/// 原字段与转换结果合起来：没变的沿用原字段（移入，不复制）
fn merge(fields: Vec<Ty>, out: Vec<Option<Ty>>) -> Vec<Ty> {
    fields.into_iter().zip(out).map(|(f, o)| o.unwrap_or(f)).collect()
}

/// 类型 `t` 里（连同嵌套的）出现的具名结构体定义，先出现的为准
pub(super) fn identified_defs(ctx: &Context, t: Ty, out: &mut BTreeMap<String, LlvmStruct>) {
    if let Some(s) = LlvmStruct::of(t, ctx) {
        let fields = s.fields.clone().unwrap_or_default();
        if let (Some(n), true) = (&s.name, s.fields.is_some()) {
            if out.contains_key(n) {
                return;
            }
            out.insert(n.clone(), s);
        }
        fields.iter().for_each(|&f| identified_defs(ctx, f, out));
    } else if let Some(a) = LlvmArray::of(t, ctx) {
        identified_defs(ctx, a.elem, out);
    } else if let Some(f) = LlvmFunc::of(t, ctx) {
        f.inputs.iter().copied().chain(f.result).for_each(|x| identified_defs(ctx, x, out));
    } else {
        match ctx.ty_data(t) {
            TypeData::Function { inputs, results } => inputs.iter().chain(results.iter()).for_each(|&x| identified_defs(ctx, x, out)),
            TypeData::Shaped { elem, .. } | TypeData::Complex(elem) => identified_defs(ctx, *elem, out),
            TypeData::Tuple(ts) => ts.iter().for_each(|&x| identified_defs(ctx, x, out)),
            _ => {}
        }
    }
}

/// 转换后的类型 `ty` 里的具名结构体与模块里已有的同名定义（`defs`）体不同
pub(super) fn clashes(ctx: &Context, ty: Ty, defs: &BTreeMap<String, LlvmStruct>) -> bool {
    let mut mine = BTreeMap::new();
    identified_defs(ctx, ty, &mut mine);
    mine.iter().any(|(n, body)| defs.get(n).is_some_and(|d| d != body))
}

/// 字面、不 packed 的 `!llvm.struct<(a, b)>` 的各成员类型
pub(super) fn literal_fields(ctx: &Context, t: Ty) -> Option<Vec<Ty>> {
    LlvmStruct::of(t, ctx).filter(|s| s.name.is_none() && !s.packed)?.fields
}
