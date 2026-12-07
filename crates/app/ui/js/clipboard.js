import { state } from './state.js';
import { setStatus } from './dom.js';
export async function copyText(){if(!state.text)return;await navigator.clipboard.writeText(state.text);setStatus('Text copied to clipboard.');}
