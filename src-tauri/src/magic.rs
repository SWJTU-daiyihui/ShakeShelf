use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

use base64::{engine::general_purpose::STANDARD as BASE64_STANDARD, Engine as _};
use chrono::Local;
use image::{DynamicImage, GenericImageView, ImageFormat, Rgba, RgbaImage};
use uuid::Uuid;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::models::ShelfItem;

/// Classifies file extension into `"image"`, `"document"`, `"archive"`, `"text"`, or `"file"`.
pub fn classify_file_kind(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" => "image",
        "txt" | "md" | "json" | "yaml" | "yml" | "log" => "text",
        "doc" | "docx" | "pdf" | "ppt" | "pptx" | "xls" | "xlsx" | "csv" => "document",
        "zip" | "rar" | "7z" | "tar" | "gz" => "archive",
        _ => "file",
    }
}

/// Generates a compact (`<= 280px` wide) PNG data URL thumbnail for an image.
pub fn make_thumbnail_data_url(img: &DynamicImage) -> Option<String> {
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 {
        return None;
    }
    let thumb = if w > 280 || h > 280 {
        img.thumbnail(280, 280)
    } else {
        img.clone()
    };
    let mut buf = Cursor::new(Vec::with_capacity(24 * 1024));
    thumb.write_to(&mut buf, ImageFormat::Png).ok()?;
    Some(format!(
        "data:image/png;base64,{}",
        BASE64_STANDARD.encode(buf.into_inner())
    ))
}

/// Detects whether raw JPEG or PNG bytes carry EXIF / GPS / XMP / text metadata segments.
pub fn contains_exif_or_privacy_metadata(bytes: &[u8]) -> bool {
    // 1. JPEG: scan markers for APP1 (FF E1 -> Exif\0\0 or http://ns.adobe.com/xap), APP2..APP15, or COM (FF FE)
    if bytes.len() >= 4 && bytes[0] == 0xFF && bytes[1] == 0xD8 {
        let mut idx = 2usize;
        while idx + 4 <= bytes.len() {
            if bytes[idx] != 0xFF {
                break;
            }
            let marker = bytes[idx + 1];
            if marker == 0xFF {
                idx += 1;
                continue;
            }
            if marker == 0xDA || marker == 0xD9 {
                // Start of Scan (SOS) or End of Image (EOI)
                break;
            }
            let seg_len = u16::from_be_bytes([bytes[idx + 2], bytes[idx + 3]]) as usize;
            if seg_len < 2 || idx + 2 + seg_len > bytes.len() {
                break;
            }
            let payload = &bytes[idx + 4..idx + 2 + seg_len];
            if marker == 0xE1
                && (payload.starts_with(b"Exif\0\0") || payload.starts_with(b"http://ns.adobe.com"))
            {
                return true;
            }
            if marker == 0xFE || (0xE2..=0xEF).contains(&marker) {
                return true;
            }
            idx += 2 + seg_len;
        }
        return false;
    }

    // 2. PNG: scan chunks for eXIf, tEXt, iTXt, zTXt, tIME
    if bytes.len() >= 8 && &bytes[0..8] == b"\x89PNG\r\n\x1a\n" {
        let mut idx = 8usize;
        while idx + 12 <= bytes.len() {
            let chunk_len = u32::from_be_bytes([
                bytes[idx],
                bytes[idx + 1],
                bytes[idx + 2],
                bytes[idx + 3],
            ]) as usize;
            let chunk_type = &bytes[idx + 4..idx + 8];
            if matches!(chunk_type, b"eXIf" | b"tEXt" | b"iTXt" | b"zTXt" | b"tIME") {
                return true;
            }
            if chunk_type == b"IEND" {
                break;
            }
            let Some(next_idx) = idx.checked_add(12 + chunk_len) else {
                break;
            };
            idx = next_idx;
        }
    }

    false
}

