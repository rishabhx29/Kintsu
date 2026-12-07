function getInvoke() {
  const invoke = window.__TAURI__?.core?.invoke;
  if (typeof invoke !== 'function') {
    throw new Error('Kintsu desktop bridge is unavailable.');
  }
  return invoke;
}

export const chooseFolder = () => getInvoke()('choose_folder');
export const indexFolder = (path) => getInvoke()('index_folder', { path });
export const searchImages = (query) => getInvoke()('search', { query });
export const revealImage = (path) => getInvoke()('reveal_image', { path });

export async function onFolderDrop(handler) {
  const getCurrentWebview = window.__TAURI__?.webview?.getCurrentWebview;
  if (typeof getCurrentWebview !== 'function') return () => {};
  return getCurrentWebview().onDragDropEvent(handler);
}
