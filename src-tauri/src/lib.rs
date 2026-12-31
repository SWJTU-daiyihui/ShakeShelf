pub mod clipboard_win;
pub mod magic;
pub mod models;
pub mod shake;
pub mod updater;

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use chrono::Local;
use image::GenericImageView;
use tauri::{
    AppHandle, DragDropEvent, Emitter, LogicalSize, Manager, PhysicalPosition, Position, Size,
    State, WindowEvent,
};
use uuid::Uuid;

use crate::clipboard_win::{set_clipboard_files, set_clipboard_unicode_text};
use crate::magic::{
    classify_file_kind, deduplicate_name, generate_demo_items, make_thumbnail_data_url,
    pack_to_zip, stitch_images_vertically, strip_image_exif,
};
use crate::models::{
    ActionResult, ShakeSummonedPayload, ShelfBasket, ShelfConfig, ShelfItem, ShelfStateSnapshot,
};

struct ShelfInner {
    stage_root: PathBuf,
    active_basket_id: String,
    baskets: Vec<ShelfBasket>,
    items: Vec<ShelfItem>,
    config: ShelfConfig,
    is_docked_collapsed: bool,
    shake_trigger_count: u64,
}

impl ShelfInner {
    fn new() -> Self {
        let stage_root = std::env::temp_dir()
            .join("shakeshelf_stage")
            .join(Uuid::new_v4().to_string());
        let _ = fs::create_dir_all(&stage_root);

        let baskets = vec![
            ShelfBasket {
                id: "default".to_string(),
                name: "默认暂存舱".to_string(),
                accent: "#E05A33".to_string(),
                item_count: 0,
                total_bytes: 0,
            },
            ShelfBasket {
                id: "reimburse".to_string(),
                name: "报销与发票".to_string(),
                accent: "#1D7A58".to_string(),
                item_count: 0,
                total_bytes: 0,
            },
            ShelfBasket {
                id: "xiaohongshu".to_string(),
                name: "小红书素材".to_string(),
                accent: "#C87D28".to_string(),
                item_count: 0,
                total_bytes: 0,
            },
        ];

        Self {
            stage_root,
            active_basket_id: "default".to_string(),
            baskets,
            items: Vec::new(),
            config: ShelfConfig::default(),
            is_docked_collapsed: false,
            shake_trigger_count: 0,
        }
    }

    fn sync_basket_totals(&mut self) {
        for basket in &mut self.baskets {
            let mut count = 0usize;
            let mut bytes = 0u64;
            for item in &self.items {
                if item.basket_id == basket.id {
                    count += 1;
                    bytes = bytes.saturating_add(item.size_bytes);
                }
            }
            basket.item_count = count;
            basket.total_bytes = bytes;
        }
    }

    fn snapshot(&mut self) -> ShelfStateSnapshot {
        self.sync_basket_totals();
        let active_items: Vec<ShelfItem> = self
            .items
            .iter()
            .filter(|i| i.basket_id == self.active_basket_id)
            .cloned()
            .collect();

        ShelfStateSnapshot {
            active_basket_id: self.active_basket_id.clone(),
            baskets: self.baskets.clone(),
            items: active_items,
            config: self.config.clone(),
            is_docked_collapsed: self.is_docked_collapsed,
            shake_trigger_count: self.shake_trigger_count,
        }
    }

    fn resolve_target_indices(&self, item_ids: Option<&[String]>) -> Vec<usize> {
        match item_ids {
            Some(ids) if !ids.is_empty() => {
                let id_set: HashSet<&str> = ids.iter().map(String::as_str).collect();
                self.items
                    .iter()
                    .enumerate()
                    .filter(|(_, item)| id_set.contains(item.id.as_str()))
                    .map(|(idx, _)| idx)
                    .collect()
            }
            _ => self
                .items
                .iter()
                .enumerate()
                .filter(|(_, item)| item.basket_id == self.active_basket_id)
                .map(|(idx, _)| idx)
                .collect(),
        }
    }
}

#[derive(Clone)]
pub struct SharedShelfState(Arc<Mutex<ShelfInner>>);

impl Default for SharedShelfState {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(ShelfInner::new())))
    }
}

impl SharedShelfState {
    fn lock_inner(&self) -> Result<std::sync::MutexGuard<'_, ShelfInner>, String> {
        self.0
            .lock()
            .map_err(|_| "摇摇匣内部状态锁异常".to_string())
    }

    pub fn current_config(&self) -> Result<ShelfConfig, String> {
        Ok(self.lock_inner()?.config.clone())
    }

    pub fn record_shake_summon(
        &self,
        x: i32,
        y: i32,
    ) -> Result<(ShelfStateSnapshot, ShakeSummonedPayload), String> {
        let mut inner = self.lock_inner()?;
        inner.is_docked_collapsed = false;
        inner.shake_trigger_count = inner.shake_trigger_count.saturating_add(1);
        let count = inner.shake_trigger_count;
        let snap = inner.snapshot();
        Ok((snap, ShakeSummonedPayload { x, y, count }))
    }
}

