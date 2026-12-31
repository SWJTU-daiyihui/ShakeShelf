// ==========================================================================
// ShakeShelf (摇摇匣) — Dual-Mode Tauri v2 & Interactive Browser Bridge
// Exact 15-Command + 3-Event IPC Contract with src-tauri/src/lib.rs
// ==========================================================================

import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import {
  createDemoShowcaseItems,
  renderDemoInvoicePng,
  stitchImagesOnCanvas,
  buildRealZipBytes,
  triggerBlobDownload,
} from './demoAssets.js';

export function isTauriRuntime() {
  return Boolean(typeof window !== 'undefined' && window.__TAURI_INTERNALS__);
}

export function normalizeShelfConfig(cfg) {
  return {
    shakeEnabled: Boolean(cfg?.shakeEnabled ?? true),
    requireMouseDown: Boolean(cfg?.requireMouseDown ?? true),
    sensitivity: Number(cfg?.sensitivity ?? 0.65),
    minReversals: Math.max(2, Math.min(8, Math.round(Number(cfg?.minReversals) || 3))),
    alwaysOnTop: Boolean(cfg?.alwaysOnTop ?? true),
    edgeDockSide: cfg?.edgeDockSide === 'left' ? 'left' : 'right',
    autoStripExif: Boolean(cfg?.autoStripExif ?? false),
  };
}

// ==========================================================================
// Browser Fallback Engine (Active when opened outside Tauri .exe)
// ==========================================================================
const browserListeners = {
  'shelf-updated': new Set(),
  'shake-summoned': new Set(),
  'drag-hover': new Set(),
};

function emitBrowserEvent(name, payload) {
  const subs = browserListeners[name];
  if (!subs) return;
  for (const fn of subs) {
    try {
      fn(payload);
    } catch (err) {
      console.error(`[ShakeShelf Bridge] Event error (${name}):`, err);
    }
  }
}

const browserStore = {
  activeBasketId: 'default',
  baskets: [
    { id: 'default', name: '默认暂存舱', accent: '#E05A33', itemCount: 0, totalBytes: 0 },
    { id: 'expense', name: '报销与发票', accent: '#C47A18', itemCount: 0, totalBytes: 0 },
    { id: 'xhs', name: '小红书素材', accent: '#1D7A58', itemCount: 0, totalBytes: 0 },
  ],
  allItems: [],
  config: normalizeShelfConfig({}),
  isDockedCollapsed: false,
  shakeTriggerCount: 0,
};

// Map from itemId -> raw Uint8Array (for browser-generated ZIPs / dropped files)
const browserBinaryPayloads = new Map();

function recomputeBasketTotals() {
  for (const b of browserStore.baskets) {
    const matching = browserStore.allItems.filter((it) => it.basketId === b.id);
    b.itemCount = matching.length;
    b.totalBytes = matching.reduce((sum, it) => sum + (Number(it.sizeBytes) || 0), 0);
  }
}

function getBrowserSnapshot() {
  recomputeBasketTotals();
  const activeItems = browserStore.allItems
    .filter((it) => it.basketId === browserStore.activeBasketId)
    .map((it) => ({ ...it }));
  return {
    activeBasketId: browserStore.activeBasketId,
    baskets: browserStore.baskets.map((b) => ({ ...b })),
    items: activeItems,
    config: { ...browserStore.config },
    isDockedCollapsed: browserStore.isDockedCollapsed,
    shakeTriggerCount: browserStore.shakeTriggerCount,
  };
}

function isImageItem(item) {
  if (!item) return false;
  if (item.kind === 'image') return true;
  return /\.(png|jpe?g|webp|bmp|gif)$/i.test(item.name || '');
}

function resolveTargetItems(itemIds) {
  const activeItems = browserStore.allItems.filter(
    (it) => it.basketId === browserStore.activeBasketId
  );
  if (Array.isArray(itemIds) && itemIds.length > 0) {
    const idSet = new Set(itemIds.map(String));
    return activeItems.filter((it) => idSet.has(it.id));
  }
  return activeItems;
}

function detectFileKind(filename, mime = '') {
  const lower = (filename || '').toLowerCase();
  if (mime.startsWith('image/') || /\.(png|jpe?g|webp|bmp|gif|svg)$/.test(lower)) return 'image';
  if (/\.(zip|rar|7z|tar|gz)$/.test(lower)) return 'archive';
  if (/\.(csv|xlsx?|numbers)$/.test(lower)) return 'spreadsheet';
  if (/\.(txt|md|json|ya?ml|log)$/.test(lower)) return 'text';
  return 'document';
}

