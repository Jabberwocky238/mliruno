//! 链接器的输入：GNU ar 静态库（目标文件本身由 [`ElfFile`](crate::ElfFile) 读）

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::TargetError;

/// GNU ar 静态库的成员：（名字, 内容）
pub(super) fn archive_members(name: &str, data: &[u8]) -> Result<Vec<(String, Vec<u8>)>, TargetError> {
    let err = |why: &str| TargetError::new(format!("{name}：{why}"));
    if data.get(..8) != Some(b"!<arch>\n") {
        return Err(err("不是 ar 静态库（thin archive 也不支持）"));
    }
    let mut at = 8;
    let mut long_names: &[u8] = &[];
    let mut out = Vec::new();
    while at + 60 <= data.len() {
        let h = &data[at..at + 60];
        if &h[58..60] != b"`\n" {
            return Err(err("坏的成员头"));
        }
        let field = |r: core::ops::Range<usize>| String::from_utf8_lossy(&h[r]).trim().to_string();
        let size: usize = field(48..58).parse().map_err(|_| err("坏的成员大小"))?;
        let body = data.get(at + 60..at + 60 + size).ok_or_else(|| err("成员被截断"))?;
        let raw = field(0..16);
        if raw == "/" || raw == "/SYM64/" {
            // 符号索引：不用，成员的符号表自己读
        } else if raw == "//" {
            long_names = body;
        } else {
            let member = if let Some(off) = raw.strip_prefix('/') {
                let off: usize = off.parse().map_err(|_| err("坏的长名字"))?;
                let tail = long_names.get(off..).ok_or_else(|| err("长名字越界"))?;
                let end = tail.iter().position(|&b| b == b'\n').unwrap_or(tail.len());
                String::from_utf8_lossy(&tail[..end]).trim_end_matches('/').to_string()
            } else {
                raw.trim_end_matches('/').to_string()
            };
            out.push((format!("{name}({member})"), body.to_vec()));
        }
        at += 60 + size + (size & 1);
    }
    Ok(out)
}
