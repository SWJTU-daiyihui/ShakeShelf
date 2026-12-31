// ==========================================================================
// ShakeShelf (摇摇匣) — Demo Graphics Renderer, Canvas Long-Image Stitcher,
// and Pure-JS Standard PKZIP Builder for Browser Fallback Mode
// ==========================================================================

function roundRect(ctx, x, y, w, h, r) {
  ctx.beginPath();
  ctx.moveTo(x + r, y);
  ctx.arcTo(x + w, y, x + w, y + h, r);
  ctx.arcTo(x + w, y + h, x, y + h, r);
  ctx.arcTo(x, y + h, x, y, r);
  ctx.arcTo(x, y, x + w, y, r);
  ctx.closePath();
}

export function renderDemoInvoicePng({ stripped = false } = {}) {
  const W = 960;
  const H = 600;
  const canvas = document.createElement('canvas');
  canvas.width = W;
  canvas.height = H;
  const ctx = canvas.getContext('2d');

  ctx.fillStyle = '#FAF8F4';
  ctx.fillRect(0, 0, W, H);

  // Outer Invoice Sheet
  roundRect(ctx, 36, 32, W - 72, H - 64, 14);
  ctx.fillStyle = '#FFFFFF';
  ctx.fill();
  ctx.strokeStyle = '#DFC7BC';
  ctx.lineWidth = 2.5;
  ctx.stroke();

  // Top Header Stamp & Title
  ctx.fillStyle = '#C9482B';
  ctx.font = '700 28px "Noto Sans CJK SC", "Microsoft YaHei", sans-serif';
  ctx.textAlign = 'center';
  ctx.fillText('电子发票（增值税普通发票）', W / 2, 92);

  // Oval Red Stamp
  ctx.save();
  ctx.strokeStyle = 'rgba(201, 72, 43, 0.72)';
  ctx.lineWidth = 3;
  ctx.beginPath();
  ctx.ellipse(W / 2, 84, 146, 34, 0, 0, Math.PI * 2);
  ctx.stroke();
  ctx.restore();

  ctx.textAlign = 'left';
  ctx.fillStyle = '#6E685F';
  ctx.font = '600 15px "JetBrains Mono", Consolas, monospace';
  ctx.fillText('发票号码：263120000008491205', 68, 134);
  ctx.textAlign = 'right';
  ctx.fillText('开票日期：2026年12月29日', W - 68, 134);
  ctx.textAlign = 'left';

  // Table Box
  roundRect(ctx, 68, 156, W - 136, 298, 8);
  ctx.fillStyle = '#FCFBF9';
  ctx.fill();
  ctx.strokeStyle = '#E2CFC5';
  ctx.lineWidth = 1.8;
  ctx.stroke();

  ctx.strokeStyle = '#E2CFC5';
  ctx.beginPath();
  ctx.moveTo(68, 214);
  ctx.lineTo(W - 68, 214);
  ctx.moveTo(68, 384);
  ctx.lineTo(W - 68, 384);
  ctx.stroke();

  ctx.fillStyle = '#9C422B';
  ctx.font = '700 15px "Noto Sans CJK SC", "Microsoft YaHei", sans-serif';
  ctx.fillText('项目名称', 92, 192);
  ctx.fillText('规格型号', 410, 192);
  ctx.fillText('税率', 610, 192);
  ctx.fillText('金额 (含税)', 748, 192);

  const items = [
    ['*交通服务* 高铁商务出差客票', 'G1208 二等座', '9%', '¥ 553.00'],
    ['*住宿服务* 科技园差旅协议酒店 (2晚)', '商务单人间', '6%', '¥ 733.00'],
  ];
  items.forEach((row, idx) => {
    const y = 266 + idx * 58;
    ctx.fillStyle = '#191917';
    ctx.font = '600 17px "Noto Sans CJK SC", "Microsoft YaHei", sans-serif';
    ctx.fillText(row[0], 92, y);
    ctx.fillStyle = '#5A564E';
    ctx.fillText(row[1], 410, y);
    ctx.font = '600 17px "JetBrains Mono", monospace';
    ctx.fillText(row[2], 610, y);
    ctx.fillStyle = '#191917';
    ctx.font = '700 18px "JetBrains Mono", monospace';
    ctx.fillText(row[3], 748, y);
  });

  ctx.fillStyle = '#9C422B';
  ctx.font = '700 17px "Noto Sans CJK SC", "Microsoft YaHei", sans-serif';
  ctx.fillText('价税合计（大写）：壹仟贰佰捌拾陆圆整', 92, 426);
  ctx.fillStyle = '#C9482B';
  ctx.font = '700 24px "JetBrains Mono", monospace';
  ctx.fillText('¥ 1,286.00', 736, 428);

  // Bottom Metadata Status Pill
  roundRect(ctx, 68, 480, W - 136, 54, 10);
  if (stripped) {
    ctx.fillStyle = '#E5F4ED';
    ctx.fill();
    ctx.strokeStyle = '#1D7A58';
    ctx.stroke();
    ctx.fillStyle = '#1D7A58';
    ctx.font = '700 16px "Noto Sans CJK SC", "Microsoft YaHei", sans-serif';
    ctx.fillText('✓ ShakeShelf 已重编码纯净像素：GPS 经纬度与拍摄设备 EXIF 信息已 100% 抹除', 92, 513);
  } else {
    ctx.fillStyle = '#FDF3E2';
    ctx.fill();
    ctx.strokeStyle = '#C47A18';
    ctx.stroke();
    ctx.fillStyle = '#A6620C';
    ctx.font = '700 16px "Noto Sans CJK SC", "Microsoft YaHei", sans-serif';
    ctx.fillText('手机原图直传 · 附带 EXIF 拍摄定位 (31°13\'N, 121°28\'E · iPhone 16 Pro)', 92, 513);
  }

  return canvas.toDataURL('image/png');
}