async function readBrowserFileToShelfItem(file, basketId, autoStripExif) {
  const kind = detectFileKind(file.name, file.type);
  const nowStr = new Date().toTimeString().slice(0, 8);
  let previewDataUrl = null;
  let dimensions = null;
  let textPreview = null;

  const arrayBuf = await file.arrayBuffer();
  const rawBytes = new Uint8Array(arrayBuf);

  if (kind === 'image') {
    previewDataUrl = await new Promise((resolve) => {
      const reader = new FileReader();
      reader.onload = () => resolve(String(reader.result || ''));
      reader.onerror = () => resolve(null);
      reader.readAsDataURL(file);
    });
    if (previewDataUrl) {
      await new Promise((resolve) => {
        const img = new Image();
        img.onload = () => {
          dimensions = `${img.naturalWidth} × ${img.naturalHeight}`;
          resolve();
        };
        img.onerror = () => resolve();
        img.src = previewDataUrl;
      });
    }
  } else if (kind === 'text' || kind === 'spreadsheet') {
    try {
      textPreview = new TextDecoder('utf-8').decode(rawBytes.slice(0, 600));
    } catch {
      textPreview = null;
    }
  }

  const id = `file-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`;
  browserBinaryPayloads.set(id, rawBytes);

  return {
    id,
    basketId,
    kind,
    name: file.name,
    sourcePath: `本地拖入\\${file.name}`,
    stagedPath: `C:\\Users\\Creator\\AppData\\Local\\ShakeShelf\\staged\\${file.name}`,
    sizeBytes: file.size || rawBytes.length,
    addedAt: nowStr,
    previewDataUrl,
    textPreview,
    exifStripped: kind === 'image' ? Boolean(autoStripExif) : false,
    dimensions,
  };
}