fn sanitize_clean_filename(raw: &str, fallback: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                '_'
            } else {
                c
            }
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.').trim();
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.to_string()
    }
}

fn ingest_paths_internal(
    state: &SharedShelfState,
    raw_paths: &[String],
    basket_id: Option<String>,
) -> Result<ShelfStateSnapshot, String> {
    let (target_basket, stage_root, auto_strip_exif) = {
        let inner = state.lock_inner()?;
        let bid = basket_id
            .filter(|id| inner.baskets.iter().any(|b| &b.id == id))
            .unwrap_or_else(|| inner.active_basket_id.clone());
        (bid, inner.stage_root.clone(), inner.config.auto_strip_exif)
    };

    // Expand directories one level deep so dropping a folder collects its immediate files cleanly
    let mut expanded_files: Vec<PathBuf> = Vec::new();
    for raw in raw_paths {
        let p = PathBuf::from(raw.trim());
        if p.is_file() {
            expanded_files.push(p);
        } else if p.is_dir() {
            if let Ok(entries) = fs::read_dir(&p) {
                for entry in entries.flatten().take(40) {
                    let ep = entry.path();
                    if ep.is_file() {
                        expanded_files.push(ep);
                    }
                }
            }
        }
    }

    let mut staged_new_items: Vec<ShelfItem> = Vec::with_capacity(expanded_files.len());
    let now_str = Local::now().format("%H:%M:%S").to_string();

    for src_path in expanded_files {
        let item_id = Uuid::new_v4().to_string();
        let orig_name = src_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("未命名文件");
        let safe_name = sanitize_clean_filename(orig_name, "未命名文件");

        let item_dir = stage_root.join(&item_id);
        fs::create_dir_all(&item_dir)
            .map_err(|e| format!("无法创建暂存目录 `{}`: {}", item_dir.display(), e))?;
        let staged_path = item_dir.join(&safe_name);

        let kind = classify_file_kind(&src_path).to_string();
        let size_bytes: u64;
        let mut preview_data_url = None;
        let mut text_preview = None;
        let mut exif_stripped = false;
        let mut dimensions = None;

        if kind == "image" && auto_strip_exif {
            if let Ok((sz, (w, h), _had_meta, thumb)) = strip_image_exif(&src_path, &staged_path) {
                size_bytes = sz;
                dimensions = Some(format!("{} × {}", w, h));
                preview_data_url = thumb;
                exif_stripped = true;
            } else {
                fs::copy(&src_path, &staged_path)
                    .map_err(|e| format!("复制图片 `{}` 失败: {}", src_path.display(), e))?;
                size_bytes = fs::metadata(&staged_path).map(|m| m.len()).unwrap_or(0);
            }
        } else {
            fs::copy(&src_path, &staged_path)
                .map_err(|e| format!("复制文件 `{}` 失败: {}", src_path.display(), e))?;
            size_bytes = fs::metadata(&staged_path).map(|m| m.len()).unwrap_or(0);

            if kind == "image" {
                if let Ok(img) = image::open(&staged_path) {
                    let (w, h) = img.dimensions();
                    dimensions = Some(format!("{} × {}", w, h));
                    preview_data_url = make_thumbnail_data_url(&img);
                }
            } else if kind == "text"
                || safe_name.to_ascii_lowercase().ends_with(".csv")
            {
                if let Ok(bytes) = fs::read(&staged_path) {
                    let snippet: String = String::from_utf8_lossy(&bytes)
                        .trim_start_matches('\u{FEFF}')
                        .trim()
                        .chars()
                        .take(110)
                        .collect();
                    if !snippet.is_empty() {
                        text_preview = Some(snippet);
                    }
                }
            }
        }

        staged_new_items.push(ShelfItem {
            id: item_id,
            basket_id: target_basket.clone(),
            kind,
            name: safe_name,
            source_path: src_path.to_string_lossy().to_string(),
            staged_path: staged_path.to_string_lossy().to_string(),
            size_bytes,
            added_at: now_str.clone(),
            preview_data_url,
            text_preview,
            exif_stripped,
            dimensions,
        });
    }

    let mut inner = state.lock_inner()?;
    inner.items.extend(staged_new_items);
    Ok(inner.snapshot())
}

#[tauri::command]
fn get_shelf_state(state: State<'_, SharedShelfState>) -> Result<ShelfStateSnapshot, String> {
    let mut inner = state.lock_inner()?;
    Ok(inner.snapshot())
}

