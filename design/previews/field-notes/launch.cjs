const {app,BrowserWindow}=require('electron');
const path=require('node:path');
app.setPath('userData',path.join(app.getPath('appData'),'Blaze Valley Field Notes Preview'));
app.whenReady().then(()=>{
 const win=new BrowserWindow({width:1440,height:900,autoHideMenuBar:true,backgroundColor:'#201c13'});
 win.loadFile(path.join(__dirname,'review.html'),{hash:'badges'});
});
app.on('window-all-closed',()=>app.quit());
