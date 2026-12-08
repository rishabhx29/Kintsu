export const $ = (selector) => document.querySelector(selector);
export const appShell = $('.app-shell');
export const chooseButton = $('#choose-button');
export const chooseLabel = $('#choose-label');
export const emptyState = $('#empty-state');
export const emptyChoose = $('#empty-choose');
export const galleryWrap = $('#gallery-wrap');
export const gallery = $('#gallery');
export const noResults = $('#no-results');
export const searchInput = $('#search-input');
export const clearSearch = $('#clear-search');
export const statsEl = $('#stats');
export const statusEl = $('#status');
export const filterAll = $('#filter-all');
export const filterWords = $('#filter-words');
export const lightbox = $('#lightbox');

export function setStatus(message = '', kind = '') {
  statusEl.textContent = message;
  statusEl.dataset.kind = kind;
}
