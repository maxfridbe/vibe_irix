// Fetch only when requested. Watch each request in Network Monitor.
let controller;
async function load() {
  controller?.abort(); controller=new AbortController();
  app.modifyLabel('status').setText('Loading…').endModify();
  try {
    const response=await fetch(app.getValue('url'),{signal:controller.signal});
    const text=await response.text();
    app.modifyLabel('status').setText('HTTP '+response.status).endModify();
    app.modifyLabel('body').setText(text.slice(0,12000)).endModify();
  } catch(error) { app.modifyLabel('status').setText(String(error)).endModify(); }
}
app.startWindow('network',{title:'Fetch — vnet0',width:680,height:500})
  .fileBar('https://example.com',undefined,{id:'url',text:'URL:',onClick:load})
  .startRow().button('Fetch',load).button('Cancel',()=>controller?.abort()).endRow()
  .addLabel('status','Enter an HTTP/HTTPS URL, then Fetch. No page scripts are executed.')
  .startScroll().addLabel('body','Response text appears here.').endScroll()
  .onClose(()=>controller?.abort())
.endWindow();
