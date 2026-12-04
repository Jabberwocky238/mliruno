//! `mlirformat tblgen --interfaces`: a trait for each op interface of the given ODS files, one
//! generated file for each (`<file>.gen.rs`). A trait's supertraits are `OpInterface` and its
//! ODS base interfaces; it is generic over the IR context `C: Context` its methods see, takes
//! the op struct as `&self` (a setter: `&mut self`), and has no default bodies.
//!
//! A C++ type the tables below do not map is an error: add it to a table, never let it pass.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value as Json};

const KEYWORDS: &[&str] = &[
    "as", "box", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "static",
    "struct", "super", "trait", "true", "type", "unsafe", "use", "where", "while", "yield", "async", "await", "try", "op", "cx", "rw",
];

/// Scalars: the C++ type to the Rust type held, and `StringRef` taken
const SCALARS: &[(&str, &str)] = &[("bool", "bool"), ("unsigned", "u32"), ("int", "i32"), ("int32_t", "i32"), ("int64_t", "i64"), ("uint64_t", "u64"), ("void", "()")];

/// A C++ value type, without namespaces, `const`, `&` and `*`, to its Rust type
const VALUES: &[(&str, &str)] = &[
    ("LogicalResult", "Result<(), Error>"),
    ("StringAttr", "Str<'a>"),
    ("RegionKind", "RegionKind"),
    ("SymbolTable::Visibility", "Visibility"),
    ("Value", "ValueId"),
    ("OpResult", "ValueId"),
    ("BlockArgument", "ValueId"),
    ("Type", "Type<'a>"),
    ("ShapedType", "Type<'a>"),
    ("VectorType", "Type<'a>"),
    ("PtrLikeTypeInterface", "Type<'a>"),
    ("Attribute", "Attribute<'a>"),
    ("ArrayAttr", "Attribute<'a>"),
    ("DictionaryAttr", "Attribute<'a>"),
    ("TypeAttr", "Attribute<'a>"),
    ("AffineMapAttr", "Attribute<'a>"),
    ("arith::FastMathFlagsAttr", "Attribute<'a>"),
    ("arith::IntegerOverflowFlagsAttr", "Attribute<'a>"),
    ("arith::RoundingModeAttr", "Attribute<'a>"),
    ("FastMathFlagsAttr", "Attribute<'a>"),
    ("IntegerOverflowFlagsAttr", "Attribute<'a>"),
    ("RoundingModeAttr", "Attribute<'a>"),
    ("vector::MaskingOpInterface", "OpId"),
    ("PropertyRef", "Attribute<'a>"),
    ("DataLayoutEntryInterface", "Attribute<'a>"),
    ("DataLayoutSpecInterface", "Attribute<'a>"),
    ("TargetDeviceSpecInterface", "Attribute<'a>"),
    ("TargetSystemSpecInterface", "Attribute<'a>"),
    ("AffineMap", "AffineMap"),
    ("Operation", "OpId"),
    ("Region", "RegionId"),
    ("Block", "BlockId"),
    ("OpOperand", "Operand"),
    ("Location", "Option<Str<'a>>"),
    ("OpFoldResult", "Ofr"),
    ("RegionSuccessor", "Succ"),
    ("RegionBranchPoint", "Point"),
    ("SuccessorOperands", "SuccessorOperands<'a>"),
    ("MemorySlot", "MemorySlot<'a>"),
    ("DestructurableMemorySlot", "DestructurableMemorySlot<'a>"),
    ("DeletionKind", "Deletion"),
    ("DataLayout", "C::DataLayout"),
    ("TypeSize", "TypeSize"),
    ("MaybeAlign", "Option<u64>"),
    ("TilingResult", "TilingResult"),
    ("MergeResult", "MergeResult"),
    ("Range", "Range"),
    ("utils::IteratorType", "IteratorType"),
    ("ReductionTilingStrategy", "ReductionTilingStrategy"),
    ("HyperrectangularSlice", "HyperrectangularSlice"),
    ("InnerTileAlignment", "InnerTileAlignment"),
    ("ConstantIntRanges", "ConstantIntRanges"),
    ("IntegerValueRange", "IntegerValueRange"),
    ("IntegerDivisibility", "IntegerDivisibility"),
    ("StridedMetadataRange", "StridedMetadataRange"),
    ("ShapedTypeComponents", "ShapedTypeComponents<'a>"),
    ("InvocationBounds", "InvocationBounds"),
    ("CallInterfaceCallable", "Callable<'a>"),
    ("APInt", "ApInt"),
    ("Speculation::Speculatability", "Speculatability"),
    ("HoistingKind", "HoistingKind"),
    ("SideEffects::EffectInstance<MemoryEffects::Effect>", "EffectInstance"),
    // an op that implements the interface the type names
    ("SubsetOpInterface", "OpId"),
    ("LoopLikeOpInterface", "OpId"),
    ("MemorySpaceCastOpInterface", "OpId"),
    ("OffsetSizeAndStrideOpInterface", "OpId"),
    ("DestructurableAllocationOpInterface", "OpId"),
    ("PromotableAllocationOpInterface", "OpId"),
    ("TypeConverterBuilderOpInterface", "OpId"),
    ("transform::TypeConverterBuilderOpInterface", "OpId"),
    ("transform::NormalFormAttrInterface", "Attribute<'a>"),
    ("DiagnosedSilenceableFailure", "Diagnosed"),
    ("transform::TransformResults", "TransformResults<'a>"),
    ("transform::TransformState", "TransformState<'a>"),
    ("RewritePatternSet", "C::Patterns"),
    ("TypeConverter", "C::TypeConverter<'a>"),
    ("ConversionTarget", "C::ConversionTarget<'a>"),
];

