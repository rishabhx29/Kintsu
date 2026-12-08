import {
  $,
  appShell,
  chooseButton,
  chooseLabel,
  clearSearch,
  emptyChoose,
  emptyState,
  filterAll,
  filterWords,
  gallery,
  galleryWrap,
  lightbox,
  noResults,
  searchInput,
  setStatus,
  statsEl,
} from './dom.js';
import {
  chooseFolder,
  indexFolder,
  listImages,
  onFolderDrop,
  revealImage,
  searchImages,
  toAssetUrl,
} from './ipc.js';

let isBusy = false;
let searchTimer = null;
let activeFilter = 'all'; // 'all' | 'words'
let currentReport = null;
let allItems = [];
let visibleItems = [];
let lightboxIndex = -1;

const TARGET_ROW_HEIGHT = 165;
const TILE_GAP = 6;

function setBusy(busy) {
  isBusy = busy;
  chooseButton.disabled = busy;
  emptyChoose.disabled = busy;
}

function updateStats() {
  if (!currentReport) {
    statsEl.textContent = 'no folder selected';
    return;
  }
  const total = allItems.length.toLocaleString();
  const withWords = currentReport.indexed.toLocaleString();
  statsEl.textContent = `${total} picture${allItems.length === 1 ? '' : 's'} · ${withWords} with words`;
}

function setFilter(filter) {
  activeFilter = filter;
  filterAll.classList.toggle('active', filter === 'all');
  filterWords.classList.toggle('active', filter === 'words');
  filterAll.setAttribute('aria-selected', String(filter === 'all'));
  filterWords.setAttribute('aria-selected', String(filter === 'words'));
}

function createMarkLayer(marks) {
  const layer = document.createElement('span');
  layer.className = 'marks';
  layer.setAttribute('aria-hidden', 'true');
  for (const mark of marks || []) {
    const left = Math.max(0, Math.min(1, Number(mark.x0)));
    const top = Math.max(0, Math.min(1, Number(mark.y0)));
    const right = Math.max(left, Math.min(1, Number(mark.x1)));
    const bottom = Math.max(top, Math.min(1, Number(mark.y1)));
    if (![left, top, right, bottom].every(Number.isFinite)) continue;
    const box = document.createElement('span');
    box.className = 'mark-box';
    box.style.left = `${left * 100}%`;
    box.style.top = `${top * 100}%`;
    box.style.width = `${Math.max(0.5, (right - left) * 100)}%`;
    box.style.height = `${Math.max(0.5, (bottom - top) * 100)}%`;
    layer.append(box);
  }
  return layer;
}

function renderHighlightedText(container, text, query) {
  container.replaceChildren();
  if (!text) {
    container.textContent = 'No readable text found in this image.';
    return;
  }
  const terms = query
    .trim()
    .split(/\s+/)
    .filter(Boolean)
    .map((t) => t.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'));
  if (!terms.length) {
    container.textContent = text;
    return;
  }
  const regex = new RegExp(`(${terms.join('|')})`, 'gi');
  let last = 0;
  for (const match of text.matchAll(regex)) {
    const idx = match.index ?? 0;
    if (idx > last) {
      container.append(document.createTextNode(text.slice(last, idx)));
    }
    const mark = document.createElement('mark');
    mark.textContent = match[0];
    container.append(mark);
    last = idx + match[0].length;
  }
  if (last < text.length) {
    container.append(document.createTextNode(text.slice(last)));
  }
}

function createTile(item, index, width, height) {
  const tile = document.createElement('div');
  tile.className = 'tile';
  tile.tabIndex = 0;
  tile.role = 'button';
  tile.ariaLabel = item.name;
  tile.style.width = `${Math.floor(width)}px`;
  tile.style.height = `${Math.round(height)}px`;

  const img = document.createElement('img');
  img.loading = 'lazy';
  img.alt = item.name;
  img.src = toAssetUrl(item.path);
  img.addEventListener('error', () => {
    const fallback = document.createElement('div');
    fallback.className = 'tile-fallback';
    fallback.textContent = item.name;
    img.replaceWith(fallback);
  });

  const overlay = document.createElement('div');
  overlay.className = 'tile-overlay';

  const caption = document.createElement('div');
  caption.className = 'tile-caption';

  const name = document.createElement('span');
  name.className = 'tile-name';
  name.textContent = item.name;

  caption.append(name);
  if (item.snippet) {
    const snippet = document.createElement('span');
    snippet.className = 'tile-snippet';
    snippet.textContent = item.snippet;
    caption.append(snippet);
  }

  const reveal = document.createElement('button');
  reveal.className = 'tile-reveal';
  reveal.type = 'button';
  reveal.textContent = 'Show file';
  reveal.addEventListener('click', (event) => {
    event.stopPropagation();
    revealImage(item.path).catch((error) => setStatus(String(error), 'error'));
  });

  overlay.append(caption, reveal);
  tile.append(img);
  if (item.marks?.length) {
    tile.append(createMarkLayer(item.marks));
  }
  tile.append(overlay);

  const open = () => openLightbox(index);
  tile.addEventListener('click', open);
  tile.addEventListener('keydown', (event) => {
    if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      open();
    }
  });

  return tile;
}