/// Loads a PNG/JPEG/WebP image, strips 100% of EXIF/GPS/camera/XMP metadata by re-encoding
/// pure decoded pixel buffers into `output_path`, and returns `(new_size_bytes, (w, h), had_metadata, thumb_url)`.
pub fn strip_image_exif(
    input_path: &Path,
    output_path: &Path,
) -> Result<(u64, (u32, u32), bool, Option<String>), String> {
    let raw = fs::read(input_path)
        .map_err(|e| format!("无法读取图片 `{}`: {}", input_path.display(), e))?;
    let had_meta = contains_exif_or_privacy_metadata(&raw);

    let img = image::load_from_memory(&raw)
        .map_err(|e| format!("无法解码图片 `{}`: {}", input_path.display(), e))?;
    let (w, h) = img.dimensions();
    let thumb = make_thumbnail_data_url(&img);

    let ext = output_path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("png")
        .to_ascii_lowercase();

    if let Some(parent) = output_path.parent() {
        let _ = fs::create_dir_all(parent);
    }

    match ext.as_str() {
        "jpg" | "jpeg" => {
            let rgb = img.to_rgb8();
            let mut out = File::create(output_path)
                .map_err(|e| format!("无法写入脱敏图片 `{}`: {}", output_path.display(), e))?;
            let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 92);
            enc.encode_image(&rgb)
                .map_err(|e| format!("JPEG 像素重编码失败: {}", e))?;
        }
        _ => {
            let rgba = img.to_rgba8();
            rgba.save_with_format(output_path, ImageFormat::Png)
                .map_err(|e| format!("PNG 像素重编码失败: {}", e))?;
        }
    }

    let size_bytes = fs::metadata(output_path).map(|m| m.len()).unwrap_or(0);
    Ok((size_bytes, (w, h), had_meta, thumb))
}

/// Packs multiple `(display_name, staged_path)` entries into a clean `.zip` archive,
/// automatically deduplicating archive entry names when files come from different folders.
pub fn pack_to_zip(entries: &[(String, PathBuf)], zip_path: &Path) -> Result<u64, String> {
    if entries.is_empty() {
        return Err("没有可打包的文件".to_string());
    }
    if let Some(parent) = zip_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("无法创建 ZIP 目录 `{}`: {}", parent.display(), e))?;
    }

    let file = File::create(zip_path)
        .map_err(|e| format!("无法创建 ZIP 文件 `{}`: {}", zip_path.display(), e))?;
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .unix_permissions(0o644);

    let mut used_names: HashSet<String> = HashSet::new();
    let mut buf = Vec::new();

    for (display_name, src_path) in entries {
        if !src_path.is_file() {
            continue;
        }
        let clean_base = sanitize_archive_entry_name(display_name);
        let unique_name = deduplicate_name(&clean_base, &mut used_names);

        buf.clear();
        File::open(src_path)
            .and_then(|mut f| f.read_to_end(&mut buf))
            .map_err(|e| format!("读取 `{}` 失败: {}", src_path.display(), e))?;

        zip.start_file(unique_name, opts)
            .map_err(|e| format!("写入 ZIP 条目失败: {}", e))?;
        zip.write_all(&buf)
            .map_err(|e| format!("写入 ZIP 数据失败: {}", e))?;
    }

    zip.finish()
        .map_err(|e| format!("完成 ZIP 归档失败: {}", e))?;
    let total_size = fs::metadata(zip_path).map(|m| m.len()).unwrap_or(0);
    Ok(total_size)
}

fn sanitize_archive_entry_name(name: &str) -> String {
    let base = Path::new(name)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("file");
    let cleaned: String = base
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                '_'
            } else {
                c
            }
        })
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        "item.bin".to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn deduplicate_name(name: &str, used: &mut HashSet<String>) -> String {
    let lower = name.to_lowercase();
    if used.insert(lower) {
        return name.to_string();
    }
    let path = Path::new(name);
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(name);
    let ext = path.extension().and_then(|s| s.to_str());

    let mut counter = 2usize;
    loop {
        let candidate = match ext {
            Some(e) if !e.is_empty() => format!("{} ({}).{}", stem, counter, e),
            _ => format!("{} ({})", stem, counter),
        };
        if used.insert(candidate.to_lowercase()) {
            return candidate;
        }
        counter += 1;
    }
}

