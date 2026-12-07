export const $ = (selector) => document.querySelector(selector);
export const workbench = $('#workbench');
export const dropzone = $('#dropzone');
export const searchPanel = $('#search-panel');
export const chooseButton = $('#choose-button');
export const chooseAnother = $('#choose-another');
export const status = $('#status');

export function setStatus(message = '', kind = '') {
  status.textContent = message;
  status.dataset.kind = kind;
}