export function renderDemoUiMockupPng() {
  const W = 960;
  const H = 640;
  const canvas = document.createElement('canvas');
  canvas.width = W;
  canvas.height = H;
  const ctx = canvas.getContext('2d');

  // Warm Studio Board Background
  ctx.fillStyle = '#F2EFE9';
  ctx.fillRect(0, 0, W, H);

  // Top Header Strip
  ctx.fillStyle = '#191917';
  ctx.fillRect(0, 0, W, 68);
  ctx.fillStyle = '#E05A33';
  roundRect(ctx, 36, 18, 118, 32, 16);
  ctx.fill();
  ctx.fillStyle = '#FFFFFF';
  ctx.font = '700 14px "Plus Jakarta Sans", "Noto Sans CJK SC", sans-serif';
  ctx.fillText('UI SPEC v2.4', 52, 39);

  ctx.fillStyle = '#FAF8F5';
  ctx.font = '700 20px "Noto Sans CJK SC", "Microsoft YaHei", sans-serif';
  ctx.fillText('Q4 桌面效率产品改版设计稿 · 核心组件走查', 172, 41);

  // Left Component Card
  roundRect(ctx, 36, 98, 430, 504, 14);
  ctx.fillStyle = '#FFFFFF';
  ctx.fill();
  ctx.strokeStyle = '#DCD6CA';
  ctx.lineWidth = 2;
  ctx.stroke();

  ctx.fillStyle = '#E05A33';
  ctx.font = '700 14px "JetBrains Mono", monospace';
  ctx.fillText('01 / FLOATING CAPSULE CARD', 64, 138);

  ctx.fillStyle = '#191917';
  ctx.font = '700 23px "Noto Sans CJK SC", "Microsoft YaHei", sans-serif';
  ctx.fillText('云母质感卡片与磁吸反馈', 64, 176);

  // Metric Bars
  const bars = [
    ['跨文件夹拖拽提速', 0.88, '#E05A33', '+340%'],
    ['微信一次性发送成功率', 1.0, '#1D7A58', '100%'],
    ['内存与安装包体积控制', 0.76, '#C47A18', '4.8 MB'],
  ];
  bars.forEach(([label, ratio, color, badge], idx) => {
    const y = 228 + idx * 106;
    ctx.fillStyle = '#191917';
    ctx.font = '600 16px "Noto Sans CJK SC", "Microsoft YaHei", sans-serif';
    ctx.fillText(label, 64, y);

    ctx.fillStyle = color;
    ctx.font = '700 17px "JetBrains Mono", monospace';
    ctx.textAlign = 'right';
    ctx.fillText(badge, 434, y);
    ctx.textAlign = 'left';

    roundRect(ctx, 64, y + 16, 370, 22, 11);
    ctx.fillStyle = '#EDE9E0';
    ctx.fill();

    roundRect(ctx, 64, y + 16, Math.round(370 * ratio), 22, 11);
    ctx.fillStyle = color;
    ctx.fill();
  });

  // Right Mock Preview Card
  roundRect(ctx, 494, 98, 430, 504, 14);
  ctx.fillStyle = '#191917';
  ctx.fill();

  ctx.fillStyle = '#32B883';
  ctx.font = '700 14px "JetBrains Mono", monospace';
  ctx.fillText('02 / PRIVACY & STITCH PIPELINE', 524, 138);

  ctx.fillStyle = '#ECEAE4';
  ctx.font = '700 23px "Noto Sans CJK SC", "Microsoft YaHei", sans-serif';
  ctx.fillText('零钩子采样 + 原生剪贴板', 524, 176);

  const steps = [
    ['60Hz 坐标轮询', '不注入全局 DLL 钩子，杀毒软件零误报'],
    ['CF_HDROP 协议', '直接构造双空字节结尾 UTF-16 文件句柄'],
    ['EXIF 像素重编码', '一键剥离拍摄经纬度、光圈与序列号'],
  ];
  steps.forEach(([title, desc], idx) => {
    const y = 216 + idx * 116;
    roundRect(ctx, 524, y, 370, 92, 10);
    ctx.fillStyle = '#24282F';
    ctx.fill();
    ctx.strokeStyle = '#363C46';
    ctx.lineWidth = 1.5;
    ctx.stroke();

    ctx.fillStyle = '#ECEAE4';
    ctx.font = '700 17px "Noto Sans CJK SC", "Microsoft YaHei", sans-serif';
    ctx.fillText(title, 546, y + 36);

    ctx.fillStyle = '#A8A49B';
    ctx.font = '400 14px "Noto Sans CJK SC", "Microsoft YaHei", sans-serif';
    ctx.fillText(desc, 546, y + 66);
  });

  return canvas.toDataURL('image/png');
}