/// The types a method takes by non-`const` reference to fill or change: taken `&mut`
const MUTABLE: &[&str] = &["TransformResults<'a>", "TransformState<'a>", "C::Patterns", "C::TypeConverter<'a>", "C::ConversionTarget<'a>", "C::ConversionPatterns<'a>"];

/// Where one interface's C++ type means another Rust type than elsewhere: (interface, C++
/// type, Rust type). A conversion pattern descriptor's `RewritePatternSet` holds conversion
/// patterns.
const OVERRIDES: &[(&str, &str, &str)] = &[("ConversionPatternDescriptorOpInterface", "RewritePatternSet", "C::ConversionPatterns<'a>")];

/// A C++ range a method reads, to the Rust type of an element
const RANGES: &[(&str, &str)] = &[
    ("ValueRange", "ValueId"),
    ("OperandRange", "ValueId"),
    ("ResultRange", "ValueId"),
    ("Operation::operand_range", "ValueId"),
    ("Block::BlockArgListType", "ValueId"),
    ("ValueShapeRange", "ValueId"),
    ("TypeRange", "Type<'a>"),
    ("RegionRange", "RegionId"),
    ("DataLayoutEntryListRef", "Attribute<'a>"),
    ("MutableOperandRange", "Operand"),
    ("iterator_range<Block::iterator>", "OpId"),
    ("ReifiedRankedShapedTypeDims", "Vec<Ofr>"),
    ("SymbolTable::UseRange", "SymbolUse<'a>"),
];

/// A C++ callback a method takes, to the Rust closure type
const CALLBACKS: &[(&str, &str)] = &[
    ("function_ref<bool(Value,Value)>", "&dyn Fn(ValueId, ValueId) -> bool"),
    ("function_ref<bool(OpFoldResult,OpFoldResult)>", "&dyn Fn(Ofr, Ofr) -> bool"),
    ("SetIntRangeFn", "&mut dyn FnMut(ValueId, ConstantIntRanges)"),
    ("SetIntLatticeFn", "&mut dyn FnMut(ValueId, IntegerValueRange)"),
    ("SetIntDivisibilityFn", "&mut dyn FnMut(ValueId, IntegerDivisibility)"),
    ("SetStridedMetadataRangeFn", "&mut dyn FnMut(ValueId, StridedMetadataRange)"),
    ("OpAsmSetValueNameFn", "&mut dyn FnMut(ValueId, &str)"),
    ("OpAsmSetBlockNameFn", "&mut dyn FnMut(BlockId, &str)"),
    ("GetIntRangeFn", "&dyn Fn(ValueId) -> IntegerValueRange"),
    ("NewYieldValuesFn", "&mut dyn FnMut(&mut C::Builder<'_, 'a>, Option<Str<'a>>, &[ValueId]) -> Vec<ValueId>"),
];

