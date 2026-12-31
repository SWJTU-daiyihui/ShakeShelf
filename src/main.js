// ==========================================================================
// ShakeShelf (摇摇匣) — Main Capsule & Workbench Controller (src/main.js)
// ==========================================================================

import { bridge } from './bridge.js';
import { initEvolutionCenter } from './evolution.js';

const state = {
  theme: localStorage.getItem('shakeshelf-theme') === 'obsidian' ? 'obsidian' : 'mica',
  layout: localStorage.getItem('shakeshelf-layout') === 'workbench' ? 'workbench' : 'capsule',
  activeBasketId: 'default',
  baskets: [],
  items: [],
  config: {
    shakeEnabled: true,
    requireMouseDown: true,
    sensitivity: 0.65,
    minReversals: 3,
    alwaysOnTop: true,
    edgeDockSide: 'right',
    autoStripExif: false,
  },
  isDockedCollapsed: false,
  shakeTriggerCount: 0,
  selectedIds: new Set(),
  newBasketAccent: '#E05A33',
  previewingItem: null,
  demoChoreoTimers: [],
};

const el = {
  edgeDockPill: document.getElementById('edge-dock-pill'),
  edgeDockCount: document.getElementById('edge-dock-count'),
  browserStageBar: document.getElementById('browser-stage-bar'),
  engineModeLabel: document.getElementById('engine-mode-label'),
  btnLayoutCapsule: document.getElementById('btn-layout-capsule'),
  btnLayoutWorkbench: document.getElementById('btn-layout-workbench'),

  shelfCapsule: document.getElementById('shelf-capsule'),
  shakeRadarPill: document.getElementById('shake-radar-pill'),
  shakeRadarText: document.getElementById('shake-radar-text'),
  btnTogglePin: document.getElementById('btn-toggle-pin'),
  btnDockCollapse: document.getElementById('btn-dock-collapse'),
  btnThemeToggle: document.getElementById('btn-theme-toggle'),
  themeBtnText: document.getElementById('theme-btn-text'),
  btnOpenSettings: document.getElementById('btn-open-settings'),

  basketTabsBar: document.getElementById('basket-tabs-bar'),
  basketTabsList: document.getElementById('basket-tabs-list'),
  btnOpenNewBasket: document.getElementById('btn-open-new-basket'),

  magneticDropZone: document.getElementById('magnetic-drop-zone'),
  hiddenFilePicker: document.getElementById('hidden-file-picker'),
  dropZoneTitle: document.getElementById('drop-zone-title'),
  dropZoneSubhint: document.getElementById('drop-zone-subhint'),
  btnDemoShake: document.getElementById('btn-demo-shake'),
  btnToggleSnippet: document.getElementById('btn-toggle-snippet'),
  btnBrowseFiles: document.getElementById('btn-browse-files'),

  snippetDrawer: document.getElementById('snippet-drawer'),
  snippetTitleInput: document.getElementById('snippet-title-input'),
  snippetTextInput: document.getElementById('snippet-text-input'),
  btnCancelSnippet: document.getElementById('btn-cancel-snippet'),
  btnSaveSnippet: document.getElementById('btn-save-snippet'),

  fanFilterBar: document.getElementById('fan-filter-bar'),
  miniFanDeck: document.getElementById('mini-fan-deck'),
  fanStatsText: document.getElementById('fan-stats-text'),
  fanStatsSub: document.getElementById('fan-stats-sub'),
  btnSelectAll: document.getElementById('btn-select-all'),
  btnSelectImages: document.getElementById('btn-select-images'),

  shelfItemsList: document.getElementById('shelf-items-list'),

  btnMagicZip: document.getElementById('btn-magic-zip'),
  btnMagicExif: document.getElementById('btn-magic-exif'),
  btnMagicStitch: document.getElementById('btn-magic-stitch'),

  btnHeroCopy: document.getElementById('btn-hero-copy'),
  heroCopyCountBadge: document.getElementById('hero-copy-count-badge'),
  btnOpenExportFolder: document.getElementById('btn-open-export-folder'),
  btnClearBasket: document.getElementById('btn-clear-basket'),

  // New Basket Modal
  newBasketModal: document.getElementById('new-basket-modal'),
  btnCloseNewBasket: document.getElementById('btn-close-new-basket'),
  newBasketNameInput: document.getElementById('new-basket-name-input'),
  basketAccentChoices: document.getElementById('basket-accent-choices'),
  btnCancelNewBasket: document.getElementById('btn-cancel-new-basket'),
  btnConfirmNewBasket: document.getElementById('btn-confirm-new-basket'),

  // Export Folder Modal
  exportFolderModal: document.getElementById('export-folder-modal'),
  btnCloseExportFolder: document.getElementById('btn-close-export-folder'),
  exportTargetDirInput: document.getElementById('export-target-dir-input'),
  exportMoveCheckbox: document.getElementById('export-move-checkbox'),
  btnCancelExportFolder: document.getElementById('btn-cancel-export-folder'),
  btnConfirmExportFolder: document.getElementById('btn-confirm-export-folder'),

  // Settings Modal
  settingsModal: document.getElementById('settings-modal'),
  btnCloseSettings: document.getElementById('btn-close-settings'),
  cfgShakeEnabled: document.getElementById('cfg-shake-enabled'),
  cfgRequireMousedown: document.getElementById('cfg-require-mousedown'),
  cfgSensitivity: document.getElementById('cfg-sensitivity'),
  cfgSensitivityLabel: document.getElementById('cfg-sensitivity-label'),
  cfgMinReversals: document.getElementById('cfg-min-reversals'),
  cfgReversalsLabel: document.getElementById('cfg-reversals-label'),
  cfgDockSide: document.getElementById('cfg-dock-side'),
  cfgAutoStripExif: document.getElementById('cfg-auto-strip-exif'),
  btnCancelSettings: document.getElementById('btn-cancel-settings'),
  btnSaveSettings: document.getElementById('btn-save-settings'),

  // Preview Lightbox Modal
  previewModal: document.getElementById('preview-modal'),
  previewModalTitle: document.getElementById('preview-modal-title'),
  btnClosePreview: document.getElementById('btn-close-preview'),
  previewModalImg: document.getElementById('preview-modal-img'),
  previewModalText: document.getElementById('preview-modal-text'),
  previewModalMeta: document.getElementById('preview-modal-meta'),
  btnPreviewDownload: document.getElementById('btn-preview-download'),
  btnPreviewOk: document.getElementById('btn-preview-ok'),

  toastStack: document.getElementById('toast-stack'),
};

