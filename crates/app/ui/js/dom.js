export const $ = (selector) => document.querySelector(selector);
export const dropzone = $('#dropzone'); export const result = $('#result'); export const status = $('#status');
export function setStatus(message = '', kind = '') { status.textContent = message; status.dataset.kind = kind; }