#[tauri::command]
fn create_basket(
    app: AppHandle,
    state: State<'_, SharedShelfState>,
    name: String,
    accent: Option<String>,
) -> Result<ShelfStateSnapshot, String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err("工作篮名称不能为空".to_string());
    }

    let snap = {
        let mut inner = state.lock_inner()?;
        let id = format!("basket-{}", Uuid::new_v4().simple());
        let chosen_accent = accent
            .map(|a| a.trim().to_string())
            .filter(|a| !a.is_empty())
            .unwrap_or_else(|| "#E05A33".to_string());

        inner.baskets.push(ShelfBasket {
            id: id.clone(),
            name: trimmed.chars().take(24).collect(),
            accent: chosen_accent,
            item_count: 0,
            total_bytes: 0,
        });
        inner.active_basket_id = id;
        inner.snapshot()
    };

    let _ = app.emit("shelf-updated", &snap);
    Ok(snap)
}

#[tauri::command]
fn switch_basket(
    app: AppHandle,
    state: State<'_, SharedShelfState>,
    basket_id: String,
) -> Result<ShelfStateSnapshot, String> {
    let snap = {
        let mut inner = state.lock_inner()?;
        if !inner.baskets.iter().any(|b| b.id == basket_id) {
            return Err(format!("未找到工作篮 `{}`", basket_id));
        }
        inner.active_basket_id = basket_id;
        inner.snapshot()
    };

    let _ = app.emit("shelf-updated", &snap);
    Ok(snap)
}

#[tauri::command]
fn clear_basket(
    app: AppHandle,
    state: State<'_, SharedShelfState>,
    basket_id: Option<String>,
) -> Result<ShelfStateSnapshot, String> {
    let snap = {
        let mut inner = state.lock_inner()?;
        let target_id = basket_id
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| inner.active_basket_id.clone());

        let stage_root = inner.stage_root.clone();
        let mut remaining = Vec::with_capacity(inner.items.len());
        for item in inner.items.drain(..) {
            if item.basket_id == target_id {
                if let Some(parent) = Path::new(&item.staged_path).parent() {
                    if parent.starts_with(&stage_root) && parent != stage_root {
                        let _ = fs::remove_dir_all(parent);
                    }
                }
            } else {
                remaining.push(item);
            }
        }
        inner.items = remaining;
        inner.snapshot()
    };

    let _ = app.emit("shelf-updated", &snap);
    Ok(snap)
}

#[tauri::command]
fn add_files(
    app: AppHandle,
    state: State<'_, SharedShelfState>,
    paths: Vec<String>,
    basket_id: Option<String>,
) -> Result<ShelfStateSnapshot, String> {
    let snap = ingest_paths_internal(state.inner(), &paths, basket_id)?;
    let _ = app.emit("shelf-updated", &snap);
    Ok(snap)
}

#[tauri::command]
fn add_text_snippet(
    app: AppHandle,
    state: State<'_, SharedShelfState>,
    text: String,
    title: Option<String>,
    basket_id: Option<String>,
) -> Result<ShelfStateSnapshot, String> {
    let trimmed_text = text.trim();
    if trimmed_text.is_empty() {
        return Err("随手贴内容不能为空".to_string());
    }

    let snap = {
        let mut inner = state.lock_inner()?;
        let target_basket = basket_id
            .filter(|id| inner.baskets.iter().any(|b| &b.id == id))
            .unwrap_or_else(|| inner.active_basket_id.clone());

        let item_id = Uuid::new_v4().to_string();
        let raw_title = title
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| {
                let first_line: String = trimmed_text
                    .lines()
                    .next()
                    .unwrap_or("随手贴便签")
                    .chars()
                    .take(18)
                    .collect();
                if first_line.trim().is_empty() {
                    "随手贴便签".to_string()
                } else {
                    first_line
                }
            });

        let mut safe_name = sanitize_clean_filename(&raw_title, "随手贴便签");
        if !safe_name.to_ascii_lowercase().ends_with(".txt") {
            safe_name.push_str(".txt");
        }

        let item_dir = inner.stage_root.join(&item_id);
        fs::create_dir_all(&item_dir).map_err(|e| e.to_string())?;
        let staged_path = item_dir.join(&safe_name);
        fs::write(&staged_path, trimmed_text.as_bytes()).map_err(|e| e.to_string())?;

        let preview: String = trimmed_text.chars().take(120).collect();
        inner.items.push(ShelfItem {
            id: item_id,
            basket_id: target_basket,
            kind: "text".to_string(),
            name: safe_name,
            source_path: "随手贴文本卡片".to_string(),
            staged_path: staged_path.to_string_lossy().to_string(),
            size_bytes: trimmed_text.len() as u64,
            added_at: Local::now().format("%H:%M:%S").to_string(),
            preview_data_url: None,
            text_preview: Some(preview),
            exif_stripped: false,
            dimensions: None,
        });

        inner.snapshot()
    };

    let _ = app.emit("shelf-updated", &snap);
    Ok(snap)
}