/// A parameter of these types is the builder the method makes IR with
const BUILDERS: &[&str] = &["OpBuilder", "RewriterBase", "transform::TransformRewriter"];
/// A parameter of these types has no Rust counterpart: it is left out
const DROPPED: &[&str] = &["MLIRContext", "SymbolTableCollection"];

/// The names a generated file may use, from the crate root
const CRATE_NAMES: &[&str] = &["AffineMap", "ApInt", "Attribute", "BlockId", "Error", "OpId", "RegionId", "Str", "Type", "ValueId"];
/// The names a generated file may use, from `super::types`
const TYPE_NAMES: &[&str] = &[
    "Callable", "ConstantIntRanges", "Deletion", "Diagnosed", "TransformResults", "TransformState", "HoistingKind", "DestructurableMemorySlot", "EffectInstance", "HyperrectangularSlice", "InnerTileAlignment", "IntegerDivisibility", "IntegerValueRange",
    "InvocationBounds", "IteratorType", "MemorySlot", "MergeResult", "Ofr", "Operand", "Point", "Range", "ReductionTilingStrategy", "RegionKind", "ShapedTypeComponents", "Speculatability",
    "StridedMetadataRange", "Succ", "SuccessorOperands", "SymbolUse", "TilingResult", "TypeSize", "Visibility",
];

/// Methods returning a `Value` that is null where the op has none (their docs say so, or the
/// operand or result behind it is optional, or what it builds cannot be)
const NULLABLE: [&str; 6] = ["getMask", "getWriteOpVal", "getAsyncToken", "getMaskingOp", "getRoundingModeAttr", "buildSubsetExtraction"];

fn find<'t>(table: &'t [(&str, &str)], key: &str) -> Option<&'t str> {
    table.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

/// `t` with spaces evened and the `mlir::`, `llvm::`, `std::` namespaces taken off
fn norm(t: &str) -> String {
    let mut t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    for ns in ["::mlir::", "::llvm::", "::std::", "mlir::", "llvm::", "std::"] {
        t = t.replace(ns, "");
    }
    t.replace(" >", ">").replace("< ", "<").replace(", ", ",")
}

/// `t` without `const`, `&` and `*`: the type, whether it was `const`, whether by reference
fn strip(t: &str) -> (String, bool, bool) {
    let t = norm(t);
    let (t, konst) = match t.strip_prefix("const ") {
        Some(rest) => (rest.to_string(), true),
        None => (t, false),
    };
    let by_ref = t.ends_with('&') || t.ends_with('*');
    (t.trim_end_matches(['&', '*']).trim().to_string(), konst, by_ref)
}

/// `name<args>`: the name and its arguments, split at top-level commas
fn template(t: &str) -> Option<(&str, Vec<String>)> {
    let open = t.find('<')?;
    let name = &t[..open];
    if !t.ends_with('>') || !name.chars().all(|c| c.is_alphanumeric() || c == '_' || c == ':') {
        return None;
    }
    let (mut args, mut depth, mut cur) = (Vec::new(), 0i32, String::new());
    for c in t[open + 1..t.len() - 1].chars() {
        match c {
            ',' if depth == 0 => {
                args.push(cur.trim().to_string());
                cur.clear();
                continue;
            }
            '<' => depth += 1,
            '>' => depth -= 1,
            _ => {}
        }
        cur.push(c);
    }
    args.push(cur.trim().to_string());
    Some((name, args))
}

/// The Rust type of a C++ value `t` held or returned
fn owned(t: &str) -> Result<String, String> {
    let (t, _, _) = strip(t);
    if t == "StringRef" {
        return Ok("String".into());
    }
    if let Some(s) = find(SCALARS, &t).or_else(|| find(VALUES, &t)) {
        return Ok(s.into());
    }
    if let Some(r) = find(RANGES, &t) {
        return Ok(format!("Vec<{r}>"));
    }
    if find(CALLBACKS, &t).is_some() {
        return Err(format!("{t} (a callback, only taken)"));
    }
    let Some((name, args)) = template(&t) else { return Err(t) };
    Ok(match name {
        "optional" => format!("Option<{}>", owned(&args[0])?),
        // an object made, or none
        "unique_ptr" => format!("Option<Box<{}>>", owned(&args[0])?),
        "FailureOr" => format!("Result<{}, Error>", owned(&args[0])?),
        "SmallVector" | "SmallVectorImpl" | "ArrayRef" | "MutableArrayRef" | "SetVector" | "SmallPtrSetImpl" => format!("Vec<{}>", owned(&args[0])?),
        "array" => format!("[{}; {}]", owned(&args[0])?, args[1]),
        "DenseMap" | "SmallMapVector" => format!("Vec<({}, {})>", owned(&args[0])?, owned(&args[1])?),
        "pair" => format!("({}, {})", owned(&args[0])?, owned(&args[1])?),
        "TypedValue" => "ValueId".into(),
        _ => return Err(t),
    })
}