export function createDemoShowcaseItems(basketId) {
  const nowStr = new Date().toTimeString().slice(0, 8);
  const invoiceUrl = renderDemoInvoicePng({ stripped: false });
  const uiUrl = renderDemoUiMockupPng();

  return [
    {
      id: `demo-img-invoice-${Date.now()}-1`,
      basketId,
      kind: 'image',
      name: '出差电子发票截图.png',
      sourcePath: 'C:\\Users\\Creator\\Desktop\\12月差旅\\出差电子发票截图.png',
      stagedPath: 'C:\\Users\\Creator\\AppData\\Local\\ShakeShelf\\staged\\出差电子发票截图.png',
      sizeBytes: 384200,
      addedAt: nowStr,
      previewDataUrl: invoiceUrl,
      textPreview: null,
      exifStripped: false,
      dimensions: '960 × 600',
    },
    {
      id: `demo-img-ui-${Date.now()}-2`,
      basketId,
      kind: 'image',
      name: '产品UI改版设计稿.png',
      sourcePath: 'D:\\FigmaExports\\Q4Sprint\\产品UI改版设计稿.png',
      stagedPath: 'C:\\Users\\Creator\\AppData\\Local\\ShakeShelf\\staged\\产品UI改版设计稿.png',
      sizeBytes: 512840,
      addedAt: nowStr,
      previewDataUrl: uiUrl,
      textPreview: null,
      exifStripped: false,
      dimensions: '960 × 640',
    },
    {
      id: `demo-doc-report-${Date.now()}-3`,
      basketId,
      kind: 'document',
      name: 'Q4项目复盘汇报.docx',
      sourcePath: 'E:\\WorkDocs\\年度总结\\Q4项目复盘汇报.docx',
      stagedPath: 'C:\\Users\\Creator\\AppData\\Local\\ShakeShelf\\staged\\Q4项目复盘汇报.docx',
      sizeBytes: 1486920,
      addedAt: nowStr,
      previewDataUrl: null,
      textPreview: 'Q4 核心里程碑复盘：1. 桌面端安装包体积压缩至 4.8MB；2. 跨软件粘贴成功率达 100%。',
      exifStripped: false,
      dimensions: null,
    },
    {
      id: `demo-csv-expense-${Date.now()}-4`,
      basketId,
      kind: 'spreadsheet',
      name: '报销明细汇总表.csv',
      sourcePath: 'C:\\Users\\Creator\\Downloads\\财务模板\\报销明细汇总表.csv',
      stagedPath: 'C:\\Users\\Creator\\AppData\\Local\\ShakeShelf\\staged\\报销明细汇总表.csv',
      sizeBytes: 28640,
      addedAt: nowStr,
      previewDataUrl: null,
      textPreview: '日期,类目,金额,发票状态\n2026-12-28,高铁客票,553.00,已验真\n2026-12-29,差旅住宿,733.00,已验真',
      exifStripped: false,
      dimensions: null,
    },
    {
      id: `demo-txt-note-${Date.now()}-5`,
      basketId,
      kind: 'text',
      name: '客户收件地址与会议链接.txt',
      sourcePath: '剪贴板速记 · 随手贴',
      stagedPath: 'C:\\Users\\Creator\\AppData\\Local\\ShakeShelf\\staged\\客户收件地址与会议链接.txt',
      sizeBytes: 1240,
      addedAt: nowStr,
      previewDataUrl: null,
      textPreview:
        '收件人：林总监（产品评审组）\n评审会议号：腾讯会议 842-910-337\n备注：请将发票、汇总表与设计长图一并打包发群。',
      exifStripped: false,
      dimensions: null,
    },
  ];
}