#[tauri::command]
fn remove_item(
    app: AppHandle,
    state: State<'_, SharedShelfState>,
    item_id: String,
) -> Result<ShelfStateSnapshot, String> {
    let snap = {
        let mut inner = state.lock_inner()?;
        let pos = inner
            .items
            .iter()
            .position(|i| i.id == item_id)
            .ok_or_else(|| format!("未找到暂存项 `{}`", item_id))?;

        let removed = inner.items.remove(pos);
        if let Some(parent) = Path::new(&removed.staged_path).parent() {
            if parent.starts_with(&inner.stage_root) && parent != inner.stage_root {
                let _ = fs::remove_dir_all(parent);
            }
        }
        inner.snapshot()
    };

    let _ = app.emit("shelf-updated", &snap);
    Ok(snap)
}

#[tauri::command]
fn copy_to_clipboard(
    state: State<'_, SharedShelfState>,
    item_ids: Option<Vec<String>>,
) -> Result<ActionResult, String> {
    let targets: Vec<ShelfItem> = {
        let inner = state.lock_inner()?;
        let idxs = inner.resolve_target_indices(item_ids.as_deref());
        idxs.into_iter().map(|i| inner.items[i].clone()).collect()
    };

    if targets.is_empty() {
        return Err("当前暂存舱没有可复制的内容，请先拖入文件或点击模拟收集".to_string());
    }

    // If copying a single quick text note card, copy Unicode text directly; otherwise write CF_HDROP multi-file clipboard!
    if targets.len() == 1
        && targets[0].kind == "text"
        && targets[0].source_path == "随手贴文本卡片"
    {
        let content = fs::read_to_string(&targets[0].staged_path)
            .unwrap_or_else(|_| targets[0].text_preview.clone().unwrap_or_default());
        set_clipboard_unicode_text(&content)?;
        return Ok(ActionResult {
            action: "copy_to_clipboard".to_string(),
            message: "已写入文本剪贴板，切到微信/文档直接 Ctrl+V 即可粘贴文字".to_string(),
            affected_count: 1,
            output_path: Some(targets[0].staged_path.clone()),
            new_item: None,
        });
    }

    let paths: Vec<PathBuf> = targets
        .iter()
        .map(|item| PathBuf::from(&item.staged_path))
        .collect();
    set_clipboard_files(&paths)?;

    Ok(ActionResult {
        action: "copy_to_clipboard".to_string(),
        message: format!(
            "已通过原生 CF_HDROP 将 {} 个文件塞入系统剪贴板！切到微信 / 钉钉 / 飞书直接 Ctrl+V 即可一次性发出",
            paths.len()
        ),
        affected_count: paths.len(),
        output_path: None,
        new_item: None,
    })
}

#[tauri::command]
fn export_items_to_folder(
    app: AppHandle,
    state: State<'_, SharedShelfState>,
    target_dir: String,
    item_ids: Option<Vec<String>>,
    move_files: bool,
) -> Result<ActionResult, String> {
    let dest_dir = resolve_target_folder(&target_dir)?;
    fs::create_dir_all(&dest_dir)
        .map_err(|e| format!("无法创建目标文件夹 `{}`: {}", dest_dir.display(), e))?;

    let targets: Vec<ShelfItem> = {
        let inner = state.lock_inner()?;
        let idxs = inner.resolve_target_indices(item_ids.as_deref());
        idxs.into_iter().map(|i| inner.items[i].clone()).collect()
    };

    if targets.is_empty() {
        return Err("没有可导出的暂存文件".to_string());
    }

    let mut used_names: HashSet<String> = HashSet::new();
    // Pre-seed existing filenames in target folder so we never clobber existing user files
    if let Ok(existing) = fs::read_dir(&dest_dir) {
        for entry in existing.flatten() {
            if let Some(n) = entry.file_name().to_str() {
                used_names.insert(n.to_lowercase());
            }
        }
    }

    let mut exported_ids = HashSet::new();
    for item in &targets {
        let src = Path::new(&item.staged_path);
        if !src.is_file() {
            continue;
        }
        let clean_name = deduplicate_name(&item.name, &mut used_names);
        let dst = dest_dir.join(clean_name);
        fs::copy(src, &dst)
            .map_err(|e| format!("归档文件 `{}` 失败: {}", item.name, e))?;
        exported_ids.insert(item.id.clone());
    }

    let count = exported_ids.len();
    if move_files && count > 0 {
        let snap = {
            let mut inner = state.lock_inner()?;
            let stage_root = inner.stage_root.clone();
            inner.items.retain(|item| {
                if exported_ids.contains(&item.id) {
                    if let Some(parent) = Path::new(&item.staged_path).parent() {
                        if parent.starts_with(&stage_root) && parent != stage_root {
                            let _ = fs::remove_dir_all(parent);
                        }
                    }
                    false
                } else {
                    true
                }
            });
            inner.snapshot()
        };
        let _ = app.emit("shelf-updated", &snap);
    }

    let verb = if move_files { "移动归档" } else { "批量导出" };
    Ok(ActionResult {
        action: "export_items_to_folder".to_string(),
        message: format!("已成功{} {} 个文件至 {}", verb, count, dest_dir.display()),
        affected_count: count,
        output_path: Some(dest_dir.to_string_lossy().to_string()),
        new_item: None,
    })
}