/// The Rust type of a C++ parameter `t` a method reads
fn taken(t: &str) -> Result<String, String> {
    let (n, konst, by_ref) = strip(t);
    if let Some(c) = find(CALLBACKS, &n) {
        return Ok(c.into());
    }
    if n == "StringRef" {
        return Ok("&str".into());
    }
    if let Some(r) = find(RANGES, &n) {
        return Ok(format!("&[{r}]"));
    }
    if let Some((name, args)) = template(&n) {
        if name == "ArrayRef" && args == ["Attribute"] {
            // an operand's constant value, `None` where it is not known
            return Ok("&[Option<Attribute<'a>>]".into());
        }
        if matches!(name, "ArrayRef" | "SmallVector" | "SmallVectorImpl" | "SetVector" | "SmallPtrSetImpl" | "MutableArrayRef") {
            return Ok(format!("&[{}]", owned(&args[0])?));
        }
        if matches!(name, "DenseMap" | "SmallMapVector") {
            return Ok(format!("&[({}, {})]", owned(&args[0])?, owned(&args[1])?));
        }
    }
    let o = owned(&n)?;
    let big = ["MemorySlot", "DestructurableMemorySlot", "C::DataLayout", "TilingResult", "ShapedTypeComponents"].iter().any(|b| o.starts_with(b));
    Ok(if by_ref && !konst && MUTABLE.contains(&o.as_str()) {
        format!("&mut {o}")
    } else if (konst && by_ref && !o.starts_with("Vec<")) || big || MUTABLE.contains(&o.as_str()) {
        format!("&{o}")
    } else {
        o
    })
}

/// A non-const reference to a container: a C++ out-parameter, which the Rust method returns
fn is_out(t: &str) -> bool {
    let (n, konst, by_ref) = strip(t);
    if konst || !by_ref {
        return false;
    }
    n == "ReifiedRankedShapedTypeDims" || template(&n).is_some_and(|(name, _)| matches!(name, "SmallVectorImpl" | "SmallVector" | "SmallMapVector" | "DenseMap" | "SmallPtrSetImpl"))
}

fn snake(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let mut out = String::new();
    for (i, &ch) in c.iter().enumerate() {
        if ch.is_ascii_uppercase() && i > 0 {
            let prev = c[i - 1];
            let next_lower = c.get(i + 1).is_some_and(|n| n.is_ascii_lowercase());
            if prev.is_ascii_lowercase() || prev.is_ascii_digit() || (prev.is_ascii_uppercase() && next_lower) {
                out.push('_');
            }
        }
        out.push(ch.to_ascii_lowercase());
    }
    out
}

fn ident(s: &str) -> String {
    let s = snake(s);
    if KEYWORDS.contains(&s.as_str()) { s + "_" } else { s }
}

fn doc(text: &str, indent: &str) -> String {
    let lines: Vec<&str> = text.trim_matches('\n').lines().map(str::trim_end).collect();
    let start = lines.iter().position(|l| !l.trim().is_empty()).unwrap_or(lines.len());
    let lines = &lines[start..];
    let pad = lines.iter().filter(|l| !l.trim().is_empty()).map(|l| l.len() - l.trim_start().len()).min().unwrap_or(0);
    // Markdown as rustdoc reads it: a fence of no language, and a block indented four spaces,
    // are MLIR's text, not Rust to test
    let mut md: Vec<String> = Vec::new();
    let (mut fenced, mut indented, mut blank) = (false, false, true);
    let close = |md: &mut Vec<String>| {
        while md.last().is_some_and(String::is_empty) {
            md.pop();
        }
        md.push("```".into());
    };
    for l in lines {
        let l = l.replace('\t', "    ");
        let l = l.get(pad..).unwrap_or(l.trim_start());
        if indented && !l.is_empty() && !l.starts_with("    ") {
            close(&mut md);
            md.push(String::new());
            indented = false;
        }
        if l.trim_start().starts_with("```") {
            let lang = l.trim_start()[3..].trim();
            md.push(if !fenced && (lang.is_empty() || lang.starts_with('{')) { "```text".into() } else { l.trim_start().to_string() });
            fenced = !fenced;
        } else if !fenced && !indented && blank && l.starts_with("    ") {
            md.push("```text".into());
            indented = true;
            md.push(l[4..].to_string());
        } else if indented {
            md.push(l.get(4..).unwrap_or("").to_string());
        } else {
            md.push(l.to_string());
        }
        blank = l.is_empty();
    }
    if indented || fenced {
        close(&mut md);
    }
    let mut out = String::new();
    for l in md {
        let _ = if l.is_empty() { writeln!(out, "{indent}///") } else { writeln!(out, "{indent}/// {l}") };
    }
    out
}