/// Stitches multiple images vertically into a single crisp PNG with normalized widths (`<= 1280px`),
/// a `16px` warm paper outer frame (`#F6F4EF`), and `12px` clean dividers.
/// Returns `(size_bytes, canvas_w, canvas_h, preview_data_url)`.
pub fn stitch_images_vertically(
    paths: &[PathBuf],
    out_path: &Path,
) -> Result<(u64, u32, u32, Option<String>), String> {
    if paths.len() < 2 {
        return Err("请至少选择或放入 2 张图片后再执行无缝拼长图".to_string());
    }

    let mut decoded: Vec<DynamicImage> = Vec::with_capacity(paths.len());
    for p in paths {
        let img = image::open(p)
            .map_err(|e| format!("无法打开图片 `{}`: {}", p.display(), e))?;
        let (w, h) = img.dimensions();
        if w > 0 && h > 0 {
            decoded.push(img);
        }
    }

    if decoded.len() < 2 {
        return Err("有效图片不足 2 张，无法拼接长图".to_string());
    }

    let max_input_w = decoded
        .iter()
        .map(|im| im.width())
        .max()
        .unwrap_or(960)
        .clamp(320, 1280);

    let pad: u32 = 16;
    let gap: u32 = 12;

    let mut scaled_slices: Vec<RgbaImage> = Vec::with_capacity(decoded.len());
    let mut total_inner_h: u32 = 0;

    for im in &decoded {
        let (iw, ih) = im.dimensions();
        let target_h = (((ih as u64) * (max_input_w as u64)) / (iw as u64).max(1)).max(1) as u32;
        let resized = if iw == max_input_w {
            im.to_rgba8()
        } else {
            image::imageops::resize(
                &im.to_rgba8(),
                max_input_w,
                target_h,
                image::imageops::FilterType::Triangle,
            )
        };
        total_inner_h = total_inner_h.saturating_add(resized.height());
        scaled_slices.push(resized);
    }

    let total_gaps = gap.saturating_mul((scaled_slices.len().saturating_sub(1)) as u32);
    let canvas_w = max_input_w + pad * 2;
    let canvas_h = (total_inner_h + total_gaps + pad * 2).min(24_000);

    // Warm Mica Paper frame (#F6F4EF)
    let mut canvas = RgbaImage::from_pixel(canvas_w, canvas_h, Rgba([246, 244, 239, 255]));
    let border_tone = Rgba([226, 222, 213, 255]);

    let mut cursor_y = pad;
    for slice in &scaled_slices {
        if cursor_y >= canvas_h {
            break;
        }
        // Subtle 1px hairline around each slice
        draw_rect_border(
            &mut canvas,
            pad.saturating_sub(1),
            cursor_y.saturating_sub(1),
            slice.width() + 2,
            slice.height() + 2,
            border_tone,
        );
        image::imageops::overlay(&mut canvas, slice, pad as i64, cursor_y as i64);
        cursor_y = cursor_y.saturating_add(slice.height() + gap);
    }

    if let Some(parent) = out_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    canvas
        .save_with_format(out_path, ImageFormat::Png)
        .map_err(|e| format!("保存拼接长图失败: {}", e))?;

    let dyn_canvas = DynamicImage::ImageRgba8(canvas);
    let thumb = make_thumbnail_data_url(&dyn_canvas);
    let size_bytes = fs::metadata(out_path).map(|m| m.len()).unwrap_or(0);
    Ok((size_bytes, canvas_w, canvas_h, thumb))
}