fn resolve_target_folder(raw: &str) -> Result<PathBuf, String> {
    let trimmed = raw.trim();
    if !trimmed.is_empty() {
        return Ok(PathBuf::from(trimmed));
    }
    if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
        let docs = PathBuf::from(home).join("Documents").join("ShakeShelf_归档");
        if fs::create_dir_all(&docs).is_ok() {
            return Ok(docs);
        }
    }
    Ok(std::env::temp_dir().join("ShakeShelf_归档"))
}

#[tauri::command]
fn pack_items_to_zip(
    app: AppHandle,
    state: State<'_, SharedShelfState>,
    zip_name: Option<String>,
    item_ids: Option<Vec<String>>,
) -> Result<ActionResult, String> {
    let (active_basket_id, stage_root, entries) = {
        let inner = state.lock_inner()?;
        let idxs = inner.resolve_target_indices(item_ids.as_deref());
        let list: Vec<(String, PathBuf)> = idxs
            .into_iter()
            .map(|i| {
                let it = &inner.items[i];
                (it.name.clone(), PathBuf::from(&it.staged_path))
            })
            .collect();
        (
            inner.active_basket_id.clone(),
            inner.stage_root.clone(),
            list,
        )
    };

    if entries.is_empty() {
        return Err("请先放入文件后再执行一键打包 ZIP".to_string());
    }

    let default_zip_title = format!(
        "摇摇匣归集_{}项_{}.zip",
        entries.len(),
        Local::now().format("%H%M%S")
    );
    let requested = zip_name
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(default_zip_title);
    let mut safe_zip = sanitize_clean_filename(&requested, "摇摇匣归集包.zip");
    if !safe_zip.to_ascii_lowercase().ends_with(".zip") {
        safe_zip.push_str(".zip");
    }

    let new_id = Uuid::new_v4().to_string();
    let item_dir = stage_root.join(&new_id);
    fs::create_dir_all(&item_dir).map_err(|e| e.to_string())?;
    let zip_path = item_dir.join(&safe_zip);

    let zip_bytes = pack_to_zip(&entries, &zip_path)?;
    let affected = entries.len();

    let new_item = ShelfItem {
        id: new_id,
        basket_id: active_basket_id,
        kind: "archive".to_string(),
        name: safe_zip.clone(),
        source_path: "舱内一键打包生成".to_string(),
        staged_path: zip_path.to_string_lossy().to_string(),
        size_bytes: zip_bytes,
        added_at: Local::now().format("%H:%M:%S").to_string(),
        preview_data_url: None,
        text_preview: Some(format!("内含 {} 个归集文件 · 干净无冗余目录层级", affected)),
        exif_stripped: false,
        dimensions: None,
    };

    let snap = {
        let mut inner = state.lock_inner()?;
        inner.items.insert(0, new_item.clone());
        inner.snapshot()
    };
    let _ = app.emit("shelf-updated", &snap);

    Ok(ActionResult {
        action: "pack_items_to_zip".to_string(),
        message: format!("已将 {} 个文件打包为 `{}` 并放入舱顶", affected, safe_zip),
        affected_count: affected,
        output_path: Some(zip_path.to_string_lossy().to_string()),
        new_item: Some(new_item),
    })
}

