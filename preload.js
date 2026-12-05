const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('weyvDesktop', {
  isDesktopWidget: true,
  platform: process.platform,
  spotifyLogin: (clientId) => ipcRenderer.invoke('spotify:login', clientId),
  spotifyDisconnect: () => ipcRenderer.invoke('spotify:disconnect'),
  spotifyGetLibrary: () => ipcRenderer.invoke('spotify:getLibrary'),
  spotifyPlayUri: (uri, isContext) => ipcRenderer.invoke('spotify:playUri', uri, isContext),
  getDiagnostics: () => ipcRenderer.invoke('diag:get'),
  openLogFolder: () => ipcRenderer.send('diag:openLog'),
  openExternal: (url) => ipcRenderer.send('shell:openExternal', url),
  onSpotifyStatus: (cb) => ipcRenderer.on('spotify:status', (_e, data) => cb(data)),
  onMediaUpdate: (cb) => ipcRenderer.on('media:update', (_e, data) => cb(data)),
  onMediaCover: (cb) => ipcRenderer.on('media:cover', (_e, data) => cb(data)),
  onLyricsUpdate: (cb) => ipcRenderer.on('lyrics:update', (_e, data) => cb(data)),
  onLyricsOffset: (cb) => ipcRenderer.on('lyrics:offset', (_e, data) => cb(data)),
  onWidgetState: (cb) => ipcRenderer.on('widget:state', (_e, data) => cb(data)),
  sendMediaCommand: (cmd) => ipcRenderer.send('media:command', cmd),
  setWidgetMode: (mode) => ipcRenderer.send('widget:setMode', mode),
  setClickThrough: (enabled) => ipcRenderer.send('widget:setClickThrough', enabled),
  hideToTray: () => ipcRenderer.send('widget:hide'),
  quitApp: () => ipcRenderer.send('widget:quit')
});
