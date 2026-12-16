//! RISC-V 的 `.riscv.attributes` 合并（同 lld 的 `mergeAttributesSection`）：各输入的属性节合成一个输出节，另有
//! `PT_RISCV_ATTRIBUTES` 指向它。
//!
//! - `Tag_stack_align`（4）：必须一致；`Tag_unaligned_access`（6）：按位或；`Tag_atomic_abi`（14）：同 lld 的相容规则；
//! - `Tag_arch`（5）：扩展取并集（同名取较高版本），按 LLVM 的规范次序（`compareExtension`）重写成 `rv64i2p1_m2p0_…`；
//!   不再推导隐含扩展（编译器写出的已是带隐含扩展的规范形式）；
//! - 其余已知标签（`priv_spec*`）：各输入一致才保留，否则为 0 / 空。
//!
//! 写出次序同 lld：整数属性在前、字符串属性在后，各按 LLVM `DenseMap<unsigned, …>` 的遍历次序（桶号 `键 × 37 mod 64`）。

use crate::LinkArch;
use super::Session;
use crate::TargetError;

pub(super) const SHT_RISCV_ATTRIBUTES: u32 = 0x7000_0003;
const STACK_ALIGN: u64 = 4;
const ARCH: u64 = 5;
const UNALIGNED_ACCESS: u64 = 6;
const ATOMIC_ABI: u64 = 14;
/// LLVM 认识的标签（`RISCVAttributeTags`），别的丢弃
const KNOWN: [u64; 7] = [4, 5, 6, 8, 10, 12, 14];
/// `RISCVISAUtils::AllStdExts`
const ALL_STD_EXTS: &str = "mafdqlcbkjtpvnh";

fn uleb(b: &[u8], p: &mut usize) -> Option<u64> {
    let (mut v, mut sh) = (0u64, 0);
    loop {
        let x = *b.get(*p)?;
        *p += 1;
        v |= u64::from(x & 0x7f) << sh;
        if x & 0x80 == 0 {
            return Some(v);
        }
        sh += 7;
    }
}

fn put_uleb(out: &mut Vec<u8>, mut v: u64) {
    loop {
        let x = (v & 0x7f) as u8;
        v >>= 7;
        out.push(if v == 0 { x } else { x | 0x80 });
        if v == 0 {
            return;
        }
    }
}

/// 一个属性节里 `riscv` 厂商、`Tag_File` 下的属性：（标签, 整数值或字符串）
fn parse(b: &[u8]) -> Option<Vec<(u64, Result<u64, String>)>> {
    let mut out = Vec::new();
    if b.first() != Some(&b'A') {
        return None;
    }
    let mut p = 1;
    while p + 4 <= b.len() {
        let len = u32::from_le_bytes(b[p..p + 4].try_into().ok()?) as usize;
        let end = p.checked_add(len)?.min(b.len());
        let mut q = p + 4;
        let nul = q + b[q..end].iter().position(|&c| c == 0)?;
        let vendor = &b[q..nul];
        q = nul + 1;
        while vendor == b"riscv" && q + 5 <= end {
            let tag = b[q];
            let size = u32::from_le_bytes(b[q + 1..q + 5].try_into().ok()?) as usize;
            let sub_end = q.checked_add(size)?.min(end);
            let mut r = q + 5;
            while tag == 1 && r < sub_end {
                let t = uleb(b, &mut r)?;
                if t % 2 == 1 {
                    let z = r + b[r..sub_end].iter().position(|&c| c == 0)?;
                    out.push((t, Err(String::from_utf8_lossy(&b[r..z]).into_owned())));
                    r = z + 1;
                } else {
                    out.push((t, Ok(uleb(b, &mut r)?)));
                }
            }
            q = sub_end;
        }
        p = end.max(p + 1);
    }
    Some(out)
}

/// LLVM 的 `singleLetterExtensionRank`
fn letter_rank(c: char) -> u32 {
    match c {
        'i' => 0,
        'e' => 1,
        _ => ALL_STD_EXTS.find(c).map_or(2 + ALL_STD_EXTS.len() as u32 + (c as u32).wrapping_sub('a' as u32), |p| p as u32 + 2),
    }
}

/// LLVM 的 `getExtensionRank`
fn ext_rank(n: &str) -> u32 {
    let mut cs = n.chars();
    match cs.next() {
        Some('s') => 2 << 6,
        Some('z') => 1 << 6 | cs.next().map_or(0, letter_rank),
        Some('x') => 3 << 6,
        Some(c) if n.len() == 1 => letter_rank(c),
        _ => 4 << 6,
    }
}

/// `rv64i2p1_m2p0_…` → XLEN 与各扩展（名字, 主版本, 次版本）
fn parse_arch(s: &str) -> Option<(u32, Vec<(String, u64, u64)>)> {
    let rest = s.strip_prefix("rv")?;
    let xlen: u32 = rest.get(..2)?.parse().ok()?;
    let mut exts = Vec::new();
    for tok in rest[2..].split('_') {
        // 名字 + 主版本数字 + `p` + 次版本数字；名字取最短（`zve32x1p0` → `zve32x`）
        let (head, minor) = tok.rsplit_once('p')?;
        let digits = head.len() - head.bytes().rev().take_while(u8::is_ascii_digit).count();
        let (name, major) = head.split_at(digits);
        if name.is_empty() || major.is_empty() {
            return None;
        }
        exts.push((name.to_string(), major.parse().ok()?, minor.parse().ok()?));
    }
    Some((xlen, exts))
}

