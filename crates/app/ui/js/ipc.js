const { invoke } = window.__TAURI__.core;
export const chooseScreenshot = () => invoke('choose_screenshot');
export const readScreenshot = (path) => invoke('read_screenshot', { path });
export const chooseFolder = () => invoke('choose_folder');
export const indexFolder = (path) => invoke('index_folder', { path });
export const searchImages = (query) => invoke('search', { query });
export const revealImage = (path) => invoke('reveal_image', { path });
