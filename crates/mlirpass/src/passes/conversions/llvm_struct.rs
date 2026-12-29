//! 具名 `!llvm.struct` 的类型转换（MLIR `LLVMTypeConverter::convertIdentifiedStructType` 与字面结构体的
//! `convertStructType`）：元素按 [`LlvmTypes::convert`] 转；有变化时具名结构体改名为 `_Converted.<原名>`，体里对自己的
//! 引用一起改名。没有变化时原样保留。
//!
//! 上游的具名结构体在 Context 里按名字唯一：`_Converted.<名>` 已有、体不同时转换失败。这里类型是文本，没有全局表，
//! 改由用到它的 pass 收集模块里出现过的具名结构体定义（[`identified_defs`]），再用 [`clashes`] 判断冲突。

use mlircontext::{Ty, Context, TypeTrait};
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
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
            return Some(ctx.ty(LlvmStruct { name: Some(to), packed, opaque, fields: None }.to_type(ctx)));
        };
        let Some(n) = name else {
            let out = self.struct_fields(ctx, &fields, renames)?;
            return Some(ctx.ty(LlvmStruct { name: None, packed, opaque, fields: Some(merge(fields, out)) }.to_type(ctx)));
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
        Some(ctx.ty(LlvmStruct { name: Some(to), packed, opaque, fields: Some(merge(fields, out)) }.to_type(ctx)))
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
        if e.extended().is_some_and(|x| LLVM_KEEP.contains(&&*x.name)) {
            return None;
        }
        Some(self.convert(ctx, e)).filter(|c| c != e)
    }

    /// `!llvm.struct<..>` 转换后的类型；不用转为 `None`
    pub(super) fn convert_struct(&self, ctx: &Context, ty: Ty) -> Option<Ty> {
        self.struct_conv(ctx, ty, &mut Vec::new()).filter(|out| out != ty)
    }
}

/// 原字段与转换结果合起来：没变的沿用原字段（移入，不复制）
fn merge(fields: Vec<Ty>, out: Vec<Option<Ty>>) -> Vec<Ty> {
    fields.into_iter().zip(out).map(|(f, o)| o.unwrap_or(f)).collect()
}

/// 类型文本里出现的具名结构体定义（名字 → 体），先出现的为准
pub(super) fn identified_defs(ctx: &Context, text: &str, out: &mut BTreeMap<String, String>) {
    let mut rest = text;
    while let Some(i) = rest.find("struct<\"") {
        let after = &rest[i + "struct<".len()..];
        // 到配对的 `>`
        let (mut depth, mut quoted, mut end) = (1i32, false, None);
        let bytes = after.as_bytes();
        for (j, &c) in bytes.iter().enumerate() {
            match c {
                b'"' if j == 0 || bytes[j - 1] != b'\\' => quoted = !quoted,
                _ if quoted => {}
                b'<' => depth += 1,
                b'>' => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(j);
                        break;
                    }
                }
                _ => {}
            }
        }
        let Some(end) = end else { return };
        let inner = &after[..end];
        let def = LlvmStruct::of(mlirformat::Cursor::fixed_type(ctx, &format!("!llvm.struct<{inner}>")), ctx);
        if let Some(LlvmStruct { name: Some(n), fields: Some(_), .. }) = def {
            out.entry(n).or_insert_with(|| inner.to_string());
        }
        rest = &after[1..];
    }
}

/// 转换后的类型 `ty` 里的具名结构体与模块里已有的同名定义（`defs`）体不同
pub(super) fn clashes(ctx: &Context, ty: Ty, defs: &BTreeMap<String, String>) -> bool {
    let mut mine = BTreeMap::new();
    identified_defs(ctx, &ty.to_string(), &mut mine);
    mine.iter().any(|(n, body)| defs.get(n).is_some_and(|d| d.replace("!llvm.", "") != body.replace("!llvm.", "")))
}