/// LLVM `DenseMap<unsigned, …>`（64 个桶）的遍历次序
fn dense_order(k: u64) -> u64 {
    (k.wrapping_mul(37)) & 63
}

impl<A: LinkArch> Session<'_, A> {
    /// 合并各输入的 `.riscv.attributes`；不是 RISC-V 或都没有为 `None`
    pub(super) fn riscv_attributes(&self) -> Result<Option<Vec<u8>>, TargetError> {
        if !self.arch.riscv_attributes() {
            return Ok(None);
        }
        let mut ints: Vec<(u64, u64)> = Vec::new();
        let mut strs: Vec<(u64, String)> = Vec::new();
        let mut exts: Vec<(String, u64, u64)> = Vec::new();
        let (mut xlen, mut any) = (0, false);
        for (fi, f) in self.files.iter().enumerate() {
            for (si, s) in f.sections().iter().enumerate() {
                if s.kind != SHT_RISCV_ATTRIBUTES || self.discarded.contains(&(fi, si)) {
                    continue;
                }
                any = true;
                let attrs = parse(f.bytes(si)).ok_or_else(|| TargetError::new(format!("{}：读不懂 .riscv.attributes", f.name())))?;
                for tag in KNOWN {
                    // 同一标签出现多次时取最后一个（LLVM ELFAttributeParser 的 map 覆盖）
                    let Some((_, v)) = attrs.iter().rev().find(|(t, _)| *t == tag) else { continue };
                    let slot = ints.iter().position(|(t, _)| *t == tag);
                    match (tag, v) {
                        (STACK_ALIGN, Ok(i)) => match slot {
                            None => ints.push((tag, *i)),
                            Some(k) if ints[k].1 != *i => return Err(TargetError::new(format!("{}：stack_align={i} 与前面的输入（{}）不同", f.name(), ints[k].1))),
                            Some(_) => {}
                        },
                        (UNALIGNED_ACCESS, Ok(i)) => match slot {
                            None => ints.push((tag, *i)),
                            Some(k) => ints[k].1 |= *i,
                        },
                        (ATOMIC_ABI, Ok(i)) => match slot {
                            None => ints.push((tag, *i)),
                            Some(k) => ints[k].1 = merge_atomic(ints[k].1, *i).ok_or_else(|| TargetError::new(format!("{}：atomic_abi={i} 与前面的输入（{}）不相容", f.name(), ints[k].1)))?,
                        },
                        (ARCH, Err(a)) => {
                            let (x, list) = parse_arch(a).ok_or_else(|| TargetError::new(format!("{}：读不懂 arch 属性 `{a}`", f.name())))?;
                            if exts.is_empty() {
                                xlen = x;
                            }
                            for (n, ma, mi) in list {
                                match exts.iter_mut().find(|e| e.0 == n) {
                                    Some(e) if (e.1, e.2) < (ma, mi) => (e.1, e.2) = (ma, mi),
                                    Some(_) => {}
                                    None => exts.push((n, ma, mi)),
                                }
                            }
                        }
                        (_, Ok(i)) => match slot {
                            None => ints.push((tag, *i)),
                            Some(k) if ints[k].1 != *i => ints[k].1 = 0,
                            Some(_) => {}
                        },
                        (_, Err(s)) => match strs.iter().position(|(t, _)| *t == tag) {
                            None => strs.push((tag, s.clone())),
                            Some(k) if strs[k].1 != *s => strs[k].1.clear(),
                            Some(_) => {}
                        },
                    }
                }
            }
        }
        if !any {
            return Ok(None);
        }
        if xlen != 0 && !exts.is_empty() {
            exts.sort_by(|a, b| ext_rank(&a.0).cmp(&ext_rank(&b.0)).then_with(|| a.0.cmp(&b.0)));
            let list: Vec<String> = exts.iter().map(|(n, ma, mi)| format!("{n}{ma}p{mi}")).collect();
            if !strs.iter().any(|(t, _)| *t == ARCH) {
                strs.push((ARCH, format!("rv{xlen}{}", list.join("_"))));
            }
        }
        ints.sort_by_key(|&(t, _)| dense_order(t));
        strs.sort_by_key(|&(t, _)| dense_order(t));
        let mut body = Vec::new();
        for &(t, v) in &ints {
            if v != 0 {
                put_uleb(&mut body, t);
                put_uleb(&mut body, v);
            }
        }
        for (t, s) in &strs {
            if !s.is_empty() {
                put_uleb(&mut body, *t);
                body.extend_from_slice(s.as_bytes());
                body.push(0);
            }
        }
        // 'A'、<长度>"riscv\0"、Tag_File <长度> 属性…
        let mut out = vec![b'A'];
        out.extend_from_slice(&(4 + 6 + 5 + body.len() as u32).to_le_bytes());
        out.extend_from_slice(b"riscv\0");
        out.push(1);
        out.extend_from_slice(&(5 + body.len() as u32).to_le_bytes());
        out.extend_from_slice(&body);
        Ok(Some(out))
    }
}

/// lld 的 `mergeAtomic`：0 未知、1 A6C、2 A6S、3 A7；不相容为 `None`
fn merge_atomic(old: u64, new: u64) -> Option<u64> {
    if old == new || new == 0 {
        return Some(old);
    }
    match (old, new) {
        (0, n) => Some(n),
        (1, 2) | (2, 1) => Some(1),
        (2, 3) | (3, 2) => Some(3),
        (1, 3) | (3, 1) => None,
        _ => None,
    }
}