// ==========================================================================
// Helpers
// ==========================================================================
export function formatBytes(bytes) {
  const b = Math.max(0, Number(bytes) || 0);
  if (b === 0) return '0 B';
  if (b < 1024) return `${b} B`;
  if (b < 1024 * 1024) return `${(b / 1024).toFixed(1)} KB`;
  return `${(b / (1024 * 1024)).toFixed(2)} MB`;
}

function resolveAccentColor(accent) {
  if (!accent) return '#E05A33';
  if (accent.startsWith('#')) return accent;
  switch (accent) {
    case 'emerald':
      return '#1D7A58';
    case 'ochre':
      return '#C47A18';
    case 'slate':
      return '#4A607A';
    default:
      return '#E05A33';
  }
}

function isImageItem(item) {
  if (!item) return false;
  if (item.kind === 'image') return true;
  return /\.(png|jpe?g|webp|bmp|gif)$/i.test(item.name || '');
}

function getFileExtBadge(item) {
  if (item.kind === 'text') return 'TXT';
  if (item.kind === 'archive') return 'ZIP';
  const parts = (item.name || '').split('.');
  if (parts.length > 1) {
    return parts.pop().toUpperCase().slice(0, 4);
  }
  return 'FILE';
}

function showToast(title, detail = '', tone = 'magnetic', durationMs = 3800) {
  const item = document.createElement('div');
  item.className = 'toast-item';
  item.dataset.tone = tone;

  const t = document.createElement('div');
  t.className = 'toast-title';
  t.textContent = title;
  item.appendChild(t);

  if (detail) {
    const d = document.createElement('div');
    d.className = 'toast-detail';
    d.textContent = detail;
    item.appendChild(d);
  }

  el.toastStack.appendChild(item);
  setTimeout(() => {
    if (item.parentNode) item.parentNode.removeChild(item);
  }, durationMs);
}

function applyTheme(theme) {
  state.theme = theme === 'obsidian' ? 'obsidian' : 'mica';
  document.documentElement.setAttribute('data-theme', state.theme);
  localStorage.setItem('shakeshelf-theme', state.theme);
  el.themeBtnText.textContent = state.theme === 'obsidian' ? '霜白' : '暗舱';
}

function applyLayoutMode(mode) {
  state.layout = mode === 'workbench' ? 'workbench' : 'capsule';
  document.body.setAttribute('data-layout', state.layout);
  localStorage.setItem('shakeshelf-layout', state.layout);
  el.btnLayoutCapsule.classList.toggle('is-active', state.layout === 'capsule');
  el.btnLayoutWorkbench.classList.toggle('is-active', state.layout === 'workbench');
}

function applySnapshot(snap) {
  if (!snap) return;
  state.activeBasketId = snap.activeBasketId || 'default';
  state.baskets = Array.isArray(snap.baskets) ? snap.baskets : [];

  // Filter items safely for active basket (works whether backend sends all items or active-basket items)
  const rawItems = Array.isArray(snap.items) ? snap.items : [];
  state.items = rawItems.filter(
    (it) => !it.basketId || it.basketId === state.activeBasketId
  );

  if (snap.config) {
    state.config = { ...state.config, ...snap.config };
  }
  state.isDockedCollapsed = Boolean(snap.isDockedCollapsed);
  state.shakeTriggerCount = Number(snap.shakeTriggerCount) || 0;

  // Prune any selectedIds that are no longer in active basket
  const validIds = new Set(state.items.map((it) => it.id));
  for (const id of [...state.selectedIds]) {
    if (!validIds.has(id)) {
      state.selectedIds.delete(id);
    }
  }

  renderAll();
}

