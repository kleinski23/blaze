const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('orchardDesktop', {
  openAssetTool: tool => ipcRenderer.invoke('asset-tool:open', tool),
  onCommandsShortcut: listener => { ipcRenderer.on('workspace:commands', () => listener()); },
  publishTown: town => ipcRenderer.invoke('town:publish', town),
  saveOutfit: parts => ipcRenderer.invoke('outfit:save', parts),
  tripoInbox: {
    list: () => ipcRenderer.invoke('tripo-inbox:list'),
    read: id => ipcRenderer.invoke('tripo-inbox:read', id),
    location: id => ipcRenderer.invoke('tripo-inbox:location', id),
    onChange: listener => { ipcRenderer.on('tripo-inbox:changed', (_event, message) => listener(message)); },
  },
  agents: {
    chats: () => ipcRenderer.invoke('agent:chats'),
    createChat: engine => ipcRenderer.invoke('agent:chat-create', engine),
    sendChat: (id, prompt, internal, attachment) => ipcRenderer.invoke('agent:chat-send', id, prompt, internal, attachment),
    chooseImage: () => ipcRenderer.invoke('agent:choose-image'),
    stopChat: () => ipcRenderer.invoke('agent:chat-stop'),
    decideChat: (id, allowed) => ipcRenderer.invoke('agent:chat-approval', id, allowed),
    saveView: image => ipcRenderer.invoke('agent:save-view', image),
    workspaceImage: relative => ipcRenderer.invoke('agent:workspace-image', relative),
    onChatUpdate: listener => { ipcRenderer.on('agent:chat-update', (_event, data) => listener(data)); },
    list: () => ipcRenderer.invoke('agent:list'),
    start: (engine, size) => ipcRenderer.invoke('agent:start', engine, size),
    write: input => ipcRenderer.invoke('agent:write', input),
    resize: size => ipcRenderer.invoke('agent:resize', size),
    stop: () => ipcRenderer.invoke('agent:stop'),
    onData: listener => { ipcRenderer.on('agent:data', (_event, data) => listener(data)); },
    onExit: listener => { ipcRenderer.on('agent:exit', (_event, code) => listener(code)); },
  },
});
