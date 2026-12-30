const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('orchardTown', {
  read: () => ipcRenderer.invoke('town:read'),
  save: town => ipcRenderer.invoke('town:save', town),
  done: () => ipcRenderer.invoke('town:done'),
});
