function getTauriCore() {
  const core = window.__TAURI__?.core;
  if (typeof core?.invoke !== 'function') {
    throw new Error('Kintsu desktop bridge is unavailable.');
  }
  return core;
}

export const chooseFolder = () => getTauriCore().invoke('choose_folder');
export const indexFolder = (path) => getTauriCore().invoke('index_folder', { path });
export const listImages = (onlyWithText = false) =>
  getTauriCore().invoke('list_images', { onlyWithText });
export const searchImages = (query) => getTauriCore().invoke('search', { query });
export const revealImage = (path) => getTauriCore().invoke('reveal_image', { path });

export function toAssetUrl(path) {
  const convertFileSrc = window.__TAURI__?.core?.convertFileSrc;
  return typeof convertFileSrc === 'function' ? convertFileSrc(path) : path;
}

export async function onFolderDrop(handler) {
  const getCurrentWebview = window.__TAURI__?.webview?.getCurrentWebview;
  if (typeof getCurrentWebview !== 'function') return () => {};
  return getCurrentWebview().onDragDropEvent(handler);
}