/// Generates 5 realistic cross-folder demo items on disk for `run_demo_showcase()`,
/// including a JPEG invoice with an injected APP1 `Exif\0\0` GPS segment, a UI mockup PNG,
/// a valid `.docx` report, a `.csv` reimbursement sheet, and a `.txt` address/meeting note.
pub fn generate_demo_items(stage_dir: &Path, basket_id: &str) -> Result<Vec<ShelfItem>, String> {
    fs::create_dir_all(stage_dir)
        .map_err(|e| format!("无法创建演示暂存目录: {}", e))?;
    let now_str = Local::now().format("%H:%M:%S").to_string();
    let mut items = Vec::with_capacity(5);

    // 1. Synthetic e-invoice JPEG with real injected APP1 Exif\0\0 GPS metadata marker
    let id1 = Uuid::new_v4().to_string();
    let name1 = "出差电子发票截图.jpg";
    let dir1 = stage_dir.join(&id1);
    fs::create_dir_all(&dir1).map_err(|e| e.to_string())?;
    let path1 = dir1.join(name1);
    let invoice_rgba = render_synthetic_invoice_graphic(920, 580);
    let jpeg_with_exif = encode_jpeg_with_demo_exif(&invoice_rgba)?;
    fs::write(&path1, &jpeg_with_exif).map_err(|e| e.to_string())?;
    let thumb1 = make_thumbnail_data_url(&DynamicImage::ImageRgba8(invoice_rgba));
    items.push(ShelfItem {
        id: id1,
        basket_id: basket_id.to_string(),
        kind: "image".to_string(),
        name: name1.to_string(),
        source_path: r"C:\Users\Alex\Downloads\发票收据\出差电子发票截图.jpg".to_string(),
        staged_path: path1.to_string_lossy().to_string(),
        size_bytes: jpeg_with_exif.len() as u64,
        added_at: now_str.clone(),
        preview_data_url: thumb1,
        text_preview: None,
        exif_stripped: false,
        dimensions: Some("920 × 580".to_string()),
    });

    // 2. Crisp UI redesign mockup PNG
    let id2 = Uuid::new_v4().to_string();
    let name2 = "产品UI改版设计稿.png";
    let dir2 = stage_dir.join(&id2);
    fs::create_dir_all(&dir2).map_err(|e| e.to_string())?;
    let path2 = dir2.join(name2);
    let ui_rgba = render_synthetic_ui_mockup_graphic(920, 620);
    ui_rgba
        .save_with_format(&path2, ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    let size2 = fs::metadata(&path2).map(|m| m.len()).unwrap_or(0);
    let thumb2 = make_thumbnail_data_url(&DynamicImage::ImageRgba8(ui_rgba));
    items.push(ShelfItem {
        id: id2,
        basket_id: basket_id.to_string(),
        kind: "image".to_string(),
        name: name2.to_string(),
        source_path: r"D:\Design\FigmaExports\2026Q4\产品UI改版设计稿.png".to_string(),
        staged_path: path2.to_string_lossy().to_string(),
        size_bytes: size2,
        added_at: now_str.clone(),
        preview_data_url: thumb2,
        text_preview: None,
        exif_stripped: false,
        dimensions: Some("920 × 620".to_string()),
    });

    // 3. Valid mini OOXML Word document (.docx)
    let id3 = Uuid::new_v4().to_string();
    let name3 = "Q4项目复盘汇报.docx";
    let dir3 = stage_dir.join(&id3);
    fs::create_dir_all(&dir3).map_err(|e| e.to_string())?;
    let path3 = dir3.join(name3);
    write_minimal_demo_docx(&path3, "Q4 产品增长与效率工具复盘汇报")?;
    let size3 = fs::metadata(&path3).map(|m| m.len()).unwrap_or(0);
    items.push(ShelfItem {
        id: id3,
        basket_id: basket_id.to_string(),
        kind: "document".to_string(),
        name: name3.to_string(),
        source_path: r"E:\WorkDocs\QuarterlyReview\Q4项目复盘汇报.docx".to_string(),
        staged_path: path3.to_string_lossy().to_string(),
        size_bytes: size3,
        added_at: now_str.clone(),
        preview_data_url: None,
        text_preview: Some("核心结论：跨文件夹素材流转效率提升 3.4 倍，客户交付零延误。".to_string()),
        exif_stripped: false,
        dimensions: None,
    });

    // 4. Reimbursement summary CSV
    let id4 = Uuid::new_v4().to_string();
    let name4 = "报销明细汇总表.csv";
    let dir4 = stage_dir.join(&id4);
    fs::create_dir_all(&dir4).map_err(|e| e.to_string())?;
    let path4 = dir4.join(name4);
    let csv_body = "\u{FEFF}日期,科目,行程/摘要,金额(元),票据状态\n2026-12-26,城际高铁,上海虹桥 -> 杭州东 G7305,73.00,已附电子票\n2026-12-27,住宿差旅,西溪商务酒店 1 晚,468.00,已附专票\n2026-12-28,市内交通,客户拜访网约车行程单,54.50,已附电子票\n合计,,共 3 笔报销单据,595.50,待财务审核\n";
    fs::write(&path4, csv_body.as_bytes()).map_err(|e| e.to_string())?;
    items.push(ShelfItem {
        id: id4,
        basket_id: basket_id.to_string(),
        kind: "document".to_string(),
        name: name4.to_string(),
        source_path: r"C:\Users\Alex\Desktop\财务报销\12月\报销明细汇总表.csv".to_string(),
        staged_path: path4.to_string_lossy().to_string(),
        size_bytes: csv_body.len() as u64,
        added_at: now_str.clone(),
        preview_data_url: None,
        text_preview: Some("共 3 笔差旅单据 · 合计 ¥595.50（高铁 + 酒店 + 市内交通）".to_string()),
        exif_stripped: false,
        dimensions: None,
    });

    // 5. Quick text snippet (.txt)
    let id5 = Uuid::new_v4().to_string();
    let name5 = "客户收件地址与会议链接.txt";
    let dir5 = stage_dir.join(&id5);
    fs::create_dir_all(&dir5).map_err(|e| e.to_string())?;
    let path5 = dir5.join(name5);
    let note_body = "【顺丰寄件地址】上海市徐汇区漕河泾开发区虹梅路 1801 号 A 座 12F（林经理 138-0013-8000）\n【今晚评审会议】https://meeting.tencent.com/dm/ShakeShelf2026 （会议号：842-619-305）";
    fs::write(&path5, note_body.as_bytes()).map_err(|e| e.to_string())?;
    items.push(ShelfItem {
        id: id5,
        basket_id: basket_id.to_string(),
        kind: "text".to_string(),
        name: name5.to_string(),
        source_path: "随手贴文本卡片".to_string(),
        staged_path: path5.to_string_lossy().to_string(),
        size_bytes: note_body.len() as u64,
        added_at: now_str,
        preview_data_url: None,
        text_preview: Some(note_body.chars().take(96).collect()),
        exif_stripped: false,
        dimensions: None,
    });

    Ok(items)
}

/// Encodes an `RgbaImage` as JPEG and injects a valid JPEG APP1 (`FF E1`) `Exif\0\0` GPS header
/// right after SOI (`FF D8`) so `contains_exif_or_privacy_metadata` & `strip_image_exif` exercise real APP1 stripping!
pub fn encode_jpeg_with_demo_exif(img: &RgbaImage) -> Result<Vec<u8>, String> {
    let rgb = DynamicImage::ImageRgba8(img.clone()).to_rgb8();
    let mut clean_jpg = Vec::with_capacity(64 * 1024);
    let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut clean_jpg, 90);
    enc.encode_image(&rgb).map_err(|e| e.to_string())?;

    if clean_jpg.len() < 4 || clean_jpg[0] != 0xFF || clean_jpg[1] != 0xD8 {
        return Ok(clean_jpg);
    }

    // Minimal syntactically valid APP1 Exif\0\0 TIFF header containing simulated GPS tag marker bytes
    let exif_payload: &[u8] = b"Exif\0\0II*\0\x08\0\0\0\x01\0\x25\x88\x04\0\x01\0\0\0\x1A\0\0\0\0\0\0\0GPS-LAT-31.2304-LON-121.4737";
    let seg_len = (exif_payload.len() + 2) as u16;

    let mut with_exif = Vec::with_capacity(clean_jpg.len() + exif_payload.len() + 4);
    with_exif.extend_from_slice(&[0xFF, 0xD8, 0xFF, 0xE1]);
    with_exif.extend_from_slice(&seg_len.to_be_bytes());
    with_exif.extend_from_slice(exif_payload);
    with_exif.extend_from_slice(&clean_jpg[2..]);
    Ok(with_exif)
}

