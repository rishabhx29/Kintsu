import { $, result } from './dom.js';
import { state } from './state.js';
export function showResult(path, recognition) { state.path=path;state.text=recognition.text;$('#file-name').textContent=path.split(/[\\/]/).pop();$('#result-meta').textContent=recognition.lines.length?`${recognition.lines.length} lines read locally with Windows OCR`:'No visible text found in this screenshot.';$('#result-text').textContent=recognition.text || 'No readable text found.';result.hidden=false;result.scrollIntoView({behavior:'smooth',block:'nearest'}); }