function getEffectiveTargetIds() {
  if (state.selectedIds.size > 0) {
    return Array.from(state.selectedIds);
  }
  return null; // null tells backend/bridge to operate on all items in active basket
}

// ==========================================================================
// Rendering
// ==========================================================================
function renderTopbarAndDockState() {
  // Edge-Docked Mini Pill
  el.edgeDockPill.hidden = !state.isDockedCollapsed;
  el.edgeDockPill.dataset.side = state.config.edgeDockSide === 'left' ? 'left' : 'right';
  el.edgeDockCount.textContent = String(state.items.length);
  el.shelfCapsule.hidden = state.isDockedCollapsed;

  // Shake Radar Pill
  const enabled = Boolean(state.config.shakeEnabled);
  el.shakeRadarPill.dataset.disabled = String(!enabled);
  el.shakeRadarText.textContent = enabled
    ? `摇一摇监听中 · 已召唤 ${state.shakeTriggerCount} 次`
    : '摇一摇已暂停';

  // Pin toggle state
  el.btnTogglePin.classList.toggle('is-pinned', Boolean(state.config.alwaysOnTop));
}

function renderBasketTabs() {
  el.basketTabsList.innerHTML = '';
  const frag = document.createDocumentFragment();

  state.baskets.forEach((basket) => {
    const isActive = basket.id === state.activeBasketId;
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = `basket-tab${isActive ? ' is-active' : ''}`;
    btn.dataset.basketId = basket.id;

    const dot = document.createElement('span');
    dot.className = 'basket-dot';
    dot.style.background = resolveAccentColor(basket.accent);

    const nameSpan = document.createElement('span');
    nameSpan.textContent = basket.name;

    const countSpan = document.createElement('span');
    countSpan.className = 'basket-count-tag';
    countSpan.textContent =
      basket.itemCount > 0
        ? `${basket.itemCount} · ${formatBytes(basket.totalBytes)}`
        : '0';

    btn.append(dot, nameSpan, countSpan);
    btn.addEventListener('click', async () => {
      if (basket.id === state.activeBasketId) return;
      state.selectedIds.clear();
      try {
        const snap = await bridge.switchBasket({ basketId: basket.id });
        applySnapshot(snap);
      } catch (err) {
        showToast('切换工作篮失败', String(err));
      }
    });
    frag.appendChild(btn);
  });

  el.basketTabsList.appendChild(frag);
}

function renderFanSummaryAndFilters() {
  const totalCount = state.items.length;
  const totalBytes = state.items.reduce((acc, it) => acc + (Number(it.sizeBytes) || 0), 0);
  const selectedCount = state.selectedIds.size;

  el.fanStatsText.textContent =
    selectedCount > 0
      ? `已勾选 ${selectedCount} / ${totalCount} 项`
      : `当前舱 ${totalCount} 项`;
  el.fanStatsSub.textContent = formatBytes(totalBytes);

  // Stacked 3-layer fan deck preview
  el.miniFanDeck.innerHTML = '';
  const topThree = state.items.slice(0, 3);
  if (topThree.length === 0) {
    const emptyLayer = document.createElement('div');
    emptyLayer.className = 'fan-card-layer';
    emptyLayer.textContent = '空';
    el.miniFanDeck.appendChild(emptyLayer);
  } else {
    topThree.forEach((it) => {
      const layer = document.createElement('div');
      layer.className = 'fan-card-layer';
      if (it.previewDataUrl) {
        const img = document.createElement('img');
        img.src = it.previewDataUrl;
        img.alt = '';
        layer.appendChild(img);
      } else {
        layer.textContent = getFileExtBadge(it);
      }
      el.miniFanDeck.appendChild(layer);
    });
  }

  const allChecked = totalCount > 0 && selectedCount === totalCount;
  el.btnSelectAll.classList.toggle('is-active', allChecked);
  el.btnSelectAll.textContent = allChecked ? '取消全选' : `全选 (${totalCount})`;

  const imageItems = state.items.filter(isImageItem);
  const onlyImagesSelected =
    imageItems.length > 0 &&
    selectedCount === imageItems.length &&
    imageItems.every((img) => state.selectedIds.has(img.id));
  el.btnSelectImages.classList.toggle('is-active', onlyImagesSelected);
  el.btnSelectImages.textContent = `仅选图片 (${imageItems.length})`;

  // Update action buttons availability & hero badge
  const effectiveCount = selectedCount > 0 ? selectedCount : totalCount;
  el.heroCopyCountBadge.textContent =
    selectedCount > 0 ? `（已选 ${selectedCount} 个文件）` : `（全部 ${totalCount} 个文件）`;

  const hasAny = totalCount > 0;
  el.btnHeroCopy.disabled = !hasAny;
  el.btnMagicZip.disabled = !hasAny;
  el.btnMagicExif.disabled = imageItems.length === 0;
  el.btnMagicStitch.disabled = imageItems.length < 2;
  el.btnOpenExportFolder.disabled = !hasAny;
  el.btnClearBasket.disabled = !hasAny;
  el.btnHeroCopy.dataset.effectiveCount = String(effectiveCount);
}