#[tauri::command]
fn strip_exif_privacy(
    app: AppHandle,
    state: State<'_, SharedShelfState>,
    item_ids: Option<Vec<String>>,
) -> Result<ActionResult, String> {
    let image_targets: Vec<(String, PathBuf)> = {
        let inner = state.lock_inner()?;
        let idxs = inner.resolve_target_indices(item_ids.as_deref());
        idxs.into_iter()
            .filter_map(|i| {
                let it = &inner.items[i];
                if it.kind == "image" {
                    Some((it.id.clone(), PathBuf::from(&it.staged_path)))
                } else {
                    None
                }
            })
            .collect()
    };

    if image_targets.is_empty() {
        return Err("当前暂存舱或所选项中没有图片可进行 GPS/EXIF 隐私抹除".to_string());
    }

    let mut updates = Vec::with_capacity(image_targets.len());
    let mut gps_detected_count = 0usize;

    for (id, path) in &image_targets {
        let (new_sz, (w, h), had_meta, thumb) = strip_image_exif(path, path)?;
        if had_meta {
            gps_detected_count += 1;
        }
        updates.push((
            id.clone(),
            new_sz,
            format!("{} × {}", w, h),
            thumb,
        ));
    }

    let affected = updates.len();
    let snap = {
        let mut inner = state.lock_inner()?;
        for (id, sz, dims, thumb) in updates {
            if let Some(item) = inner.items.iter_mut().find(|it| it.id == id) {
                item.size_bytes = sz;
                item.dimensions = Some(dims);
                if thumb.is_some() {
                    item.preview_data_url = thumb;
                }
                item.exif_stripped = true;
            }
        }
        inner.snapshot()
    };
    let _ = app.emit("shelf-updated", &snap);

    let detail = if gps_detected_count > 0 {
        format!(
            "已彻底抹除 {} 张图片的元数据（其中 {} 张检出并清除真实 EXIF/GPS 定位轨迹）",
            affected, gps_detected_count
        )
    } else {
        format!("已对 {} 张图片执行纯净像素级重编码，确保零 GPS/相机隐私残留", affected)
    };

    Ok(ActionResult {
        action: "strip_exif_privacy".to_string(),
        message: detail,
        affected_count: affected,
        output_path: None,
        new_item: None,
    })
}

#[tauri::command]
fn stitch_images_long(
    app: AppHandle,
    state: State<'_, SharedShelfState>,
    item_ids: Option<Vec<String>>,
) -> Result<ActionResult, String> {
    let (active_basket_id, stage_root, img_paths) = {
        let inner = state.lock_inner()?;
        let idxs = inner.resolve_target_indices(item_ids.as_deref());
        let paths: Vec<PathBuf> = idxs
            .into_iter()
            .filter_map(|i| {
                let it = &inner.items[i];
                if it.kind == "image" {
                    Some(PathBuf::from(&it.staged_path))
                } else {
                    None
                }
            })
            .collect();
        (
            inner.active_basket_id.clone(),
            inner.stage_root.clone(),
            paths,
        )
    };

    if img_paths.len() < 2 {
        return Err("请至少选择或放入 2 张图片后再点击「多图拼长图」".to_string());
    }

    let count = img_paths.len();
    let new_id = Uuid::new_v4().to_string();
    let item_dir = stage_root.join(&new_id);
    fs::create_dir_all(&item_dir).map_err(|e| e.to_string())?;
    let out_name = format!(
        "拼接长图_{}张_{}.png",
        count,
        Local::now().format("%H%M%S")
    );
    let out_path = item_dir.join(&out_name);

    let (size_bytes, cw, ch, thumb) = stitch_images_vertically(&img_paths, &out_path)?;

    let new_item = ShelfItem {
        id: new_id,
        basket_id: active_basket_id,
        kind: "image".to_string(),
        name: out_name.clone(),
        source_path: "舱内多图无缝拼接".to_string(),
        staged_path: out_path.to_string_lossy().to_string(),
        size_bytes,
        added_at: Local::now().format("%H:%M:%S").to_string(),
        preview_data_url: thumb,
        text_preview: None,
        exif_stripped: true,
        dimensions: Some(format!("{} × {}", cw, ch)),
    };

    let snap = {
        let mut inner = state.lock_inner()?;
        inner.items.insert(0, new_item.clone());
        inner.snapshot()
    };
    let _ = app.emit("shelf-updated", &snap);

    Ok(ActionResult {
        action: "stitch_images_long".to_string(),
        message: format!(
            "已将 {} 张图片无缝拼接为高清长图 `{}` ({}×{})，且默认零 EXIF 隐私",
            count, out_name, cw, ch
        ),
        affected_count: count,
        output_path: Some(out_path.to_string_lossy().to_string()),
        new_item: Some(new_item),
    })
}

#[tauri::command]
fn update_config(
    app: AppHandle,
    state: State<'_, SharedShelfState>,
    config: ShelfConfig,
) -> Result<ShelfStateSnapshot, String> {
    let always_on_top = config.always_on_top;
    let snap = {
        let mut inner = state.lock_inner()?;
        inner.config = config;
        inner.snapshot()
    };

    if let Some(win) = app.get_webview_window("main") {
        let _ = win.set_always_on_top(always_on_top);
    }
    let _ = app.emit("shelf-updated", &snap);
    Ok(snap)
}

