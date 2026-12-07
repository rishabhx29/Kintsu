import { $, dropzone, setStatus } from './dom.js';
import { chooseScreenshot, readScreenshot } from './ipc.js';
import { showResult } from './result.js';
import { copyText } from './clipboard.js';

async function process(path){if(!path)return;setStatus('Reading screenshot…','working');try{showResult(path,await readScreenshot(path));setStatus('');}catch(error){setStatus(String(error),'error');}}
async function choose(){try{await process(await chooseScreenshot());}catch(error){setStatus(String(error),'error');}}
$('#choose-button').addEventListener('click',(event)=>{event.stopPropagation();choose();});dropzone.addEventListener('click',choose);dropzone.addEventListener('keydown',(event)=>{if(event.key==='Enter'||event.key===' '){event.preventDefault();choose();}});['dragenter','dragover'].forEach(type=>dropzone.addEventListener(type,event=>{event.preventDefault();dropzone.classList.add('dragging');}));['dragleave','drop'].forEach(type=>dropzone.addEventListener(type,event=>{event.preventDefault();dropzone.classList.remove('dragging');}));dropzone.addEventListener('drop',event=>process(event.dataTransfer.files[0]?.path));$('#copy-button').addEventListener('click',copyText);$('#read-another').addEventListener('click',choose);