function renderItemsList() {
  el.shelfItemsList.innerHTML = '';

  if (state.items.length === 0) {
    const empty = document.createElement('div');
    empty.className = 'shelf-empty-hint';
    empty.innerHTML =
      '当前暂存舱还是空的<br>点上方 <strong>「✨ 15秒模拟摇一摇收集」</strong> 立即体验跨文件夹收纳、照片去定位隐私与多图拼长图！';
    el.shelfItemsList.appendChild(empty);
    return;
  }

  const frag = document.createDocumentFragment();
  state.items.forEach((item) => {
    const isChecked = state.selectedIds.has(item.id);
    const card = document.createElement('div');
    card.className = `shelf-item-card${isChecked ? ' is-checked' : ''}`;
    card.setAttribute('role', 'listitem');

    // Checkbox
    const cb = document.createElement('input');
    cb.type = 'checkbox';
    cb.className = 'item-checkbox';
    cb.checked = isChecked;
    cb.setAttribute('aria-label', `勾选 ${item.name}`);
    cb.addEventListener('change', () => {
      if (cb.checked) state.selectedIds.add(item.id);
      else state.selectedIds.delete(item.id);
      renderFanSummaryAndFilters();
      card.classList.toggle('is-checked', cb.checked);
    });

    // Thumbnail or File Extension Badge
    const thumbBox = document.createElement('div');
    thumbBox.className = 'item-thumb-box';
    thumbBox.title = '点击预览内容';
    if (item.previewDataUrl) {
      const img = document.createElement('img');
      img.className = 'item-thumb-img';
      img.src = item.previewDataUrl;
      img.alt = item.name;
      thumbBox.appendChild(img);
    } else {
      const extBadge = document.createElement('span');
      extBadge.className = 'item-ext-badge';
      extBadge.dataset.kind = item.kind || 'file';
      extBadge.textContent = getFileExtBadge(item);
      thumbBox.appendChild(extBadge);
    }
    thumbBox.addEventListener('click', () => openPreviewModal(item));

    // Info Column
    const infoCol = document.createElement('div');
    infoCol.className = 'item-info-col';

    const titleRow = document.createElement('div');
    titleRow.className = 'item-title-row';
    const nameSpan = document.createElement('span');
    nameSpan.className = 'item-name';
    nameSpan.textContent = item.name;
    nameSpan.title = `${item.name}\n来源：${item.sourcePath}`;
    titleRow.appendChild(nameSpan);

    const metaRow = document.createElement('div');
    metaRow.className = 'item-meta-row';

    const sizeSpan = document.createElement('span');
    sizeSpan.className = 'tabular-nums';
    sizeSpan.textContent = item.dimensions
      ? `${formatBytes(item.sizeBytes)} · ${item.dimensions}`
      : formatBytes(item.sizeBytes);
    metaRow.appendChild(sizeSpan);

    if (item.exifStripped) {
      const shield = document.createElement('span');
      shield.className = 'shield-badge';
      shield.textContent = '🛡️ 已抹除GPS隐私';
      metaRow.appendChild(shield);
    } else if (isImageItem(item)) {
      const unstripped = document.createElement('span');
      unstripped.className = 'unstripped-badge';
      unstripped.textContent = '📍 原图元数据';
      metaRow.appendChild(unstripped);
    }

    infoCol.append(titleRow, metaRow);

    // Row Actions
    const actions = document.createElement('div');
    actions.className = 'item-row-actions';

    const previewBtn = document.createElement('button');
    previewBtn.type = 'button';
    previewBtn.className = 'row-act-btn';
    previewBtn.title = '查看详情 / 下载';
    previewBtn.textContent = '👁';
    previewBtn.addEventListener('click', () => openPreviewModal(item));

    const singleCopyBtn = document.createElement('button');
    singleCopyBtn.type = 'button';
    singleCopyBtn.className = 'row-act-btn';
    singleCopyBtn.title = '单独复制此项到剪贴板';
    singleCopyBtn.textContent = '⚡';
    singleCopyBtn.addEventListener('click', async () => {
      try {
        const res = await bridge.copyToClipboard({ itemIds: [item.id] });
        showToast(`⚡ 已复制「${item.name}」`, res.message, 'magnetic', 2800);
      } catch (err) {
        showToast('复制失败', String(err));
      }
    });

    const delBtn = document.createElement('button');
    delBtn.type = 'button';
    delBtn.className = 'row-act-btn is-delete';
    delBtn.title = '从暂存舱移除';
    delBtn.textContent = '✕';
    delBtn.addEventListener('click', async () => {
      try {
        state.selectedIds.delete(item.id);
        const snap = await bridge.removeItem({ itemId: item.id });
        applySnapshot(snap);
      } catch (err) {
        showToast('移除失败', String(err));
      }
    });

    actions.append(previewBtn, singleCopyBtn, delBtn);
    card.append(cb, thumbBox, infoCol, actions);
    frag.appendChild(card);
  });

  el.shelfItemsList.appendChild(frag);
}