/// Computes physical `(x, y)` coordinates when collapsing to a `220×64` screen-edge pill
/// or expanding back to the `440×640` shelf clamped cleanly inside monitor bounds.
pub fn compute_dock_window_position(
    collapsed: bool,
    edge_dock_side: &str,
    mon_x: i32,
    mon_y: i32,
    mon_w: u32,
    mon_h: u32,
    scale_factor: f64,
    cur_x: i32,
    cur_y: i32,
) -> (i32, i32) {
    let scale = if scale_factor.is_finite() && scale_factor > 0.25 {
        scale_factor
    } else {
        1.0
    };
    let mw = (mon_w as i32).max(480);
    let mh = (mon_h as i32).max(480);

    if collapsed {
        let pill_w = (220.0 * scale).round() as i32;
        let pill_h = (64.0 * scale).round() as i32;
        let margin_y = (24.0 * scale).round() as i32;
        let target_x = if edge_dock_side.trim().eq_ignore_ascii_case("left") {
            mon_x
        } else {
            (mon_x + mw - pill_w).max(mon_x)
        };
        let min_y = mon_y + margin_y;
        let max_y = (mon_y + mh - pill_h - margin_y * 2).max(min_y);
        (target_x, cur_y.clamp(min_y, max_y))
    } else {
        let full_w = (440.0 * scale).round() as i32;
        let full_h = (640.0 * scale).round() as i32;
        let margin = (16.0 * scale).round() as i32;
        let min_x = mon_x + margin;
        let max_x = (mon_x + mw - full_w - margin).max(min_x);
        let min_y = mon_y + margin;
        let max_y = (mon_y + mh - full_h - margin).max(min_y);
        (cur_x.clamp(min_x, max_x), cur_y.clamp(min_y, max_y))
    }
}

#[tauri::command]
fn set_dock_collapsed(
    app: AppHandle,
    state: State<'_, SharedShelfState>,
    collapsed: bool,
) -> Result<ShelfStateSnapshot, String> {
    let (snap, edge_dock_side) = {
        let mut inner = state.lock_inner()?;
        inner.is_docked_collapsed = collapsed;
        let side = inner.config.edge_dock_side.clone();
        (inner.snapshot(), side)
    };

    if let Some(win) = app.get_webview_window("main") {
        // Capture current outer position BEFORE resizing so clamping uses the pre-resize anchor
        let pre_pos = win.outer_position().ok();
        let monitor = win
            .current_monitor()
            .ok()
            .flatten()
            .or_else(|| win.primary_monitor().ok().flatten());

        if collapsed {
            let _ = win.set_min_size(Some(Size::Logical(LogicalSize::new(180.0, 56.0))));
            let _ = win.set_size(Size::Logical(LogicalSize::new(220.0, 64.0)));
        } else {
            let _ = win.set_min_size(Some(Size::Logical(LogicalSize::new(360.0, 480.0))));
            let _ = win.set_size(Size::Logical(LogicalSize::new(440.0, 640.0)));
        }

        if let Some(mon) = monitor {
            let m_pos = mon.position();
            let m_sz = mon.size();
            let scale = mon.scale_factor();
            let fallback_x = m_pos.x + (m_sz.width as i32) / 3;
            let fallback_y = m_pos.y + (m_sz.height as i32) / 4;
            let cur_x = pre_pos.map(|p| p.x).unwrap_or(fallback_x);
            let cur_y = pre_pos.map(|p| p.y).unwrap_or(fallback_y);

            let (tx, ty) = compute_dock_window_position(
                collapsed,
                &edge_dock_side,
                m_pos.x,
                m_pos.y,
                m_sz.width,
                m_sz.height,
                scale,
                cur_x,
                cur_y,
            );
            let _ = win.set_position(Position::Physical(PhysicalPosition::new(tx, ty)));
        }

        if !collapsed {
            let _ = win.set_focus();
        }
    }

    let _ = app.emit("shelf-updated", &snap);
    Ok(snap)
}

