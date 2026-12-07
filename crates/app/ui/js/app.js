import {
  $,
  chooseAnother,
  chooseButton,
  dropzone,
  searchPanel,
  setStatus,
  workbench,
} from './dom.js';
import {
  chooseFolder,
  indexFolder,
  onFolderDrop,
  revealImage,
  searchImages,
} from './ipc.js';

let isBusy = false;
let searchTimer = null;

function setBusy(busy) {
  isBusy = busy;
  chooseButton.disabled = busy;
  chooseAnother.disabled = busy;
}

function renderHits(hits) {
  const root = $('#search-results');
  root.replaceChildren();
  if (!hits.length) {
    const empty = document.createElement('p');
    empty.className = 'search-empty';
    empty.textContent = 'No indexed image contains those words.';
    root.append(empty);
    return;
  }

  for (const hit of hits) {
    const row = document.createElement('article');
    row.className = 'search-hit';

    const body = document.createElement('div');
    body.className = 'search-hit-body';

    const title = document.createElement('strong');
    title.textContent = hit.name;
    title.title = hit.path;

    const snippet = document.createElement('span');
    snippet.textContent = hit.snippet;

    const reveal = document.createElement('button');
    reveal.className = 'reveal-button';
    reveal.type = 'button';
    reveal.textContent = 'Show file';
    reveal.addEventListener('click', () => {
      revealImage(hit.path).catch((error) => setStatus(String(error), 'error'));
    });

    body.append(title, snippet);
    row.append(body, reveal);
    root.append(row);
  }
}

async function runSearch(query) {
  const trimmed = query.trim();
  const root = $('#search-results');
  if (!trimmed) {
    root.replaceChildren();
    setStatus('');
    return;
  }

  setStatus('Searching local index…', 'working');
  try {
    const hits = await searchImages(trimmed);
    renderHits(hits);
    setStatus(
      hits.length ? `${hits.length} matching image${hits.length === 1 ? '' : 's'}.` : ''
    );
  } catch (error) {
    setStatus(String(error), 'error');
  }
}

async function indexPath(path) {
  if (!path || isBusy) return;
  setBusy(true);
  setStatus('Reading images in this folder…', 'working');

  try {
    const report = await indexFolder(path);
    const folderLabel = path.split(/[\\/]/).filter(Boolean).pop() || path;

    $('#folder-name').textContent = folderLabel;
    $('#folder-name').title = report.folder || path;
    $('#index-meta').textContent =
      `${report.indexed} indexed from ${report.scanned} scanned` +
      ` · ${report.skipped} without text · ${report.failed} unreadable`;

    const input = $('#search-input');
    input.value = '';
    $('#search-results').replaceChildren();

    if (report.scanned === 0) {
      dropzone.hidden = false;
      searchPanel.hidden = true;
      workbench.dataset.indexed = 'false';
      setStatus('No supported images (PNG, JPG, WEBP, BMP, GIF, TIFF) found in that folder.');
      return;
    }

    dropzone.hidden = true;
    searchPanel.hidden = false;
    workbench.dataset.indexed = 'true';

    if (report.indexed === 0) {
      input.disabled = true;
      setStatus(
        report.failed > 0 && report.skipped === 0
          ? 'Could not read text from the images in this folder.'
          : 'No readable text was found in these images.'
      );
      return;
    }

    input.disabled = false;
    setStatus('Ready to search.');
    input.focus();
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

chooseButton.addEventListener('click', (event) => {
  event.stopPropagation();
  choose();
});

dropzone.addEventListener('click', choose);
chooseAnother.addEventListener('click', choose);

$('#search-form').addEventListener('submit', (event) => {
  event.preventDefault();
  clearTimeout(searchTimer);
  runSearch($('#search-input').value);
});

$('#search-input').addEventListener('input', (event) => {
  clearTimeout(searchTimer);
  const value = event.target.value;
  if (!value.trim()) {
    $('#search-results').replaceChildren();
    setStatus('');
    return;
  }
  searchTimer = setTimeout(() => runSearch(value), 120);
});

onFolderDrop((event) => {
  const { type, paths } = event.payload || {};
  if (type === 'enter' || type === 'over') {
    dropzone.classList.add('dragging');
  } else if (type === 'leave') {
    dropzone.classList.remove('dragging');
  } else if (type === 'drop') {
    dropzone.classList.remove('dragging');
    if (paths?.length) {
      indexPath(paths[0]);
    }
  }
}).catch(() => {});