function renderAll() {
  renderTopbarAndDockState();
  renderBasketTabs();
  renderFanSummaryAndFilters();
  renderItemsList();
}

// ==========================================================================
// Preview Lightbox Modal
// ==========================================================================
function openPreviewModal(item) {
  if (!item) return;
  state.previewingItem = item;
  el.previewModalTitle.textContent = item.name;

  if (item.previewDataUrl) {
    el.previewModalImg.src = item.previewDataUrl;
    el.previewModalImg.hidden = false;
  } else {
    el.previewModalImg.hidden = true;
  }

  if (item.textPreview) {
    el.previewModalText.textContent = item.textPreview;
    el.previewModalText.hidden = false;
  } else if (!item.previewDataUrl) {
    el.previewModalText.textContent = `文件名：${item.name}\n原始路径：${item.sourcePath}\n暂存路径：${item.stagedPath}`;
    el.previewModalText.hidden = false;
  } else {
    el.previewModalText.hidden = true;
  }

  el.previewModalMeta.textContent = `大小：${formatBytes(item.sizeBytes)}${item.dimensions ? ` · 分辨率：${item.dimensions}` : ''} · 入舱时间：${item.addedAt || '--'}`;
  el.btnPreviewDownload.hidden = bridge.isTauri();
  el.previewModal.hidden = false;
}

function closePreviewModal() {
  el.previewModal.hidden = true;
  state.previewingItem = null;
}

// ==========================================================================
// Interactive 15s Shake-to-Collect Showcase Choreography
// ==========================================================================
function clearDemoChoreoTimers() {
  state.demoChoreoTimers.forEach((t) => clearTimeout(t));
  state.demoChoreoTimers = [];
  el.magneticDropZone.classList.remove('is-shaking', 'is-drag-hover');
  document.querySelectorAll('.ambient-folder-card').forEach((c) => c.classList.remove('is-pulsing'));
}

async function handleRunDemoShowcase() {
  clearDemoChoreoTimers();
  state.selectedIds.clear();

  // Visual cursor shake + magnetic ring activation
  el.magneticDropZone.classList.add('is-shaking', 'is-drag-hover');
  el.dropZoneTitle.textContent = '↔ 检测到按住文件左右摇晃 3 次，磁吸舱已召唤！';

  try {
    // Populate all 5 cross-folder items immediately so state & DOM are 100% deterministic
    const snap = await bridge.runDemoShowcase();
    applySnapshot(snap);

    showToast(
      '✨ 已模拟跨 5 个文件夹摇一摇收集',
      '已收入 2 张设计/发票原图、Word 汇报、CSV 报销表与会议速记，快试试下方三大魔法按钮！',
      'magnetic',
      4200
    );

    // Animate ambient desktop folder cards pulsing sequentially for visual storytelling
    const ambientCards = document.querySelectorAll('.ambient-folder-card[data-demo-slot]');
    ambientCards.forEach((card, idx) => {
      const t = setTimeout(() => {
        ambientCards.forEach((c) => c.classList.remove('is-pulsing'));
        card.classList.add('is-pulsing');
      }, idx * 420);
      state.demoChoreoTimers.push(t);
    });

    const endTimer = setTimeout(() => {
      el.magneticDropZone.classList.remove('is-shaking', 'is-drag-hover');
      el.dropZoneTitle.textContent = '拖入任意文件 / 图片 / 文字';
      ambientCards.forEach((c) => c.classList.remove('is-pulsing'));
    }, 2400);
    state.demoChoreoTimers.push(endTimer);
  } catch (err) {
    clearDemoChoreoTimers();
    el.dropZoneTitle.textContent = '拖入任意文件 / 图片 / 文字';
    showToast('启动模拟收集失败', String(err));
  }
}

// ==========================================================================
// Magic Toolbar & Output Actions
// ==========================================================================
async function refreshSnapshotAfterAction() {
  if (bridge.isTauri()) {
    const snap = await bridge.getShelfState();
    applySnapshot(snap);
  }
}

async function handlePackZip() {
  try {
    const res = await bridge.packItemsToZip({
      zipName: null,
      itemIds: getEffectiveTargetIds(),
    });
    await refreshSnapshotAfterAction();
    showToast('📦 一键打包 ZIP 完成', res.message, 'magnetic', 4200);
  } catch (err) {
    showToast('打包 ZIP 失败', String(err));
  }
}