/// The parameters a method takes: (C++ type, name)
fn args(rec: &Map<String, Json>) -> Vec<(String, String)> {
    let list = rec.get("arguments").and_then(|a| a.get("args")).and_then(Json::as_array);
    list.into_iter()
        .flatten()
        .filter_map(|a| {
            let t = a.get(0)?;
            let t = t.as_str().map(String::from).or_else(|| t.get("def").and_then(Json::as_str).map(String::from))?;
            Some((t, a.get(1).and_then(Json::as_str).unwrap_or("").to_string()))
        })
        .collect()
}

fn text<'r>(rec: &'r Map<String, Json>, key: &str) -> &'r str {
    rec.get(key).and_then(Json::as_str).unwrap_or("")
}

/// The Rust signature of the interface method `rec`, named `name`
fn method(rec: &Map<String, Json>, name: &str, iface: &str) -> Result<String, String> {
    let args = args(rec);
    let builder = args.iter().any(|(t, _)| BUILDERS.contains(&strip(t).0.as_str()));
    let ret_cpp = norm(text(rec, "returnType"));
    let setter = !builder && name.starts_with("set") && matches!(ret_cpp.as_str(), "void" | "");
    // a setter changes the op struct itself; others read it with the IR around it
    let mut params: Vec<String> = if setter {
        vec!["&mut self".into()]
    } else if builder {
        vec!["&self".into(), "rw: &mut C::Builder<'_, 'a>".into(), "op: OpId".into()]
    } else {
        vec!["&self".into(), "cx: &C::Ir<'a>".into(), "op: OpId".into()]
    };
    let mut outs = Vec::new();
    for (t, n) in &args {
        let s = strip(t).0;
        if BUILDERS.contains(&s.as_str()) || DROPPED.contains(&s.as_str()) {
            continue;
        }
        if let Some((_, _, rust)) = OVERRIDES.iter().find(|(i, c, _)| *i == iface && *c == s) {
            let (_, konst, _) = strip(t);
            params.push(format!("{}: &{}{rust}", ident(n), if konst { "" } else { "mut " }));
        } else if is_out(t) {
            outs.push(owned(t)?);
        } else {
            params.push(format!("{}: {}", ident(n), taken(t)?));
        }
    }
    let mut ret = if ret_cpp.is_empty() { "()".to_string() } else { owned(&ret_cpp)? };
    if ret_cpp.ends_with('*') || (NULLABLE.contains(&text(rec, "name")) && matches!(ret.as_str(), "ValueId" | "OpId" | "Attribute<'a>")) {
        // a pointer returned may be null, and so may a value some methods say they return none of
        ret = format!("Option<{ret}>");
    }
    if !outs.is_empty() {
        let packed = if outs.len() == 1 { outs[0].clone() } else { format!("({})", outs.join(", ")) };
        ret = if ret_cpp == "LogicalResult" {
            format!("Result<{packed}, Error>")
        } else if ret == "()" {
            packed
        } else {
            format!("({ret}, {})", outs.join(", "))
        };
    }
    let tail = if ret == "()" { String::new() } else { format!(" -> {ret}") };
    Ok(format!("    fn {}({}){tail};\n", ident(name), params.join(", ")))
}