fn write_minimal_demo_docx(path: &Path, heading: &str) -> Result<(), String> {
    let file = File::create(path).map_err(|e| e.to_string())?;
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    zip.start_file("[Content_Types].xml", opts)
        .map_err(|e| e.to_string())?;
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
</Types>"#,
    )
    .map_err(|e| e.to_string())?;

    zip.start_file("_rels/.rels", opts)
        .map_err(|e| e.to_string())?;
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>"#,
    )
    .map_err(|e| e.to_string())?;

    let doc_xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    <w:p><w:r><w:t>{}</w:t></w:r></w:p>
    <w:p><w:r><w:t>由 ShakeShelf（摇摇匣）跨文件夹一键归集生成。</w:t></w:r></w:p>
  </w:body>
</w:document>"#,
        heading
    );
    zip.start_file("word/document.xml", opts)
        .map_err(|e| e.to_string())?;
    zip.write_all(doc_xml.as_bytes())
        .map_err(|e| e.to_string())?;
    zip.finish().map_err(|e| e.to_string())?;
    Ok(())
}

fn render_synthetic_invoice_graphic(w: u32, h: u32) -> RgbaImage {
    let mut img = RgbaImage::from_pixel(w, h, Rgba([252, 250, 245, 255]));
    let red = Rgba([196, 56, 42, 255]);
    let ink = Rgba([32, 34, 38, 255]);
    let line_col = Rgba([218, 184, 174, 255]);

    // Outer invoice border & header band
    draw_rect_border(&mut img, 28, 24, w.saturating_sub(56), h.saturating_sub(48), red);
    fill_rect(&mut img, 28, 24, w.saturating_sub(56), 12, red);
    // Top official invoice title bars & red oval stamp on top-right
    let title_w = 340.min(w.saturating_sub(40));
    fill_rect(&mut img, (w / 2).saturating_sub(title_w / 2), 58, title_w, 22, red);
    let sub_w = 220.min(w.saturating_sub(60));
    fill_rect(&mut img, (w / 2).saturating_sub(sub_w / 2), 92, sub_w, 8, line_col);
    draw_circle_ring(&mut img, w.saturating_sub(150).max(60), 92, 46, 8, Rgba([216, 62, 48, 220]));

    // Table grid rows
    for row in 0..5u32 {
        let ry = 148 + row * 72;
        if ry >= h.saturating_sub(24) {
            break;
        }
        fill_rect(&mut img, 48, ry, w.saturating_sub(96), 2, line_col);
        if row < 4 {
            fill_rect(&mut img, 68, ry + 24, 220 + (row * 37) % 140, 16, ink);
            fill_rect(&mut img, w.saturating_sub(210), ry + 24, 120, 18, Rgba([28, 118, 86, 255]));
        }
    }
    // Bottom total banner
    fill_rect(&mut img, 48, h.saturating_sub(92), w.saturating_sub(96), 44, Rgba([246, 238, 232, 255]));
    fill_rect(&mut img, w.saturating_sub(240), h.saturating_sub(80), 160, 22, red);
    img
}

