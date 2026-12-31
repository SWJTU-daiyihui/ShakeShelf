use std::path::PathBuf;

/// Win32 `DROPFILES` 20-byte header (`shlobj_core.h`) for `CF_HDROP` (`15`).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct DropFilesHeader {
    pub p_files: u32,
    pub pt_x: i32,
    pub pt_y: i32,
    pub f_nc: i32,
    pub f_wide: i32,
}

pub const CF_UNICODETEXT_ID: u32 = 13;
pub const CF_HDROP_ID: u32 = 15;

/// Normalizes a path string for Win32 Shell / WeChat / DingTalk / Feishu `CF_HDROP` compatibility.
/// Strips extended-length `\\?\` prefixes produced by `fs::canonicalize` on Windows because
/// WeChat and IM clients reject `\\?\C:\...` paths in `CF_HDROP`.
pub fn normalize_hdrop_path_str(raw: &str) -> String {
    if let Some(unc_tail) = raw.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{}", unc_tail)
    } else if let Some(drive_tail) = raw.strip_prefix(r"\\?\") {
        drive_tail.to_string()
    } else {
        raw.to_string()
    }
}

/// Builds the exact binary `CF_HDROP` (`DROPFILES` + UTF-16LE multi-string + double null) buffer.
/// Cross-platform so Linux `cargo test` verifies every single byte of the Win32 clipboard payload.
pub fn build_cf_hdrop_payload(paths: &[PathBuf]) -> Result<Vec<u8>, String> {
    if paths.is_empty() {
        return Err("没有可写入剪贴板的文件".to_string());
    }

    debug_assert_eq!(std::mem::size_of::<DropFilesHeader>(), 20);
    let header = DropFilesHeader {
        p_files: 20,
        pt_x: 0,
        pt_y: 0,
        f_nc: 0,
        f_wide: 1, // TRUE = UTF-16LE wide characters
    };

    let mut u16_units: Vec<u16> = Vec::with_capacity(paths.len() * 64 + 2);
    for p in paths {
        let resolved = std::fs::canonicalize(p).unwrap_or_else(|_| p.clone());
        let cleaned = normalize_hdrop_path_str(&resolved.to_string_lossy());
        if cleaned.is_empty() {
            continue;
        }
        u16_units.extend(cleaned.encode_utf16());
        u16_units.push(0u16); // Per-path null terminator
    }

    if u16_units.is_empty() {
        return Err("有效文件路径列表为空".to_string());
    }
    u16_units.push(0u16); // Trailing double-null terminator required by CF_HDROP

    let mut buf = Vec::with_capacity(20 + u16_units.len() * 2);
    buf.extend_from_slice(&header.p_files.to_le_bytes());
    buf.extend_from_slice(&header.pt_x.to_le_bytes());
    buf.extend_from_slice(&header.pt_y.to_le_bytes());
    buf.extend_from_slice(&header.f_nc.to_le_bytes());
    buf.extend_from_slice(&header.f_wide.to_le_bytes());

    for unit in u16_units {
        buf.extend_from_slice(&unit.to_le_bytes());
    }

    Ok(buf)
}

/// Builds a UTF-16LE null-terminated byte buffer for `CF_UNICODETEXT` (`13`),
/// normalizing bare `\n` to Windows `\r\n`.
pub fn build_cf_unicodetext_payload(text: &str) -> Vec<u8> {
    let normalized = text.replace("\r\n", "\n").replace('\n', "\r\n");
    let mut units: Vec<u16> = normalized.encode_utf16().collect();
    units.push(0u16);

    let mut bytes = Vec::with_capacity(units.len() * 2);
    for u in units {
        bytes.extend_from_slice(&u.to_le_bytes());
    }
    bytes
}

/// Writes multiple files into the native Windows `CF_HDROP` clipboard so `Ctrl+V` pastes all files
/// at once into WeChat, DingTalk, Feishu, QQ, PowerPoint, and File Explorer.
pub fn set_clipboard_files(paths: &[PathBuf]) -> Result<(), String> {
    if paths.is_empty() {
        return Err("请先选择或添加至少 1 个文件".to_string());
    }
    for p in paths {
        if !p.exists() {
            return Err(format!("文件不存在或已被移除: {}", p.display()));
        }
    }

    let payload = build_cf_hdrop_payload(paths)?;

    #[cfg(target_os = "windows")]
    {
        write_win32_clipboard_raw(CF_HDROP_ID, &payload)
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = payload;
        Ok(())
    }
}

/// Writes plain Unicode text into the Windows `CF_UNICODETEXT` clipboard.
pub fn set_clipboard_unicode_text(text: &str) -> Result<(), String> {
    let payload = build_cf_unicodetext_payload(text);

    #[cfg(target_os = "windows")]
    {
        write_win32_clipboard_raw(CF_UNICODETEXT_ID, &payload)
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = payload;
        Ok(())
    }
}