/// The op interfaces `td` itself declares, in the order it declares them
fn declared<'r>(all: &'r Map<String, Json>, td: &Path) -> Vec<&'r str> {
    let stem = td.file_name().map_or_else(String::new, |f| f.to_string_lossy().into_owned());
    let line = |k: &str| -> Option<(bool, u32)> {
        let loc = all.get(k)?.get("!locs")?.get(0)?.as_str()?;
        let (file, rest) = loc.split_once(':')?;
        Some((file == stem, rest.split(':').next()?.parse().ok()?))
    };
    let mut out: Vec<(&str, u32)> = all
        .get("!instanceof")
        .and_then(|i| i.get("OpInterface"))
        .and_then(Json::as_array)
        .into_iter()
        .flatten()
        .filter_map(Json::as_str)
        .filter(|k| !all.get(*k).and_then(|r| r.get("!anonymous")).and_then(Json::as_bool).unwrap_or(false))
        .filter_map(|k| line(k).filter(|(here, _)| *here).map(|(_, n)| (k, n)))
        .collect();
    out.sort_by_key(|(_, n)| *n);
    out.into_iter().map(|(k, _)| k).collect()
}

/// The Rust name of the interface record `k`
fn rust_name(all: &Map<String, Json>, k: &str) -> String {
    let r = all.get(k).and_then(Json::as_object);
    match r.map(|r| text(r, "cppInterfaceName")).unwrap_or(k) {
        "Symbol" => "SymbolOpInterface".into(),
        n => n.into(),
    }
}

/// One generated file: its module name and text (base traits as `{base:Record}`)
struct File {
    module: String,
    body: String,
    traits: Vec<String>,
}

fn generate(td: &Path, includes: &[PathBuf], names_of: &mut BTreeMap<String, String>) -> Result<Option<File>, String> {
    let json = super::td::dump_json(core::slice::from_ref(&td.to_path_buf()), includes).map_err(|e| e.to_string())?;
    let Json::Object(all) = serde_json::from_str(&json).map_err(|e| e.to_string())? else { return Err("records: not an object".into()) };
    let names = declared(&all, td);
    if names.is_empty() {
        return Ok(None);
    }
    let shown = td.to_string_lossy();
    let shown = shown.find("mlir/").map_or(&*shown, |i| &shown[i..]);
    // the C++ signatures, kept as they are
    let mut body = format!("// Generated by `mlirformat tblgen --interfaces` from {shown}: do not edit.\n\n#![allow(clippy::too_many_arguments, clippy::type_complexity, clippy::doc_lazy_continuation, clippy::doc_overindented_list_items)]\n\n@USES@");
    let mut traits = Vec::new();
    for k in names {
        let r = all.get(k).and_then(Json::as_object).ok_or_else(|| format!("{k}: no record"))?;
        let rust = rust_name(&all, k);
        names_of.insert(k.to_string(), rust.clone());
        traits.push(rust.clone());
        let bases: Vec<&str> = r.get("baseInterfaces").and_then(Json::as_array).into_iter().flatten().filter_map(|b| b.get("def").and_then(Json::as_str)).collect();
        let sup: Vec<String> = core::iter::once("OpInterface<'a>".to_string()).chain(bases.iter().map(|b| format!("{{base:{b}}}<'a, C>"))).collect();
        body.push('\n');
        body += &doc(text(r, "description"), "");
        let _ = writeln!(body, "pub trait {rust}<'a, C: Context>: {} {{", sup.join(" + "));
        let mut seen: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let methods = r.get("methods").and_then(Json::as_array).into_iter().flatten().filter_map(|m| m.get("def").and_then(Json::as_str));
        for (i, m) in methods.enumerate() {
            let rec = all.get(m).and_then(Json::as_object).ok_or_else(|| format!("{k}: no method record {m}"))?;
            if i > 0 {
                body.push('\n');
            }
            body += &doc(text(rec, "description"), "    ");
            let taken_names: Vec<String> = args(rec)
                .into_iter()
                .filter(|(t, _)| {
                    let s = strip(t).0;
                    !BUILDERS.contains(&s.as_str()) && !DROPPED.contains(&s.as_str()) && !is_out(t)
                })
                .map(|(_, n)| n)
                .collect();
            let mut name = text(rec, "name").to_string();
            if let Some(first) = seen.get(&name) {
                // a C++ overload: named after what it takes that the first does not
                let extra: Vec<&String> = taken_names.iter().filter(|n| !first.contains(n)).collect();
                let extra = if extra.is_empty() { taken_names.iter().collect() } else { extra };
                name = format!("{name}_with_{}", extra.iter().map(|n| snake(n)).collect::<Vec<_>>().join("_"));
            }
            seen.entry(name.clone()).or_insert(taken_names);
            body += &method(rec, &name, &rust).map_err(|t| format!("{k}.{name}: unmapped C++ type `{t}`"))?;
        }
        body += "}\n";
        let _ = write!(body, "\nimpl<C: Context> Interface for dyn {rust}<'static, C> {{\n    type Dyn<'a> = dyn {rust}<'a, C> + 'a;\n}}\n");
    }
    let stem = td.file_stem().map_or_else(String::new, |s| s.to_string_lossy().into_owned());
    Ok(Some(File { module: snake(&stem), body, traits }))
}