fn render_synthetic_ui_mockup_graphic(w: u32, h: u32) -> RgbaImage {
    let mut img = RgbaImage::from_pixel(w, h, Rgba([244, 242, 236, 255]));
    let obsidian = Rgba([24, 26, 30, 255]);
    let amber = Rgba([224, 90, 51, 255]);
    let emerald = Rgba([29, 122, 88, 255]);
    let white = Rgba([255, 255, 255, 255]);

    // Top app chrome bar
    fill_rect(&mut img, 36, 32, w.saturating_sub(72), 56, obsidian);
    fill_rect(&mut img, 60, 50, 180, 20, white);
    fill_rect(&mut img, w.saturating_sub(180), 46, 116, 28, amber);

    // Left hero card + Right 2x2 metric cards (editorial layout)
    fill_rect(&mut img, 36, 112, 410, h.saturating_sub(152), white);
    fill_rect(&mut img, 36, 112, 410, 10, amber);
    fill_rect(&mut img, 68, 154, 280, 28, obsidian);
    fill_rect(&mut img, 68, 206, 340, 180, Rgba([248, 244, 238, 255]));
    fill_rect(&mut img, 96, 250, 120, 96, amber);
    fill_rect(&mut img, 236, 280, 130, 66, emerald);
    fill_rect(&mut img, 68, 420, 220, 42, obsidian);

    for idx in 0..2u32 {
        let cy = 112 + idx * 244;
        fill_rect(&mut img, 472, cy, w.saturating_sub(508), 224, white);
        fill_rect(
            &mut img,
            504,
            cy + 34,
            150,
            20,
            if idx == 0 { emerald } else { obsidian },
        );
        fill_rect(&mut img, 504, cy + 78, w.saturating_sub(580), 96, Rgba([241, 239, 233, 255]));
    }
    img
}