function loadImageElement(dataUrl) {
  return new Promise((resolve, reject) => {
    const img = new Image();
    img.onload = () => resolve(img);
    img.onerror = (err) => reject(err);
    img.src = dataUrl;
  });
}

/**
 * Stitches 2+ image items vertically on an HTML5 Canvas with a 16px warm paper frame.
 */
export async function stitchImagesOnCanvas(imageItems) {
  const loaded = [];
  for (const item of imageItems) {
    if (item.previewDataUrl) {
      const img = await loadImageElement(item.previewDataUrl);
      loaded.push({ item, img });
    }
  }
  if (loaded.length < 2) {
    throw new Error('请至少放入或勾选 2 张图片后再执行无缝拼长图');
  }

  const PAD = 16;
  const GAP = 14;
  const targetInnerW = Math.min(1080, Math.max(...loaded.map((x) => x.img.naturalWidth || 800)));

  const scaledHeights = loaded.map(({ img }) => {
    const w = img.naturalWidth || 800;
    const h = img.naturalHeight || 600;
    return Math.round((h * targetInnerW) / w);
  });

  const totalW = targetInnerW + PAD * 2;
  const totalH =
    PAD * 2 + scaledHeights.reduce((acc, h) => acc + h, 0) + GAP * (loaded.length - 1);

  const canvas = document.createElement('canvas');
  canvas.width = totalW;
  canvas.height = totalH;
  const ctx = canvas.getContext('2d');

  // Warm Ivory Paper Mat
  ctx.fillStyle = '#FAF8F5';
  ctx.fillRect(0, 0, totalW, totalH);

  let curY = PAD;
  loaded.forEach(({ img }, idx) => {
    const drawH = scaledHeights[idx];
    ctx.fillStyle = '#FFFFFF';
    ctx.fillRect(PAD, curY, targetInnerW, drawH);
    ctx.drawImage(img, PAD, curY, targetInnerW, drawH);

    ctx.strokeStyle = '#DFD9CE';
    ctx.lineWidth = 1.5;
    ctx.strokeRect(PAD, curY, targetInnerW, drawH);

    curY += drawH + GAP;
  });

  const dataUrl = canvas.toDataURL('image/png');
  const approxBytes = Math.round((dataUrl.length * 3) / 4);
  return {
    dataUrl,
    width: totalW,
    height: totalH,
    sizeBytes: approxBytes,
  };
}

// ==========================================================================
// Pure-JS Standard PKZIP (STORE Method 0 + CRC32) for Real Browser ZIP Export
// ==========================================================================
const CRC_TABLE = (() => {
  const table = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) {
      c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    }
    table[n] = c >>> 0;
  }
  return table;
})();

function crc32Bytes(bytes) {
  let c = 0xffffffff;
  for (let i = 0; i < bytes.length; i++) {
    c = CRC_TABLE[(c ^ bytes[i]) & 0xff] ^ (c >>> 8);
  }
  return (c ^ 0xffffffff) >>> 0;
}