/// Whether `code` (doc comments aside) writes the name `n`
fn writes(code: &str, n: &str) -> bool {
    code.lines().filter(|l| !l.trim_start().starts_with("///")).any(|l| {
        l.match_indices(n).any(|(i, _)| {
            let before = l[..i].chars().next_back();
            let after = l[i + n.len()..].chars().next();
            !before.is_some_and(|c| c.is_alphanumeric() || c == '_') && !after.is_some_and(|c| c.is_alphanumeric() || c == '_')
        })
    })
}

/// Writes `<out>/<file>.gen.rs` for each ODS file in `tds` that declares an op interface
pub fn run(tds: &[PathBuf], includes: &[PathBuf], out: &Path) -> Result<Vec<String>, String> {
    let mut names_of = BTreeMap::new();
    let mut files = Vec::new();
    for td in tds {
        if let Some(f) = generate(td, includes, &mut names_of).map_err(|e| format!("{}: {e}", td.display()))? {
            files.push(f);
        }
    }
    let owner: BTreeMap<String, String> = files.iter().flat_map(|f| f.traits.iter().map(|t| (t.clone(), f.module.clone()))).collect();
    let mut report = Vec::new();
    for f in &files {
        let mut body = f.body.clone();
        while let Some(at) = body.find("{base:") {
            let end = at + body[at..].find('}').ok_or("unclosed base")?;
            let record = &body[at + 6..end];
            let rust = names_of.get(record).ok_or_else(|| format!("{}: base interface `{record}` is in no generated file", f.module))?.clone();
            body.replace_range(at..=end, &rust);
        }
        let mut uses = String::new();
        if writes(&body, "String") {
            uses += "use alloc::string::String;\n";
        }
        if writes(&body, "Vec") {
            uses += "use alloc::vec::Vec;\n";
        }
        if writes(&body, "Box") {
            uses += "use alloc::boxed::Box;\n";
        }
        if !uses.is_empty() {
            uses.push('\n');
        }
        let crate_names: Vec<&str> = CRATE_NAMES.iter().copied().filter(|n| writes(&body, n)).collect();
        if !crate_names.is_empty() {
            let _ = writeln!(uses, "use crate::{{{}}};", crate_names.join(", "));
        }
        let types: Vec<&str> = TYPE_NAMES.iter().copied().filter(|n| writes(&body, n)).collect();
        if !types.is_empty() {
            let _ = writeln!(uses, "use super::types::{{{}}};", types.join(", "));
        }
        uses += "use super::{Context, Interface, OpInterface};\n";
        for (t, m) in &owner {
            if *m != f.module && writes(&body, t) {
                let _ = writeln!(uses, "use super::{m}::{t};");
            }
        }
        let body = body.replacen("@USES@", &uses, 1);
        let path = out.join(format!("{}.gen.rs", f.module));
        std::fs::write(&path, body).map_err(|e| format!("writing {}: {e}", path.display()))?;
        report.push(format!("{}: {} interfaces", path.display(), f.traits.len()));
    }
    let listed = std::fs::read_to_string(out.join("mod.rs")).unwrap_or_default();
    let missing: Vec<&str> = files.iter().map(|f| f.module.as_str()).filter(|m| !listed.contains(&format!("#[path = \"{m}.gen.rs\"]"))).collect();
    if !missing.is_empty() {
        return Err(format!("{}: has no `#[path = \"<m>.gen.rs\"] pub mod <m>;` for {missing:?}", out.join("mod.rs").display()));
    }
    report.push(format!("{} files, {} traits", files.len(), names_of.len()));
    Ok(report)
}