function layoutGallery() {
  gallery.replaceChildren();
  if (!currentReport) {
    gallery.hidden = true;
    noResults.hidden = true;
    emptyState.hidden = false;
    return;
  }

  emptyState.hidden = true;
  if (!visibleItems.length) {
    gallery.hidden = true;
    noResults.hidden = false;
    noResults.textContent = searchInput.value.trim()
      ? 'No images match those words.'
      : activeFilter === 'words'
        ? 'No images with readable text in this folder.'
        : 'No supported images found in this folder.';
    return;
  }

  noResults.hidden = true;
  gallery.hidden = false;

  const containerWidth = Math.max(320, galleryWrap.clientWidth || window.innerWidth - 36);
  const rows = [];
  let row = [];
  let ratioSum = 0;

  for (let i = 0; i < visibleItems.length; i++) {
    const item = visibleItems[i];
    const rawRatio = item.width && item.height ? item.width / item.height : 1.5;
    const ratio = Math.min(4.5, Math.max(0.35, rawRatio));
    row.push({ item, index: i, ratio });
    ratioSum += ratio;

    const totalGap = TILE_GAP * (row.length - 1);
    const projectedWidth = ratioSum * TARGET_ROW_HEIGHT + totalGap;
    if (projectedWidth >= containerWidth) {
      const exactHeight = Math.max(96, (containerWidth - totalGap) / ratioSum);
      rows.push({ items: row, height: exactHeight, justified: true });
      row = [];
      ratioSum = 0;
    }
  }

  if (row.length) {
    const totalGap = TILE_GAP * (row.length - 1);
    const maxSingleWidth = containerWidth - totalGap;
    const height = Math.min(TARGET_ROW_HEIGHT, maxSingleWidth / ratioSum);
    rows.push({ items: row, height, justified: false });
  }

  for (const r of rows) {
    const rowEl = document.createElement('div');
    rowEl.className = 'gallery-row';
    const totalGap = TILE_GAP * (r.items.length - 1);
    let usedWidth = 0;

    r.items.forEach((entry, idx) => {
      let w = entry.ratio * r.height;
      if (r.justified && idx === r.items.length - 1) {
        w = Math.max(40, containerWidth - totalGap - usedWidth);
      }
      usedWidth += Math.floor(w);
      rowEl.append(createTile(entry.item, entry.index, w, r.height));
    });

    gallery.append(rowEl);
  }
}

function openLightbox(index) {
  const item = visibleItems[index];
  if (!item) return;
  lightboxIndex = index;

  const picture = $('#lb-picture');
  picture.querySelector('.marks')?.remove();
  $('#lb-img').src = toAssetUrl(item.path);
  $('#lb-img').alt = item.name;
  if (item.marks?.length) {
    picture.append(createMarkLayer(item.marks));
  }
  $('#lb-title').textContent = item.name;
  $('#lb-dims').textContent =
    item.width && item.height ? `${item.width} × ${item.height} px` : 'Dimensions unavailable';
  $('#lb-path').textContent = item.path;
  renderHighlightedText($('#lb-text'), item.text, searchInput.value);
  $('#lb-copy').disabled = !item.text;
  $('#lb-copy').textContent = 'Copy text';
  lightbox.hidden = false;
  $('#lb-close').focus();
}

function closeLightbox() {
  lightbox.hidden = true;
  lightboxIndex = -1;
}