#[cfg(target_os = "windows")]
fn write_win32_clipboard_raw(format_id: u32, payload: &[u8]) -> Result<(), String> {
    use std::thread;
    use std::time::Duration;
    use windows::Win32::{
        Foundation::{GlobalFree, HANDLE, HWND},
        System::{
            DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData},
            Memory::{
                GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE, GMEM_ZEROINIT,
            },
        },
    };

    unsafe {
        let mut opened = false;
        for _ in 0..4 {
            if OpenClipboard(HWND(std::ptr::null_mut())).is_ok() {
                opened = true;
                break;
            }
            thread::sleep(Duration::from_millis(15));
        }
        if !opened {
            return Err("无法打开 Windows 系统剪贴板（正被其他软件短暂占用，请重试）".to_string());
        }

        let op_res = (|| -> Result<(), String> {
            EmptyClipboard().map_err(|e| format!("清空系统剪贴板失败: {}", e))?;

            let hmem = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, payload.len())
                .map_err(|e| format!("分配剪贴板内存失败: {}", e))?;

            let raw_ptr = GlobalLock(hmem);
            if raw_ptr.is_null() {
                let _ = GlobalFree(hmem);
                return Err("锁定系统剪贴板内存失败".to_string());
            }

            std::ptr::copy_nonoverlapping(payload.as_ptr(), raw_ptr as *mut u8, payload.len());
            // Note: Win32 GlobalUnlock returns FALSE with NO_ERROR when lock count reaches 0.
            let _ = GlobalUnlock(hmem);

            if let Err(e) = SetClipboardData(format_id, HANDLE(hmem.0)) {
                let _ = GlobalFree(hmem);
                return Err(format!("写入系统剪贴板失败: {}", e));
            }
            // Ownership of `hmem` now belongs to Windows — do NOT call GlobalFree on success!
            Ok(())
        })();

        let _ = CloseClipboard();
        op_res
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_windows_verbatim_prefix_for_wechat_hdrop() {
        assert_eq!(
            normalize_hdrop_path_str(r"\\?\C:\Users\Demo\发票.png"),
            r"C:\Users\Demo\发票.png"
        );
        assert_eq!(
            normalize_hdrop_path_str(r"\\?\UNC\nas\share\doc.docx"),
            r"\\nas\share\doc.docx"
        );
    }

    #[test]
    fn builds_exact_20_byte_dropfiles_header_and_utf16le_double_null_list() {
        let p1 = PathBuf::from(r"C:\ShakeShelf\发票_01.png");
        let p2 = PathBuf::from(r"D:\资料\汇报.docx");
        let buf = build_cf_hdrop_payload(&[p1.clone(), p2.clone()]).unwrap();

        // 20-byte DROPFILES header: pFiles=20, pt=(0,0), fNC=0, fWide=1
        assert!(buf.len() > 24);
        assert_eq!(u32::from_le_bytes(buf[0..4].try_into().unwrap()), 20);
        assert_eq!(i32::from_le_bytes(buf[4..8].try_into().unwrap()), 0);
        assert_eq!(i32::from_le_bytes(buf[8..12].try_into().unwrap()), 0);
        assert_eq!(i32::from_le_bytes(buf[12..16].try_into().unwrap()), 0);
        assert_eq!(i32::from_le_bytes(buf[16..20].try_into().unwrap()), 1);

        // Must end with 4 zero bytes (two UTF-16LE 0u16 terminators)
        assert_eq!(&buf[buf.len() - 4..], &[0, 0, 0, 0]);

        // Decode UTF-16LE tail and verify both Chinese paths are intact and null-separated
        let u16_slice: Vec<u16> = buf[20..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        let parts: Vec<String> = u16_slice
            .split(|&ch| ch == 0)
            .filter(|seg| !seg.is_empty())
            .map(String::from_utf16_lossy)
            .collect();

        assert_eq!(parts.len(), 2);
        assert!(parts[0].contains("发票_01.png"));
        assert!(parts[1].contains("汇报.docx"));
    }

    #[test]
    fn unicodetext_payload_normalizes_crlf_and_null_terminates() {
        let raw = build_cf_unicodetext_payload("第一行\n第二行");
        assert_eq!(&raw[raw.len() - 2..], &[0, 0]);
        let u16s: Vec<u16> = raw
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        assert_eq!(*u16s.last().unwrap(), 0);
        let decoded = String::from_utf16_lossy(&u16s[..u16s.len() - 1]);
        assert_eq!(decoded, "第一行\r\n第二行");
    }
}