fn fill_rect(img: &mut RgbaImage, x0: u32, y0: u32, w: u32, h: u32, color: Rgba<u8>) {
    let max_x = (x0 + w).min(img.width());
    let max_y = (y0 + h).min(img.height());
    for y in y0.min(img.height())..max_y {
        for x in x0.min(img.width())..max_x {
            img.put_pixel(x, y, color);
        }
    }
}

fn draw_rect_border(img: &mut RgbaImage, x0: u32, y0: u32, w: u32, h: u32, color: Rgba<u8>) {
    if w == 0 || h == 0 {
        return;
    }
    fill_rect(img, x0, y0, w, 2, color);
    fill_rect(img, x0, (y0 + h).saturating_sub(2), w, 2, color);
    fill_rect(img, x0, y0, 2, h, color);
    fill_rect(img, (x0 + w).saturating_sub(2), y0, 2, h, color);
}

fn draw_circle_ring(
    img: &mut RgbaImage,
    cx: u32,
    cy: u32,
    outer_r: u32,
    thickness: u32,
    color: Rgba<u8>,
) {
    let inner_r = outer_r.saturating_sub(thickness);
    let r_out2 = (outer_r as i64) * (outer_r as i64);
    let r_in2 = (inner_r as i64) * (inner_r as i64);
    let min_x = cx.saturating_sub(outer_r);
    let max_x = (cx + outer_r).min(img.width().saturating_sub(1));
    let min_y = cy.saturating_sub(outer_r);
    let max_y = (cy + outer_r).min(img.height().saturating_sub(1));

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let dx = x as i64 - cx as i64;
            let dy = y as i64 - cy as i64;
            let d2 = dx * dx + dy * dy;
            if d2 <= r_out2 && d2 >= r_in2 {
                img.put_pixel(x, y, color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zip::ZipArchive;

    #[test]
    fn detects_and_strips_real_jpeg_app1_exif_gps_metadata() {
        let tmp = std::env::temp_dir().join(format!("shakeshelf_exif_{}", Uuid::new_v4()));
        fs::create_dir_all(&tmp).unwrap();

        let src_img = render_synthetic_invoice_graphic(320, 200);
        let jpg_with_exif = encode_jpeg_with_demo_exif(&src_img).unwrap();
        assert!(
            contains_exif_or_privacy_metadata(&jpg_with_exif),
            "Injected APP1 Exif\\0\\0 GPS header must be detected"
        );

        let dirty_path = tmp.join("dirty.jpg");
        let clean_path = tmp.join("clean.jpg");
        fs::write(&dirty_path, &jpg_with_exif).unwrap();

        let (new_size, dims, had_meta, thumb) =
            strip_image_exif(&dirty_path, &clean_path).expect("EXIF strip should succeed");
        assert!(had_meta);
        assert!(new_size > 100);
        assert_eq!(dims, (320, 200));
        assert!(thumb.unwrap().starts_with("data:image/png;base64,"));

        let clean_bytes = fs::read(&clean_path).unwrap();
        assert!(
            !contains_exif_or_privacy_metadata(&clean_bytes),
            "Re-encoded JPEG must contain zero EXIF/GPS metadata segments"
        );

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn stitches_multiple_images_vertically_with_paper_frame() {
        let tmp = std::env::temp_dir().join(format!("shakeshelf_stitch_{}", Uuid::new_v4()));
        fs::create_dir_all(&tmp).unwrap();

        let p1 = tmp.join("a.png");
        let p2 = tmp.join("b.png");
        render_synthetic_invoice_graphic(400, 200).save(&p1).unwrap();
        render_synthetic_ui_mockup_graphic(800, 400).save(&p2).unwrap();

        let out = tmp.join("stitched.png");
        let (sz, cw, ch, thumb) =
            stitch_images_vertically(&[p1, p2], &out).expect("Stitch should succeed");

        assert!(sz > 500);
        // Max input width = 800 + 2*16px frame = 832; scaled heights = 400 + 400 + 12 gap + 32 pad = 844
        assert_eq!(cw, 832);
        assert_eq!(ch, 844);
        assert!(thumb.is_some());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn packs_files_into_zip_with_duplicate_basename_resolution() {
        let tmp = std::env::temp_dir().join(format!("shakeshelf_zip_{}", Uuid::new_v4()));
        fs::create_dir_all(&tmp).unwrap();

        let f1 = tmp.join("one.txt");
        let f2 = tmp.join("two.txt");
        fs::write(&f1, b"folder A").unwrap();
        fs::write(&f2, b"folder B").unwrap();

        let zip_out = tmp.join("bundle.zip");
        let zip_size = pack_to_zip(
            &[
                ("发票.txt".to_string(), f1),
                ("发票.txt".to_string(), f2),
            ],
            &zip_out,
        )
        .unwrap();
        assert!(zip_size > 50);

        let mut arch = ZipArchive::new(File::open(&zip_out).unwrap()).unwrap();
        assert_eq!(arch.len(), 2);
        assert!(arch.by_name("发票.txt").is_ok());
        assert!(arch.by_name("发票 (2).txt").is_ok());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn generates_five_demo_showcase_items_across_types() {
        let tmp = std::env::temp_dir().join(format!("shakeshelf_demo_{}", Uuid::new_v4()));
        let items = generate_demo_items(&tmp, "default").unwrap();
        assert_eq!(items.len(), 5);
        assert_eq!(items.iter().filter(|i| i.kind == "image").count(), 2);
        assert!(Path::new(&items[0].staged_path).exists());
        assert!(contains_exif_or_privacy_metadata(
            &fs::read(&items[0].staged_path).unwrap()
        ));
        let _ = fs::remove_dir_all(&tmp);
    }
}
