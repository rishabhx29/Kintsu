const { invoke } = window.__TAURI__.core;
export const chooseScreenshot = () => invoke('choose_screenshot');
export const readScreenshot = (path) => invoke('read_screenshot', { path });