async function handleStripExif() {
  try {
    const res = await bridge.stripExifPrivacy({
      itemIds: getEffectiveTargetIds(),
    });
    await refreshSnapshotAfterAction();
    showToast('🛡️ 照片定位与设备隐私已抹除', res.message, 'shield', 4200);
  } catch (err) {
    showToast('照片去隐私提示', String(err));
  }
}

async function handleStitchLongImage() {
  try {
    const res = await bridge.stitchImagesLong({
      itemIds: getEffectiveTargetIds(),
    });
    await refreshSnapshotAfterAction();
    showToast('🖼️ 多图无缝拼长图完成', res.message, 'magnetic', 4200);
    if (res.newItem && res.newItem.previewDataUrl) {
      openPreviewModal(res.newItem);
    }
  } catch (err) {
    showToast('多图拼长图提示', String(err));
  }
}

async function handleHeroCopyClipboard() {
  try {
    const res = await bridge.copyToClipboard({
      itemIds: getEffectiveTargetIds(),
    });
    showToast(`⚡ ${res.affectedCount} 个文件已就绪，去微信直接 Ctrl+V！`, res.message, 'shield', 4600);
  } catch (err) {
    showToast('写入剪贴板失败', String(err));
  }
}

// ==========================================================================
// Event Wiring
// ==========================================================================
function bindEvents() {
  // Layout mode switch (Browser showcase)
  el.btnLayoutCapsule.addEventListener('click', () => applyLayoutMode('capsule'));
  el.btnLayoutWorkbench.addEventListener('click', () => applyLayoutMode('workbench'));

  // Theme switch
  el.btnThemeToggle.addEventListener('click', () => {
    applyTheme(state.theme === 'mica' ? 'obsidian' : 'mica');
  });

  // Always-on-top pin toggle
  el.btnTogglePin.addEventListener('click', async () => {
    try {
      const nextCfg = { ...state.config, alwaysOnTop: !state.config.alwaysOnTop };
      const snap = await bridge.updateConfig({ config: nextCfg });
      applySnapshot(snap);
      showToast(nextCfg.alwaysOnTop ? '📌 已开启悬浮舱置顶' : '已取消窗口置顶', '', 'magnetic', 2000);
    } catch (err) {
      showToast('切换置顶失败', String(err));
    }
  });

  // Edge-Dock Collapse & Expand
  el.btnDockCollapse.addEventListener('click', async () => {
    try {
      const snap = await bridge.setDockCollapsed({ collapsed: true });
      applySnapshot(snap);
    } catch (err) {
      showToast('贴边收起失败', String(err));
    }
  });

  el.edgeDockPill.addEventListener('click', async () => {
    try {
      const snap = await bridge.setDockCollapsed({ collapsed: false });
      applySnapshot(snap);
    } catch (err) {
      showToast('展开悬浮舱失败', String(err));
    }
  });

  // New Basket Modal
  el.btnOpenNewBasket.addEventListener('click', () => {
    el.newBasketNameInput.value = '';
    el.newBasketModal.hidden = false;
    el.newBasketNameInput.focus();
  });
  const closeNewBasket = () => {
    el.newBasketModal.hidden = true;
  };
  el.btnCloseNewBasket.addEventListener('click', closeNewBasket);
  el.btnCancelNewBasket.addEventListener('click', closeNewBasket);

  el.basketAccentChoices.querySelectorAll('.accent-choice').forEach((choice) => {
    choice.addEventListener('click', () => {
      el.basketAccentChoices.querySelectorAll('.accent-choice').forEach((c) => c.classList.remove('is-selected'));
      choice.classList.add('is-selected');
      state.newBasketAccent = choice.dataset.color || '#E05A33';
    });
  });

  el.btnConfirmNewBasket.addEventListener('click', async () => {
    const name = el.newBasketNameInput.value.trim() || `暂存篮 ${state.baskets.length + 1}`;
    try {
      state.selectedIds.clear();
      const snap = await bridge.createBasket({ name, accent: state.newBasketAccent });
      applySnapshot(snap);
      closeNewBasket();
      showToast(`✓ 已创建并切换至「${name}」`, '', 'magnetic', 2400);
    } catch (err) {
      showToast('新建工作篮失败', String(err));
    }
  });
  el.newBasketNameInput.addEventListener('keydown', (ev) => {
    if (ev.key === 'Enter') el.btnConfirmNewBasket.click();
  });

  // HTML5 Drag & Drop + File Browse
  el.btnBrowseFiles.addEventListener('click', () => el.hiddenFilePicker.click());
  el.hiddenFilePicker.addEventListener('change', async () => {
    if (el.hiddenFilePicker.files && el.hiddenFilePicker.files.length > 0) {
      const count = el.hiddenFilePicker.files.length;
      const snap = await bridge.ingestBrowserFileList(el.hiddenFilePicker.files, state.activeBasketId);
      applySnapshot(snap);
      el.hiddenFilePicker.value = '';
      showToast(`✓ 已收入 ${count} 个本地文件`, '', 'magnetic', 2500);
    }
  });

  window.addEventListener('dragover', (ev) => {
    ev.preventDefault();
    el.magneticDropZone.classList.add('is-drag-hover');
  });
  window.addEventListener('dragleave', (ev) => {
    if (!ev.relatedTarget) {
      el.magneticDropZone.classList.remove('is-drag-hover');
    }
  });
  window.addEventListener('drop', async (ev) => {
    ev.preventDefault();
    el.magneticDropZone.classList.remove('is-drag-hover');

    // In Tauri .exe, native WindowEvent::DragDrop handles file paths directly;
    // handle browser file drops & plain-text drops cleanly in fallback mode!
    if (!bridge.isTauri()) {
      const dt = ev.dataTransfer;
      if (dt?.files && dt.files.length > 0) {
        const count = dt.files.length;
        const snap = await bridge.ingestBrowserFileList(dt.files, state.activeBasketId);
        applySnapshot(snap);
        showToast(`✓ 磁吸入舱 ${count} 个文件`, '', 'magnetic', 2600);
        return;
      }
      const droppedText = dt?.getData('text/plain');
      if (droppedText && droppedText.trim()) {
        const snap = await bridge.addTextSnippet({
          text: droppedText,
          title: null,
          basketId: state.activeBasketId,
        });
        applySnapshot(snap);
        showToast('✓ 已收入拖放文本片段', '', 'magnetic', 2400);
      }
    }
  });

  // 15s Shake Demo & Snippet Drawer
  el.btnDemoShake.addEventListener('click', () => void handleRunDemoShowcase());

  el.btnToggleSnippet.addEventListener('click', () => {
    el.snippetDrawer.hidden = !el.snippetDrawer.hidden;
    if (!el.snippetDrawer.hidden) el.snippetTextInput.focus();
  });
  el.btnCancelSnippet.addEventListener('click', () => {
    el.snippetDrawer.hidden = true;
  });
  el.btnSaveSnippet.addEventListener('click', async () => {
    const text = el.snippetTextInput.value.trim();
    const title = el.snippetTitleInput.value.trim() || null;
    if (!text) {
      showToast('请先输入要暂存的文字或链接');
      return;
    }
    try {
      const snap = await bridge.addTextSnippet({
        text,
        title,
        basketId: state.activeBasketId,
      });
      el.snippetTitleInput.value = '';
      el.snippetTextInput.value = '';
      el.snippetDrawer.hidden = true;
      applySnapshot(snap);
      showToast('✓ 已存入文本速记卡片', '', 'magnetic', 2300);
    } catch (err) {
      showToast('保存文本失败', String(err));
    }
  });

  // Select All & Select Images Only
  el.btnSelectAll.addEventListener('click', () => {
    if (state.items.length === 0) return;
    if (state.selectedIds.size === state.items.length) {
      state.selectedIds.clear();
    } else {
      state.items.forEach((it) => state.selectedIds.add(it.id));
    }
    renderFanSummaryAndFilters();
    renderItemsList();
  });

  el.btnSelectImages.addEventListener('click', () => {
    const imgs = state.items.filter(isImageItem);
    if (imgs.length === 0) {
      showToast('当前舱内没有图片文件');
      return;
    }
    const alreadyExact =
      state.selectedIds.size === imgs.length && imgs.every((i) => state.selectedIds.has(i.id));
    state.selectedIds.clear();
    if (!alreadyExact) {
      imgs.forEach((i) => state.selectedIds.add(i.id));
    }
    renderFanSummaryAndFilters();
    renderItemsList();
  });

  // 3 Signature Magic Operations + Hero Copy
  el.btnMagicZip.addEventListener('click', () => void handlePackZip());
  el.btnMagicExif.addEventListener('click', () => void handleStripExif());
  el.btnMagicStitch.addEventListener('click', () => void handleStitchLongImage());
  el.btnHeroCopy.addEventListener('click', () => void handleHeroCopyClipboard());

  // Clear Basket
  el.btnClearBasket.addEventListener('click', async () => {
    try {
      state.selectedIds.clear();
      const snap = await bridge.clearBasket({ basketId: state.activeBasketId });
      applySnapshot(snap);
      showToast('已清空当前暂存舱', '', 'magnetic', 2200);
    } catch (err) {
      showToast('清空失败', String(err));
    }
  });

  // Export to Folder Modal
  el.btnOpenExportFolder.addEventListener('click', () => {
    el.exportFolderModal.hidden = false;
  });
  const closeExportFolder = () => {
    el.exportFolderModal.hidden = true;
  };
  el.btnCloseExportFolder.addEventListener('click', closeExportFolder);
  el.btnCancelExportFolder.addEventListener('click', closeExportFolder);
  el.btnConfirmExportFolder.addEventListener('click', async () => {
    try {
      const res = await bridge.exportItemsToFolder({
        targetDir: el.exportTargetDirInput.value.trim(),
        itemIds: getEffectiveTargetIds(),
        moveFiles: el.exportMoveCheckbox.checked,
      });
      if (el.exportMoveCheckbox.checked) {
        state.selectedIds.clear();
      }
      await refreshSnapshotAfterAction();
      closeExportFolder();
      showToast('📂 批量归档成功', res.message, 'shield', 3800);
    } catch (err) {
      showToast('批量归档失败', String(err));
    }
  });

  // Settings Modal
  el.btnOpenSettings.addEventListener('click', () => {
    el.cfgShakeEnabled.checked = Boolean(state.config.shakeEnabled);
    el.cfgRequireMousedown.checked = Boolean(state.config.requireMouseDown);
    el.cfgSensitivity.value = String(state.config.sensitivity ?? 0.65);
    el.cfgSensitivityLabel.textContent = Number(state.config.sensitivity ?? 0.65).toFixed(2);
    el.cfgMinReversals.value = String(state.config.minReversals || 3);
    el.cfgReversalsLabel.textContent = `${state.config.minReversals || 3} 次`;
    el.cfgDockSide.value = state.config.edgeDockSide === 'left' ? 'left' : 'right';
    el.cfgAutoStripExif.checked = Boolean(state.config.autoStripExif);
    el.settingsModal.hidden = false;
  });
  const closeSettings = () => {
    el.settingsModal.hidden = true;
  };
  el.btnCloseSettings.addEventListener('click', closeSettings);
  el.btnCancelSettings.addEventListener('click', closeSettings);
  el.cfgSensitivity.addEventListener('input', () => {
    el.cfgSensitivityLabel.textContent = Number(el.cfgSensitivity.value).toFixed(2);
  });
  el.cfgMinReversals.addEventListener('input', () => {
    el.cfgReversalsLabel.textContent = `${el.cfgMinReversals.value} 次`;
  });
  el.btnSaveSettings.addEventListener('click', async () => {
    try {
      const nextConfig = {
        shakeEnabled: el.cfgShakeEnabled.checked,
        requireMouseDown: el.cfgRequireMousedown.checked,
        sensitivity: Number(el.cfgSensitivity.value),
        minReversals: Math.round(Number(el.cfgMinReversals.value)),
        alwaysOnTop: Boolean(state.config.alwaysOnTop),
        edgeDockSide: el.cfgDockSide.value === 'left' ? 'left' : 'right',
        autoStripExif: el.cfgAutoStripExif.checked,
      };
      const snap = await bridge.updateConfig({ config: nextConfig });
      applySnapshot(snap);
      closeSettings();
      showToast('✓ 摇一摇与隐私设置已生效', '', 'shield', 2400);
    } catch (err) {
      showToast('保存设置失败', String(err));
    }
  });

  // Preview Lightbox Modal
  el.btnClosePreview.addEventListener('click', closePreviewModal);
  el.btnPreviewOk.addEventListener('click', closePreviewModal);
  el.btnPreviewDownload.addEventListener('click', () => {
    if (state.previewingItem) {
      bridge.downloadBrowserItem(state.previewingItem);
    }
  });

  // Backdrop click & Escape to close modals
  [el.newBasketModal, el.exportFolderModal, el.settingsModal, el.previewModal].forEach((modal) => {
    modal.addEventListener('click', (ev) => {
      if (ev.target === modal) modal.hidden = true;
    });
  });

  window.addEventListener('keydown', (ev) => {
    if (ev.key === 'Escape') {
      el.newBasketModal.hidden = true;
      el.exportFolderModal.hidden = true;
      el.settingsModal.hidden = true;
      closePreviewModal();
    }
  });
}