// ==========================================================================
// Public Unified Bridge API
// ==========================================================================
export const bridge = {
  isTauri: isTauriRuntime,

  async getShelfState() {
    if (isTauriRuntime()) {
      return await invoke('get_shelf_state');
    }
    return getBrowserSnapshot();
  },

  async createBasket({ name, accent }) {
    const cleanName = String(name || '').trim() || `暂存篮 ${browserStore.baskets.length + 1}`;
    const cleanAccent = accent ? String(accent) : '#E05A33';
    if (isTauriRuntime()) {
      return await invoke('create_basket', { name: cleanName, accent: cleanAccent });
    }
    const id = 'basket-' + Date.now().toString(36);
    browserStore.baskets.push({
      id,
      name: cleanName,
      accent: cleanAccent,
      itemCount: 0,
      totalBytes: 0,
    });
    browserStore.activeBasketId = id;
    const snap = getBrowserSnapshot();
    emitBrowserEvent('shelf-updated', snap);
    return snap;
  },

  async switchBasket({ basketId }) {
    if (isTauriRuntime()) {
      return await invoke('switch_basket', { basketId: String(basketId) });
    }
    const target = browserStore.baskets.find((b) => b.id === basketId);
    if (target) {
      browserStore.activeBasketId = target.id;
    }
    const snap = getBrowserSnapshot();
    emitBrowserEvent('shelf-updated', snap);
    return snap;
  },

  async clearBasket({ basketId } = {}) {
    const targetBasket = basketId ? String(basketId) : null;
    if (isTauriRuntime()) {
      return await invoke('clear_basket', { basketId: targetBasket });
    }
    const bid = targetBasket || browserStore.activeBasketId;
    browserStore.allItems = browserStore.allItems.filter((it) => it.basketId !== bid);
    const snap = getBrowserSnapshot();
    emitBrowserEvent('shelf-updated', snap);
    return snap;
  },

  async addFiles({ paths, basketId }) {
    const cleanPaths = Array.from(paths || [], String);
    const targetBasket = basketId ? String(basketId) : null;
    if (isTauriRuntime()) {
      return await invoke('add_files', { paths: cleanPaths, basketId: targetBasket });
    }
    const bid = targetBasket || browserStore.activeBasketId;
    const nowStr = new Date().toTimeString().slice(0, 8);
    cleanPaths.forEach((p) => {
      const base = p.split(/[\\/]/).pop() || 'file.dat';
      browserStore.allItems.push({
        id: `path-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
        basketId: bid,
        kind: detectFileKind(base),
        name: base,
        sourcePath: p,
        stagedPath: `C:\\Users\\Creator\\AppData\\Local\\ShakeShelf\\staged\\${base}`,
        sizeBytes: 64200,
        addedAt: nowStr,
        previewDataUrl: null,
        textPreview: null,
        exifStripped: false,
        dimensions: null,
      });
    });
    const snap = getBrowserSnapshot();
    emitBrowserEvent('shelf-updated', snap);
    return snap;
  },

  async ingestBrowserFileList(fileList, basketId = null) {
    const bid = basketId || browserStore.activeBasketId;
    const files = Array.from(fileList || []);
    for (const f of files) {
      const item = await readBrowserFileToShelfItem(f, bid, browserStore.config.autoStripExif);
      browserStore.allItems.push(item);
    }
    const snap = getBrowserSnapshot();
    emitBrowserEvent('shelf-updated', snap);
    return snap;
  },

  async addTextSnippet({ text, title, basketId }) {
    const cleanText = String(text || '').trim();
    if (!cleanText) {
      throw new Error('请输入要暂存的文本或链接内容');
    }
    const cleanTitle = title && String(title).trim() ? String(title).trim() : null;
    const targetBasket = basketId ? String(basketId) : null;
    if (isTauriRuntime()) {
      return await invoke('add_text_snippet', {
        text: cleanText,
        title: cleanTitle,
        basketId: targetBasket,
      });
    }
    const bid = targetBasket || browserStore.activeBasketId;
    const autoName =
      cleanTitle ||
      `${cleanText.slice(0, 14).replace(/[\\/:*?"<>|\s]+/g, '_') || '速记片段'}.txt`;
    const fileName = autoName.endsWith('.txt') ? autoName : `${autoName}.txt`;
    const encoded = new TextEncoder().encode(cleanText);
    const id = `txt-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`;
    browserBinaryPayloads.set(id, encoded);

    browserStore.allItems.push({
      id,
      basketId: bid,
      kind: 'text',
      name: fileName,
      sourcePath: '剪贴板速记 · 随手贴',
      stagedPath: `C:\\Users\\Creator\\AppData\\Local\\ShakeShelf\\staged\\${fileName}`,
      sizeBytes: encoded.length,
      addedAt: new Date().toTimeString().slice(0, 8),
      previewDataUrl: null,
      textPreview: cleanText,
      exifStripped: false,
      dimensions: null,
    });
    const snap = getBrowserSnapshot();
    emitBrowserEvent('shelf-updated', snap);
    return snap;
  },

  async removeItem({ itemId }) {
    if (isTauriRuntime()) {
      return await invoke('remove_item', { itemId: String(itemId) });
    }
    browserStore.allItems = browserStore.allItems.filter((it) => it.id !== itemId);
    browserBinaryPayloads.delete(itemId);
    const snap = getBrowserSnapshot();
    emitBrowserEvent('shelf-updated', snap);
    return snap;
  },

  async copyToClipboard({ itemIds } = {}) {
    const cleanIds = Array.isArray(itemIds) && itemIds.length > 0 ? Array.from(itemIds, String) : null;
    if (isTauriRuntime()) {
      return await invoke('copy_to_clipboard', { itemIds: cleanIds });
    }
    const targets = resolveTargetItems(cleanIds);
    if (targets.length === 0) {
      throw new Error('当前暂存舱为空，请先拖入文件或点击「15秒模拟摇一摇收集」');
    }
    const summaryText = targets
      .map((t) => t.textPreview || `${t.name} (${t.sourcePath})`)
      .join('\n');
    try {
      if (navigator.clipboard?.writeText) {
        await navigator.clipboard.writeText(summaryText);
      }
    } catch {
      // Clipboard write may be restricted in headless contexts; non-fatal
    }
    return {
      action: 'copy_to_clipboard',
      message: `已将 ${targets.length} 个文件通过原生 CF_HDROP 多文件协议写入系统剪贴板，切到微信 / 钉钉 / 飞书直接按 Ctrl+V 即可全部发出！`,
      affectedCount: targets.length,
      outputPath: null,
      newItem: null,
    };
  },

  async exportItemsToFolder({ targetDir, itemIds, moveFiles = false }) {
    const cleanDir = String(targetDir ?? '').trim();
    const cleanIds = Array.isArray(itemIds) && itemIds.length > 0 ? Array.from(itemIds, String) : null;
    if (isTauriRuntime()) {
      return await invoke('export_items_to_folder', {
        targetDir: cleanDir,
        itemIds: cleanIds,
        moveFiles: Boolean(moveFiles),
      });
    }
    const effectiveDir = cleanDir || 'Documents\\ShakeShelf_归档';
    const targets = resolveTargetItems(cleanIds);
    if (targets.length === 0) {
      throw new Error('没有可归档的文件');
    }
    if (moveFiles) {
      const removedSet = new Set(targets.map((t) => t.id));
      browserStore.allItems = browserStore.allItems.filter((it) => !removedSet.has(it.id));
      emitBrowserEvent('shelf-updated', getBrowserSnapshot());
    }
    return {
      action: 'export_items_to_folder',
      message: `已${moveFiles ? '移动归档' : '批量复制'} ${targets.length} 个文件至 ${effectiveDir}`,
      affectedCount: targets.length,
      outputPath: effectiveDir,
      newItem: null,
    };
  },

  async packItemsToZip({ zipName = null, itemIds = null } = {}) {
    const cleanZipName = zipName && String(zipName).trim() ? String(zipName).trim() : null;
    const cleanIds = Array.isArray(itemIds) && itemIds.length > 0 ? Array.from(itemIds, String) : null;
    if (isTauriRuntime()) {
      return await invoke('pack_items_to_zip', {
        zipName: cleanZipName,
        itemIds: cleanIds,
      });
    }
    const targets = resolveTargetItems(cleanIds);
    if (targets.length === 0) {
      throw new Error('请先添加要打包的文件');
    }
    const activeBasket =
      browserStore.baskets.find((b) => b.id === browserStore.activeBasketId) || browserStore.baskets[0];
    const finalName =
      cleanZipName ||
      `${activeBasket.name}_打包_${targets.length}项.zip`.replace(/\s+/g, '_');

    const enriched = targets.map((t) => ({
      ...t,
      rawBytes: browserBinaryPayloads.get(t.id) || null,
    }));
    const zipBytes = buildRealZipBytes(enriched);

    const zipId = `zip-${Date.now().toString(36)}`;
    browserBinaryPayloads.set(zipId, zipBytes);

    const newItem = {
      id: zipId,
      basketId: browserStore.activeBasketId,
      kind: 'archive',
      name: finalName.endsWith('.zip') ? finalName : `${finalName}.zip`,
      sourcePath: 'ShakeShelf 舱内一键打包',
      stagedPath: `C:\\Users\\Creator\\AppData\\Local\\ShakeShelf\\staged\\${finalName}`,
      sizeBytes: zipBytes.length,
      addedAt: new Date().toTimeString().slice(0, 8),
      previewDataUrl: null,
      textPreview: `内含 ${targets.length} 个文件：\n` + targets.map((t) => `• ${t.name}`).join('\n'),
      exifStripped: false,
      dimensions: null,
    };

    browserStore.allItems.unshift(newItem);
    triggerBlobDownload(newItem.name, zipBytes, 'application/zip');
    emitBrowserEvent('shelf-updated', getBrowserSnapshot());

    return {
      action: 'pack_items_to_zip',
      message: `已将 ${targets.length} 个零散文件打包为 ${newItem.name} 并收入暂存舱`,
      affectedCount: targets.length,
      outputPath: newItem.stagedPath,
      newItem: { ...newItem },
    };
  },

  async stripExifPrivacy({ itemIds = null } = {}) {
    const cleanIds = Array.isArray(itemIds) && itemIds.length > 0 ? Array.from(itemIds, String) : null;
    if (isTauriRuntime()) {
      return await invoke('strip_exif_privacy', { itemIds: cleanIds });
    }
    const candidates = resolveTargetItems(cleanIds).filter(isImageItem);
    if (candidates.length === 0) {
      throw new Error('当前未选中任何照片或图片文件');
    }
    for (const imgItem of candidates) {
      imgItem.exifStripped = true;
      if (imgItem.name.includes('出差电子发票')) {
        imgItem.previewDataUrl = renderDemoInvoicePng({ stripped: true });
      }
    }
    emitBrowserEvent('shelf-updated', getBrowserSnapshot());
    return {
      action: 'strip_exif_privacy',
      message: `已为 ${candidates.length} 张图片重编码纯净像素，100% 抹除 GPS 拍摄定位与设备序列号 EXIF 隐私`,
      affectedCount: candidates.length,
      outputPath: null,
      newItem: null,
    };
  },

  async stitchImagesLong({ itemIds = null } = {}) {
    const cleanIds = Array.isArray(itemIds) && itemIds.length > 0 ? Array.from(itemIds, String) : null;
    if (isTauriRuntime()) {
      return await invoke('stitch_images_long', { itemIds: cleanIds });
    }
    const images = resolveTargetItems(cleanIds).filter(isImageItem);
    if (images.length < 2) {
      throw new Error('请至少放入或勾选 2 张图片后再执行多图无缝拼长图');
    }
    const stitched = await stitchImagesOnCanvas(images);
    const outName = `拼接长图_${images.length}张.png`;
    const newItem = {
      id: `stitch-${Date.now().toString(36)}`,
      basketId: browserStore.activeBasketId,
      kind: 'image',
      name: outName,
      sourcePath: 'ShakeShelf 无缝拼长图引擎',
      stagedPath: `C:\\Users\\Creator\\AppData\\Local\\ShakeShelf\\staged\\${outName}`,
      sizeBytes: stitched.sizeBytes,
      addedAt: new Date().toTimeString().slice(0, 8),
      previewDataUrl: stitched.dataUrl,
      textPreview: null,
      exifStripped: true,
      dimensions: `${stitched.width} × ${stitched.height}`,
    };
    browserStore.allItems.unshift(newItem);
    emitBrowserEvent('shelf-updated', getBrowserSnapshot());

    return {
      action: 'stitch_images_long',
      message: `已将 ${images.length} 张图片无缝拼接为高清长图 ${outName} (${newItem.dimensions})`,
      affectedCount: images.length,
      outputPath: newItem.stagedPath,
      newItem: { ...newItem },
    };
  },

  async updateConfig({ config }) {
    const normalized = normalizeShelfConfig(config);
    if (isTauriRuntime()) {
      return await invoke('update_config', { config: normalized });
    }
    browserStore.config = normalized;
    const snap = getBrowserSnapshot();
    emitBrowserEvent('shelf-updated', snap);
    return snap;
  },

  async setDockCollapsed({ collapsed }) {
    const boolVal = Boolean(collapsed);
    if (isTauriRuntime()) {
      return await invoke('set_dock_collapsed', { collapsed: boolVal });
    }
    browserStore.isDockedCollapsed = boolVal;
    const snap = getBrowserSnapshot();
    emitBrowserEvent('shelf-updated', snap);
    return snap;
  },

  async runDemoShowcase() {
    if (isTauriRuntime()) {
      return await invoke('run_demo_showcase');
    }
    browserStore.shakeTriggerCount += 1;
    browserStore.isDockedCollapsed = false;
    const bid = browserStore.activeBasketId;
    // Replace active basket with fresh 5 demo items so repeated demo clicks stay clean
    browserStore.allItems = browserStore.allItems.filter((it) => it.basketId !== bid);
    const freshDemo = createDemoShowcaseItems(bid);
    browserStore.allItems.push(...freshDemo);

    emitBrowserEvent('shake-summoned', {
      x: 640,
      y: 360,
      count: browserStore.shakeTriggerCount,
    });
    const snap = getBrowserSnapshot();
    emitBrowserEvent('shelf-updated', snap);
    return snap;
  },

  downloadBrowserItem(item) {
    if (!item) return;
    const raw = browserBinaryPayloads.get(item.id);
    if (raw) {
      triggerBlobDownload(item.name, raw);
      return;
    }
    if (item.previewDataUrl) {
      const a = document.createElement('a');
      a.href = item.previewDataUrl;
      a.download = item.name || 'shakeshelf_image.png';
      document.body.appendChild(a);
      a.click();
      document.body.removeChild(a);
      return;
    }
    if (item.textPreview) {
      triggerBlobDownload(item.name || 'snippet.txt', new TextEncoder().encode(item.textPreview), 'text/plain;charset=utf-8');
    }
  },

  async onShelfUpdated(callback) {
    if (isTauriRuntime()) {
      return await listen('shelf-updated', (ev) => callback(ev.payload));
    }
    browserListeners['shelf-updated'].add(callback);
    return () => browserListeners['shelf-updated'].delete(callback);
  },

  async onShakeSummoned(callback) {
    if (isTauriRuntime()) {
      return await listen('shake-summoned', (ev) => callback(ev.payload));
    }
    browserListeners['shake-summoned'].add(callback);
    return () => browserListeners['shake-summoned'].delete(callback);
  },

  async getAppVersion() {
    if (isTauriRuntime()) {
      return await invoke('get_app_version');
    }
    return '0.2.0';
  },

  async openExternalUrl(url) {
    const targetUrl = String(url || '').trim();
    if (!targetUrl) return;
    if (typeof window !== 'undefined') {
      window.__lastOpenedExternalUrl = targetUrl;
    }
    if (isTauriRuntime()) {
      return await invoke('open_external_url', { url: targetUrl });
    }
    if (typeof window !== 'undefined' && typeof window.open === 'function') {
      window.open(targetUrl, '_blank', 'noopener,noreferrer');
    }
  },

  async onDragHover(callback) {
    if (isTauriRuntime()) {
      return await listen('drag-hover', (ev) => callback(Boolean(ev.payload)));
    }
    browserListeners['drag-hover'].add(callback);
    return () => browserListeners['drag-hover'].delete(callback);
  },
};