function dataUrlToUint8Array(dataUrl) {
  const comma = dataUrl.indexOf(',');
  const base64 = comma >= 0 ? dataUrl.slice(comma + 1) : dataUrl;
  const bin = atob(base64);
  const out = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) {
    out[i] = bin.charCodeAt(i);
  }
  return out;
}

export function buildRealZipBytes(items) {
  const encoder = new TextEncoder();
  const localChunks = [];
  const centralChunks = [];
  let offset = 0;

  items.forEach((item, idx) => {
    const safeName = (item.name || `item_${idx + 1}.txt`).replace(/[\\/]+/g, '_');
    const nameBytes = encoder.encode(safeName);

    let fileData;
    if (item.rawBytes instanceof Uint8Array) {
      fileData = item.rawBytes;
    } else if (item.previewDataUrl && item.previewDataUrl.startsWith('data:')) {
      fileData = dataUrlToUint8Array(item.previewDataUrl);
    } else {
      fileData = encoder.encode(
        item.textPreview || `ShakeShelf Staged File: ${item.name}\nSource: ${item.sourcePath}\n`
      );
    }

    const crc = crc32Bytes(fileData);
    const size = fileData.length;

    // Local File Header (30 bytes + filename)
    const localHeader = new Uint8Array(30 + nameBytes.length);
    const lv = new DataView(localHeader.buffer);
    lv.setUint32(0, 0x04034b50, true);
    lv.setUint16(4, 20, true);
    lv.setUint16(6, 0x0800, true); // UTF-8 filename flag
    lv.setUint16(8, 0, true); // STORE
    lv.setUint16(10, 0, true);
    lv.setUint16(12, 0, true);
    lv.setUint32(14, crc, true);
    lv.setUint32(18, size, true);
    lv.setUint32(22, size, true);
    lv.setUint16(26, nameBytes.length, true);
    lv.setUint16(28, 0, true);
    localHeader.set(nameBytes, 30);

    // Central Directory Header (46 bytes + filename)
    const centralHeader = new Uint8Array(46 + nameBytes.length);
    const cv = new DataView(centralHeader.buffer);
    cv.setUint32(0, 0x02014b50, true);
    cv.setUint16(4, 20, true);
    cv.setUint16(6, 20, true);
    cv.setUint16(8, 0x0800, true); // UTF-8 flag
    cv.setUint16(10, 0, true);
    cv.setUint16(12, 0, true);
    cv.setUint16(14, 0, true);
    cv.setUint32(16, crc, true);
    cv.setUint32(20, size, true);
    cv.setUint32(24, size, true);
    cv.setUint16(28, nameBytes.length, true);
    cv.setUint16(30, 0, true);
    cv.setUint16(32, 0, true);
    cv.setUint16(34, 0, true);
    cv.setUint16(36, 0, true);
    cv.setUint32(38, 0, true);
    cv.setUint32(42, offset, true);
    centralHeader.set(nameBytes, 46);

    localChunks.push(localHeader, fileData);
    centralChunks.push(centralHeader);
    offset += localHeader.length + fileData.length;
  });

  const centralSize = centralChunks.reduce((acc, c) => acc + c.length, 0);
  const eocd = new Uint8Array(22);
  const ev = new DataView(eocd.buffer);
  ev.setUint32(0, 0x06054b50, true);
  ev.setUint16(4, 0, true);
  ev.setUint16(6, 0, true);
  ev.setUint16(8, items.length, true);
  ev.setUint16(10, items.length, true);
  ev.setUint32(12, centralSize, true);
  ev.setUint32(16, offset, true);
  ev.setUint16(20, 0, true);

  const totalLen = offset + centralSize + 22;
  const result = new Uint8Array(totalLen);
  let pos = 0;
  for (const chunk of localChunks) {
    result.set(chunk, pos);
    pos += chunk.length;
  }
  for (const chunk of centralChunks) {
    result.set(chunk, pos);
    pos += chunk.length;
  }
  result.set(eocd, pos);
  return result;
}

export function triggerBlobDownload(filename, bytesOrBlob, mimeType = 'application/octet-stream') {
  const blob = bytesOrBlob instanceof Blob ? bytesOrBlob : new Blob([bytesOrBlob], { type: mimeType });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = filename;
  a.style.display = 'none';
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  setTimeout(() => URL.revokeObjectURL(url), 4000);
}