async function applyView() {
  if (!currentReport) return;
  const query = searchInput.value.trim();
  clearSearch.hidden = !searchInput.value;

  if (!query) {
    try {
      visibleItems =
        activeFilter === 'words'
          ? await listImages(true)
          : allItems;
      setStatus('');
      layoutGallery();
    } catch (error) {
      setStatus(String(error), 'error');
    }
    return;
  }

  setStatus('searching…', 'working');
  try {
    const hits = await searchImages(query);
    visibleItems = activeFilter === 'words' ? hits.filter((h) => h.has_text) : hits;
    setStatus(
      visibleItems.length
        ? `${visibleItems.length} match${visibleItems.length === 1 ? '' : 'es'}`
        : ''
    );
    layoutGallery();
  } catch (error) {
    setStatus(String(error), 'error');
  }
}

async function indexPath(path) {
  if (!path || isBusy) return;
  setBusy(true);
  setStatus('reading images…', 'working');

  try {
    const result = await indexFolder(path);
    currentReport = result.report;
    allItems = result.items || [];
    visibleItems = activeFilter === 'words' ? allItems.filter((item) => item.has_text) : allItems;

    const folderLabel = path.split(/[\\/]/).filter(Boolean).pop() || path;
    chooseLabel.textContent = folderLabel;
    chooseButton.title = result.report.folder || path;
    updateStats();

    searchInput.value = '';
    clearSearch.hidden = true;
    searchInput.disabled = allItems.length === 0;

    if (result.report.scanned === 0) {
      setStatus('no supported images found');
    } else if (result.report.failed > 0 && allItems.length === 0) {
      setStatus('could not read images in this folder', 'error');
    } else {
      setStatus('');
      searchInput.focus();
    }

    layoutGallery();
  } catch (error) {
    setStatus(String(error), 'error');
  } finally {
    setBusy(false);
  }
}

async function choose() {
  if (isBusy) return;
  try {
    const path = await chooseFolder();
    if (!path) return;
    await indexPath(path);
  } catch (error) {
    setStatus(String(error), 'error');
  }
}

chooseButton.addEventListener('click', choose);
emptyChoose.addEventListener('click', choose);

filterAll.addEventListener('click', () => {
  setFilter('all');
  applyView();
});

filterWords.addEventListener('click', () => {
  setFilter('words');
  applyView();
});

searchInput.addEventListener('input', () => {
  clearTimeout(searchTimer);
  clearSearch.hidden = !searchInput.value;
  searchTimer = setTimeout(applyView, 100);
});

searchInput.addEventListener('keydown', (event) => {
  if (event.key === 'Enter') {
    clearTimeout(searchTimer);
    applyView();
  } else if (event.key === 'Escape' && searchInput.value) {
    searchInput.value = '';
    applyView();
  }
});

clearSearch.addEventListener('click', () => {
  searchInput.value = '';
  applyView();
  searchInput.focus();
});

$('#lb-close').addEventListener('click', closeLightbox);
$('#lb-backdrop').addEventListener('click', closeLightbox);

$('#lb-reveal').addEventListener('click', () => {
  const item = visibleItems[lightboxIndex];
  if (item) {
    revealImage(item.path).catch((error) => setStatus(String(error), 'error'));
  }
});

$('#lb-copy').addEventListener('click', async () => {
  const item = visibleItems[lightboxIndex];
  if (!item?.text) return;
  try {
    await navigator.clipboard.writeText(item.text);
    $('#lb-copy').textContent = 'Copied';
  } catch (error) {
    setStatus(String(error), 'error');
  }
});

document.addEventListener('keydown', (event) => {
  if (lightbox.hidden) return;
  if (event.key === 'Escape') {
    closeLightbox();
  } else if (event.key === 'ArrowRight' && lightboxIndex < visibleItems.length - 1) {
    openLightbox(lightboxIndex + 1);
  } else if (event.key === 'ArrowLeft' && lightboxIndex > 0) {
    openLightbox(lightboxIndex - 1);
  }
});

const ro = new ResizeObserver(() => {
  if (currentReport && visibleItems.length) {
    layoutGallery();
  }
});
ro.observe(galleryWrap);

onFolderDrop((event) => {
  const { type, paths } = event.payload || {};
  if (type === 'enter' || type === 'over') {
    appShell.classList.add('dragging');
  } else if (type === 'leave') {
    appShell.classList.remove('dragging');
  } else if (type === 'drop') {
    appShell.classList.remove('dragging');
    if (paths?.length) {
      indexPath(paths[0]);
    }
  }
}).catch(() => {});