async function bootstrap() {
  if (bridge.isTauri()) {
    document.body.classList.add('is-tauri-native');
    el.engineModeLabel.textContent = 'Windows 原生悬浮引擎已连接 (Tauri v2)';
  }
  applyTheme(state.theme);
  applyLayoutMode(state.layout);
  bindEvents();

  await bridge.onShelfUpdated((snap) => {
    applySnapshot(snap);
  });

  await bridge.onShakeSummoned((payload) => {
    if (payload && typeof payload.count === 'number') {
      state.shakeTriggerCount = payload.count;
    }
    state.isDockedCollapsed = false;
    renderTopbarAndDockState();
    el.magneticDropZone.classList.add('is-drag-hover');
    setTimeout(() => el.magneticDropZone.classList.remove('is-drag-hover'), 900);
  });

  await bridge.onDragHover((hovering) => {
    el.magneticDropZone.classList.toggle('is-drag-hover', Boolean(hovering));
  });

  try {
    const initialSnap = await bridge.getShelfState();
    applySnapshot(initialSnap);
  } catch (err) {
    console.warn('[ShakeShelf] Initial state load warning:', err);
    renderAll();
  }

  await initEvolutionCenter({
    repoName: 'ShakeShelf',
    bridge,
    showToast,
    inspirations: ['全局快捷键召唤', '图片批量压缩体积', '支持开机自启'],
  });
}

void bootstrap();