#[tauri::command]
fn run_demo_showcase(
    app: AppHandle,
    state: State<'_, SharedShelfState>,
) -> Result<ShelfStateSnapshot, String> {
    let (active_basket_id, stage_root) = {
        let inner = state.lock_inner()?;
        (inner.active_basket_id.clone(), inner.stage_root.clone())
    };

    let demo_items = generate_demo_items(&stage_root, &active_basket_id)?;

    let (snap, summon_payload) = {
        let mut inner = state.lock_inner()?;
        // Clear previous items in active basket so repeated demo clicks stay crisp and clean
        inner.items.retain(|it| it.basket_id != active_basket_id);
        inner.items.extend(demo_items);
        inner.is_docked_collapsed = false;
        inner.shake_trigger_count = inner.shake_trigger_count.saturating_add(1);
        let count = inner.shake_trigger_count;
        (inner.snapshot(), ShakeSummonedPayload { x: 640, y: 360, count })
    };

    let _ = app.emit("shake-summoned", &summon_payload);
    let _ = app.emit("shelf-updated", &snap);
    Ok(snap)
}

#[tauri::command]
fn get_app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    updater::open_validated_external_url(&url)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let shared_state = SharedShelfState::default();
    let poller_state = shared_state.clone();

    tauri::Builder::default()
        .manage(shared_state)
        .setup(move |app| {
            shake::spawn_windows_shake_poller(app.handle().clone(), poller_state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_shelf_state,
            create_basket,
            switch_basket,
            clear_basket,
            add_files,
            add_text_snippet,
            remove_item,
            copy_to_clipboard,
            export_items_to_folder,
            pack_items_to_zip,
            strip_exif_privacy,
            stitch_images_long,
            update_config,
            set_dock_collapsed,
            run_demo_showcase,
            get_app_version,
            open_external_url,
        ])
        .on_window_event(|window, event| {
            if let WindowEvent::DragDrop(drag_ev) = event {
                let app = window.app_handle();
                match drag_ev {
                    DragDropEvent::Enter { .. } => {
                        let _ = app.emit("drag-hover", true);
                    }
                    DragDropEvent::Leave => {
                        let _ = app.emit("drag-hover", false);
                    }
                    DragDropEvent::Drop { paths, .. } => {
                        let _ = app.emit("drag-hover", false);
                        let raw_paths: Vec<String> = paths
                            .iter()
                            .map(|p| p.to_string_lossy().to_string())
                            .collect();
                        if !raw_paths.is_empty() {
                            let state = app.state::<SharedShelfState>();
                            if let Ok(snap) = ingest_paths_internal(state.inner(), &raw_paths, None)
                            {
                                let _ = app.emit("shelf-updated", &snap);
                            }
                        }
                    }
                    _ => {}
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running ShakeShelf Tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initializes_three_default_baskets_and_isolates_switched_basket_items() {
        let state = SharedShelfState::default();
        {
            let mut inner = state.lock_inner().unwrap();
            let snap = inner.snapshot();
            assert_eq!(snap.active_basket_id, "default");
            assert_eq!(snap.baskets.len(), 3);
            assert_eq!(snap.baskets[0].name, "默认暂存舱");
            assert_eq!(snap.baskets[1].name, "报销与发票");
            assert_eq!(snap.baskets[2].name, "小红书素材");
        }

        // Populate demo items in default basket, then switch to reimburse basket
        let stage_root = state.lock_inner().unwrap().stage_root.clone();
        let demo = generate_demo_items(&stage_root, "default").unwrap();
        {
            let mut inner = state.lock_inner().unwrap();
            inner.items.extend(demo);
            let snap_default = inner.snapshot();
            assert_eq!(snap_default.items.len(), 5);
            assert_eq!(snap_default.baskets[0].item_count, 5);
            assert_eq!(snap_default.baskets[1].item_count, 0);

            inner.active_basket_id = "reimburse".to_string();
            let snap_reimburse = inner.snapshot();
            assert_eq!(snap_reimburse.items.len(), 0);
            assert_eq!(snap_reimburse.baskets[0].item_count, 5);
        }
        let _ = fs::remove_dir_all(&stage_root);
    }

    #[test]
    fn dock_collapse_positions_flush_at_edge_and_clamps_on_expand() {
        // 1920x1080 primary monitor at (0, 0), 1.0x scale
        let (rx, ry) =
            compute_dock_window_position(true, "right", 0, 0, 1920, 1080, 1.0, 1100, 320);
        assert_eq!(rx, 1920 - 220);
        assert_eq!(ry, 320);

        // Expanding from right-docked x=1700 must clamp left so 440px window + 16px margin stays inside 1920px!
        let (ex, ey) =
            compute_dock_window_position(false, "right", 0, 0, 1920, 1080, 1.0, rx, ry);
        assert_eq!(ex, 1920 - 440 - 16);
        assert_eq!(ey, 320);

        // Left-edge dock on a secondary monitor at (-1920, 0)
        let (lx, ly) =
            compute_dock_window_position(true, "left", -1920, 0, 1920, 1080, 1.0, -900, 5);
        assert_eq!(lx, -1920);
        assert_eq!(ly, 24);
    }
}

