//! 具名 `!llvm.struct` 的类型转换（MLIR `LLVMTypeConverter::convertIdentifiedStructType` 与字面结构体的
//! `convertStructType`）：元素按 [`LlvmTypes::convert`] 转；有变化时具名结构体改名为 `_Converted.<原名>`，体里对自己的
//! 引用一起改名。没有变化时原样保留。
//!
//! 上游的具名结构体在 Context 里按名字唯一：`_Converted.<名>` 已有、体不同时转换失败。这里类型是文本，没有全局表，
//! 改由用到它的 pass 收集模块里出现过的具名结构体定义（[`identified_defs`]），再用 [`clashes`] 判断冲突。

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use mlircontext::{IntoStatic, Type};
use mlirformat::dialects::llvm::{LlvmStruct, LlvmType};

use super::LlvmTypes;


/// 结构体的元素里原样保留、不转换的 llvm 类型
const LLVM_KEEP: [&str; 9] = ["llvm.ptr", "llvm.array", "llvm.vec", "llvm.func", "llvm.void", "llvm.token", "llvm.label", "llvm.metadata", "llvm.target"];

impl LlvmTypes {
    /// `!llvm.struct<..>` 按元素转换；`renames` 是外层正在转换的具名结构体的改名。元素都没变时原样返回（比的是 `Type` 本身，不经打印）
    fn struct_conv(&self, t: &Type<'_>, renames: &mut Vec<(String, String)>) -> Type<'static> {
        let Some(s) = t.llvm_struct_fields() else { return t.clone().into_static() };
        let Some(fields) = s.fields.clone() else {
            // 只写名字的引用 / opaque：外层改了名就跟着改
            if let Some(to) = s.name.as_ref().and_then(|n| renames.iter().rev().find(|(from, _)| from == n)).map(|(_, to)| to.clone()) {
                return LlvmStruct { name: Some(to), ..s }.to_type();
            }
            return t.clone().into_static();
        };
        let Some(n) = s.name.clone() else {
            let out: Vec<Type<'static>> = fields.iter().map(|e| self.struct_elem(e, renames)).collect();
            return if out == fields { t.clone().into_static() } else { LlvmStruct { fields: Some(out), ..s }.to_type() };
        };
        // 先不改名转一遍：没有变化就原样
        renames.push((n.clone(), n.clone()));
        let same: Vec<Type<'static>> = fields.iter().map(|e| self.struct_elem(e, renames)).collect();
        renames.pop();
        if same == fields {
            return t.clone().into_static();
        }
        let to = format!("_Converted.{n}");
        renames.push((n, to.clone()));
        let out: Vec<Type<'static>> = fields.iter().map(|e| self.struct_elem(e, renames)).collect();
        renames.pop();
        LlvmStruct { name: Some(to), fields: Some(out), ..s }.to_type()
    }

    /// 结构体的一个元素转换后的类型
    fn struct_elem(&self, e: &Type<'_>, renames: &mut Vec<(String, String)>) -> Type<'static> {
        if e.llvm_struct_fields().is_some() {
            return self.struct_conv(e, renames);
        }
        if e.extended().is_some_and(|x| LLVM_KEEP.contains(&&*x.name)) {
            return e.clone().into_static();
        }
        self.convert(e)
    }

    /// `!llvm.struct<..>` 转换后的类型；不用转为 `None`
    pub(super) fn convert_struct(&self, ty: &Type<'_>) -> Option<Type<'static>> {
        ty.llvm_struct_fields()?;
        let out = self.struct_conv(ty, &mut Vec::new());
        (out != *ty).then_some(out)
    }
}

/// 类型文本里出现的具名结构体定义（名字 → 体），先出现的为准
pub(super) fn identified_defs(text: &str, out: &mut BTreeMap<String, String>) {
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
        let def = mlirformat::Cursor::fixed_type(&format!("!llvm.struct<{inner}>")).llvm_struct_fields();
        if let Some(LlvmStruct { name: Some(n), fields: Some(_), .. }) = def {
            out.entry(n).or_insert_with(|| inner.to_string());
        }
        rest = &after[1..];
    }
}

/// 转换后的类型 `ty` 里的具名结构体与模块里已有的同名定义（`defs`）体不同
pub(super) fn clashes(ty: &Type<'_>, defs: &BTreeMap<String, String>) -> bool {
    let mut mine = BTreeMap::new();
    identified_defs(&ty.to_string(), &mut mine);
    mine.iter().any(|(n, body)| defs.get(n).is_some_and(|d| d.replace("!llvm.", "") != body.replace("!llvm.", "")))
}
