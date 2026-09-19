// Private bridge state; scripts use the irix API below.
const __bridge = (() => {
  const windows = new Map();
  let nextWindow = 1;
  let callbacks = new Map();
  let logs = [];
  let commands = [];
  const instances = new WeakMap(); let nextInstance=1;
  function encode(node, windowId, depth = 0, path = "root", interactive = true) {
    if (!node || depth > 24) throw new Error('Invalid or deeply nested layout');
    if(!instances.has(node)) instances.set(node,nextInstance++);
    const instance=instances.get(node);
    const id = String(node.id ?? `@widget-${instance}`);
    interactive = interactive && node.visible!==false && node.enabled!==false;
    const result = {...node, id, instance};
    if(node.type==='canvas' && typeof node.onPaint==='function')result.drawing=__canvas.paint(node);
    for (const event of ['onClick', 'onChange','onInput']) {
      if (interactive && (typeof node[event] === 'function' || (event === 'onChange' && ['textfield','checkbox','slider','scrollwheel','filebar'].includes(node.type)))) {
        const key = `${windowId}:${id}:${instance}:${event}`;
        callbacks.set(key, {node, event, fn:node[event]});
        result[event] = key;
      }
    }
    if (node.children) result.children = node.children.map((n,i) => encode(n, windowId, depth + 1, `${path}.${i}`, interactive));
    return result;
  }
  return {
    create(options = {}) {
      if (windows.size >= 16) throw new Error('At most 16 script windows');
      const window = {
        id: nextWindow++, closed:false, title: options.title ?? 'TypeScript',
        width: options.width ?? 520, height: options.height ?? 360,
        content: options.content ?? {type: 'column', children: []},
        ownerInternal:options.owner,
        onResize: options.onResize, onClose: options.onClose,
        onBeforeClose:options.onBeforeClose, onMove:options.onMove,
        onFocus:options.onFocus,onBlur:options.onBlur,onStateChange:options.onStateChange,
        state:{x:options.x??0,y:options.y??0,width:options.width??520,height:options.height??360,state:'normal',visible:options.visible??true,focused:false,desk:options.desk??0,sticky:options.sticky??false},
        request(action,options={}) { if(action==='configure' && options.owner!==undefined)this.ownerInternal=options.owner; if(commands.length>=256)throw Error('Window command limit');commands.push({window:this.id,action,options}); },
        setContent(content) { this.content = content; },
        setTitle(title) { this.title = String(title); },
        close() { if(this.closed)return; if(typeof this.onBeforeClose==='function' && this.onBeforeClose()===false)return; this.closed=true; windows.delete(this.id);for(const child of [...windows.values()])if(child.ownerInternal===this.id){child.onBeforeClose=null;child.close();}if(typeof this.onClose==='function')this.onClose(); },
      };
      windows.set(window.id, window);
      const configuration={};
      for(const key of ['x','y','visible','resizable','minSize','maxSize','desk','sticky','owner','modal'])if(options[key]!==undefined)configuration[key]=options[key];
      if(Object.keys(configuration).length)window.request('configure',configuration);
      return window;
    },
    dispatch(event) {
      const window = windows.get(event.window);
      if (!window) return;
      if (event.type === 'resize') {

        if (typeof window.onResize === 'function') window.onResize({width:event.width, height:event.height});
      } else if(event.type==='closerequest') {
        window.close();
      } else if(event.type==='windowstate') {
        const old=window.state, state=window.state=event.value;
        if(Number.isFinite(state.width))window.width=state.width;
        if(Number.isFinite(state.height))window.height=state.height;
        if((old.x!==state.x || old.y!==state.y) && typeof window.onMove==='function')window.onMove(state);
        if(old.focused!==state.focused) {const fn=state.focused?window.onFocus:window.onBlur;if(typeof fn==='function')fn(state);}
        if(typeof window.onStateChange==='function')window.onStateChange(state);
      } else if (event.type === 'close') {
        window.closed=true;
        windows.delete(window.id);
        if (typeof window.onClose === 'function') window.onClose();
      } else {
        const callback = callbacks.get(event.callback);
        if (callback) {
          if (callback.event === 'onChange') callback.node.value=event.value;
          if(callback.event==='onInput' && event.value.type==='resize'){callback.node.canvasWidth=event.value.width;callback.node.canvasHeight=event.value.height;}
          if (typeof callback.fn === 'function') callback.fn(event.value);
        }
      }
    },
    snapshot() {
      callbacks = new Map();
      const result = {pending:__canvas.pending,commands:commands.splice(0),windows: [...windows.values()].map(w => ({id:w.id, title:w.title, width:w.width, height:w.height, widthRevision:w.widthRevision??0, heightRevision:w.heightRevision??0, content:encode(w.content,w.id)})), logs};
      logs = [];
      return JSON.stringify(result);
    },
    log(...args) { if (logs.length < 100) logs.push(args.map(String).join(' ').slice(0,4000)); },
  };
})();
const irix = Object.freeze({
  wasm: __wasm,
  resources,
  createWindow: options => __bridge.create(options),
  row: (children, options = {}) => ({type:'row', ...options, children}),
  column: (children, options = {}) => ({type:'column', ...options, children}),
});
const console = Object.freeze({log:__bridge.log, error:__bridge.log, warn:__bridge.log});

// Fluent construction facade over the same retained-window protocol.
const app = (() => {
  const named = new Map();
  const controls = new Map();
  let active = null;
  let stack = [];
  let insertion = null;
  const requireWindow = () => { if (!active) throw new Error('Call app.startWindow(id, options) first'); };
  const add = node => { requireWindow(); stack[stack.length-1].children.push(node); return api; };
  const start = (type, options) => { const node={...options,type,children:[]}; add(node); stack.push(node); return api; };
  const end = type => {
    requireWindow();
    if (stack.length < 2 || stack[stack.length-1].type !== type) throw new Error(`Unbalanced ${type} layout`);
    stack.pop(); return api;
  };
  const locate=(id,windowId)=>__widgetTree.locate(named,id,windowId);
  const findControl=(id,windowId)=>locate(id,windowId).node;
  const applyInsertion=(target,items,place)=>{
    if(place==='append' || place==='prepend') __widgetTree.append(target,items,place==='prepend');
    else __widgetTree.insert(target,items,place==='after');
  };
  const insert=(id,items,windowId,place)=> {
    if(active) throw new Error('Finish construction before inserting widgets');
    const target=locate(id,windowId);
    if(items!==undefined) {applyInsertion(target,items,place);return api;}
    if(!target.parent && ['before','after'].includes(place)) throw new Error('Cannot insert beside the window root');
    insertion={target,place};active=target.window;stack=[{type:'column',children:[]}];
    return api;
  };
  const modify = (id, type, windowId, isWindow=false) => {
    const target=isWindow ? null : locate(id,windowId);
    const node=isWindow ? named.get(id) : target.node;
    if(!node || node.closed) throw new Error(`Window ${id} is not open`);
    if(type && node.type!==type) throw new Error(`Control ${id} is not a ${type}`);
    const patch={}; let ended=false, remove=false, structural=null;
    const check=()=> {if(ended) throw new Error('Modification already ended');};
    const builder={endModify() {
      check();
      if(!isWindow) {
        __widgetTree.attached(target.window,node);
        const before={...node};
        try {
          Object.assign(node,patch);
          __widgetTree.validate(target.window.content);
          if(remove) __widgetTree.remove(target);
          else if(structural) structural();
        } catch(error) {
          for(const key of Object.keys(patch)) {if(key in before)node[key]=before[key];else delete node[key];}
          throw error;
        }
      }
      ended=true;
      if ('value' in patch) node.valueRevision=(node.valueRevision??0)+1;
      if(isWindow) {
        if('width' in patch) node.widthRevision=(node.widthRevision??0)+1;
        if('height' in patch) node.heightRevision=(node.heightRevision??0)+1;
      }
      if(isWindow) {
        const configuration={};
        for(const key of ['x','y','visible','resizable','minSize','maxSize','desk','sticky','owner','modal'])if(key in patch)configuration[key]=key==='owner'?(patch[key]===null?0:named.get(patch[key])?.id??(()=>{throw Error('Unknown owner window')})()):patch[key];
        if(Object.keys(configuration).length)node.request('configure',configuration);
        Object.assign(node,patch);
        if(structural)structural();
      }
      return api;
    }};
    const fields=isWindow ? ['title','width','height','content','onResize','onClose','onBeforeClose','onMove','onFocus','onBlur','onStateChange','x','y','visible','resizable','minSize','maxSize','desk','sticky','owner','modal']
      : ['text','source','value','enabled','visible','width','height','gap','padding','horizontal','aspectRatio','min','max','onClick','onChange','onInput','onPaint','props'];
    if(!isWindow && ['row','column','scroll','menubar','menu'].includes(node.type)) fields.push('children');
    for(const field of fields) {
      const method='set'+field[0].toUpperCase()+field.slice(1);
      builder[method]=value=> {
        check();
        let key=field;
        if(node.type==='textfield' && field==='text') key='value';
        if(['title','text'].includes(key) || (node.type==='textfield' && key==='value')) value=String(value);
        if(key==='enabled' || key==='visible') value=!!value;
        if(key.startsWith('on') && value!==null && typeof value!=='function') throw new Error(`${method} expects a function or null`);
        patch[key]=value; return builder;
      };
    }
    if(isWindow) {
      builder.setPosition=(x,y)=>builder.setX(x).setY(y);
      builder.setSize=(width,height)=>builder.setWidth(width).setHeight(height);
      builder.setMinSize=(width,height)=>builder.setMinSizeArray([width,height]);
      builder.setMaxSize=(width,height)=>builder.setMaxSizeArray([width,height]);
      // Keep size-pair setters convenient while storing a single native option.
      builder.setMinSizeArray=value=>{check();patch.minSize=value;return builder;};
      builder.setMaxSizeArray=value=>{check();patch.maxSize=value;return builder;};
      builder.hide=()=>builder.setVisible(false);builder.show=()=>builder.setVisible(true);
      for(const action of ['minimize','maximize','restore','focus','lower','center'])builder[action]=()=>{check();if(structural)throw Error('One window action per modification');structural=()=>node.request(action);return builder;};
      builder.expand=builder.maximize;
    }
    if(!isWindow) {
      builder.hide=()=>builder.setVisible(false);
      builder.show=()=>builder.setVisible(true);
      builder.delete=()=>{check();if(structural)throw new Error('Only one structural operation per modification');remove=true;return builder;};
      const stage=operation=>{check();if(remove || structural)throw new Error('Only one structural operation per modification');structural=operation;return builder;};
      builder.insertAfter=items=>stage(()=>__widgetTree.insert(target,items,true));
      builder.insertBefore=items=>stage(()=>__widgetTree.insert(target,items,false));
      builder.append=items=>stage(()=>__widgetTree.append(target,items,false));
      builder.prepend=items=>stage(()=>__widgetTree.append(target,items,true));
      builder.moveAfter=anchor=>stage(()=>__widgetTree.move(target,locate(anchor,windowId),true));
      builder.moveBefore=anchor=>stage(()=>__widgetTree.move(target,locate(anchor,windowId),false));
    }
    builder.endmodify=builder.endModify;
    return Object.freeze(builder);
  };
  const api = {
    startWindow(id, options = {}) {
      if (active) throw new Error('Finish the current window with app.endWindow()');
      if (typeof id !== 'string' || !id) throw new Error('Window ID must be a nonempty string');
      let window = named.get(id);
      if (!window || window.closed) { window=irix.createWindow({...options,owner:options.owner===undefined?undefined:(named.get(options.owner)?.id??(()=>{throw Error('Unknown owner window')})())}); named.set(id,window); }
      if (options.title !== undefined) window.setTitle(options.title);
      if (options.onResize !== undefined) window.onResize=options.onResize;
      if (options.onClose !== undefined) window.onClose=options.onClose;
      active=window;
      stack=[irix.column([], {padding:12, gap:8, ...options.layout})];
      return api;
    },
    endWindow() {
      requireWindow();
      if (stack.length !== 1) throw new Error('Close every row/column before endWindow');
      if(insertion) throw new Error("Use endInsert to finish insertion");
      __widgetTree.validate(stack[0]);
      active.setContent(stack[0]); active=null; stack=[]; return api;
    },
    hide(id,windowId) { return modify(id,null,windowId).hide().endModify(); },
    show(id,windowId) { return modify(id,null,windowId).show().endModify(); },
    deleteWidget(id,windowId) { __widgetTree.remove(locate(id,windowId));return api; },
    insertAfter(id,items,windowId) { return insert(id,items,windowId,'after'); },
    insertBefore(id,items,windowId) { return insert(id,items,windowId,'before'); },
    appendTo(id,items,windowId) {return insert(id,items,windowId,'append');},
    prependTo(id,items,windowId) {return insert(id,items,windowId,'prepend');},
    endInsert() {
      if(!insertion || stack.length!==1) throw new Error('Close insertion containers before endInsert');
      const {target,place}=insertion, items=stack[0].children;
      insertion=null;active=null;stack=[];
      applyInsertion(target,items,place);return api;
    },
    cancelInsert() { if(!insertion)throw new Error('No insertion is open');insertion=null;active=null;stack=[];return api; },
    moveAfter(id,anchor,windowId) {__widgetTree.move(locate(id,windowId),locate(anchor,windowId),true);return api;},
    moveBefore(id,anchor,windowId) {__widgetTree.move(locate(id,windowId),locate(anchor,windowId),false);return api;},
    startRow(options = {}) { return start('row',options); },
    endRow() { return end('row'); },
    startColumn(options = {}) { return start('column',options); },
    endColumn() { return end('column'); },
    startScroll(options = {}) { return start('scroll',{height:'grow',...options}); },
    endScroll() { return end('scroll'); },
    startMenuBar(options = {}) { return start('menubar',options); },
    endMenuBar() { return end('menubar'); },
    startMenu(text, options = {}) { return start('menu',{...options,text:String(text)}); },
    endMenu() { return end('menu'); },
    menuItem(text,onClick,options = {}) { return add({...options,type:'menuitem',text:String(text),onClick}); },
    separator(options = {}) { return add({...options,type:'separator'}); },
    fileBar(value,onChange,options = {}) { return add({text:'File:',...options,type:'filebar',value:String(value),onChange}); },
    scrollWheel(text,value,min,max,onChange,options = {}) { return add({...options,type:'scrollwheel',text:String(text),value,min,max,onChange}); },
    addScrollWheel(id,text,value,min,max,onChange,options = {}) { return api.scrollWheel(text,value,min,max,onChange,{...options,id}); },
    addFileBar(id,value,onChange,options = {}) { return api.fileBar(value,onChange,{...options,id}); },
    modifyScrollWheel(id,windowId) { return modify(id,'scrollwheel',windowId); },
    modifyFileBar(id,windowId) { return modify(id,'filebar',windowId); },
    modifyMenuBar(id,windowId) { return modify(id,'menubar',windowId); },
    modifyMenu(id,windowId) { return modify(id,'menu',windowId); },
    modifyMenuItem(id,windowId) { return modify(id,'menuitem',windowId); },
    modifySeparator(id,windowId) { return modify(id,'separator',windowId); },
    image(source, options = {}) {return add({...options,type:'image',source:String(source)});},
    modifyImage(id,windowId) {return modify(id,'image',windowId);},
    label(text, options = {}) { return add({...options,type:'label',text:String(text)}); },
    button(text, onClick, options = {}) { return add({...options,type:'button',text:String(text),onClick}); },
    addTextbox(id, value = '', onChange, options = {}) { return add({...options,id,type:'textfield',value:String(value),onChange}); },
    addLabel(id, text, options = {}) { return add({...options,id,type:'label',text:String(text)}); },
    addButton(id, text, onClick, options = {}) { return add({...options,id,type:'button',text:String(text),onClick}); },
    getWindows() {return [...named].filter(([,w])=>!w.closed).map(([id,w])=>({id,...w.state}));},
    getActiveWindow() {return [...named].find(([,w])=>!w.closed && w.state.focused)?.[0]??null;},
    getWindowState(id) {const w=named.get(id);if(!w || w.closed)throw Error('Unknown window');return {...w.state};},
    minimizeWindow(id) {return modify(id,null,undefined,true).minimize().endModify();},
    maximizeWindow(id) {return modify(id,null,undefined,true).maximize().endModify();},
    restoreWindow(id) {return modify(id,null,undefined,true).restore().endModify();},
    focusWindow(id) {return modify(id,null,undefined,true).focus().endModify();},
    hideWindow(id) {return modify(id,null,undefined,true).hide().endModify();},
    showWindow(id) {return modify(id,null,undefined,true).show().endModify();},
    requestFrame(callback) {return __canvas.request(callback);},
    cancelFrame(id) {__canvas.cancel(id);},
    registerControl(name,definition) {
      if(typeof name!=='string'||!name||controls.has(name)||typeof definition.paint!=='function')throw Error('Unique custom control name and paint callback required');
      controls.set(name,definition);return api;
    },
    customControl(name,id,props={},options={}) {
      const definition=controls.get(name);if(!definition)throw Error('Unknown custom control');
      const windowId=[...named].find(([,window])=>window===active)?.[0];
      const node={...options,id,type:'canvas',props,onPaint:definition.paint};
      node.onInput=event=>{if(typeof definition.onInput==='function')definition.onInput(event,node.props,id,windowId);};
      return add(node);
    },
    canvas(id,onPaint,options={}) {return add({height:160,...options,id,type:'canvas',onPaint,onInput:options.onInput??(()=>{})});},
    modifyCanvas(id,windowId) {return modify(id,'canvas',windowId);},
    modifyCustomControl(id,windowId) {return modify(id,'canvas',windowId);},
    invalidate(id,windowId) {findControl(id,windowId);return api;},
    modifyWindow(id) { return modify(id,null,undefined,true); },
    modifyControl(id, windowId) { return modify(id,null,windowId); },
    modifyTextBox(id, windowId) { return modify(id,'textfield',windowId); },
    modifyLabel(id, windowId) { return modify(id,'label',windowId); },
    modifyButton(id, windowId) { return modify(id,'button',windowId); },
    modifyCheckbox(id, windowId) { return modify(id,'checkbox',windowId); },
    modifySlider(id, windowId) { return modify(id,'slider',windowId); },
    modifyRow(id, windowId) { return modify(id,'row',windowId); },
    modifyColumn(id, windowId) { return modify(id,'column',windowId); },
    modifyScroll(id, windowId) { return modify(id,'scroll',windowId); },
    modifySpacer(id, windowId) { return modify(id,'spacer',windowId); },
    getValue(id, windowId) { return findControl(id,windowId).value; },
    textField(value, onChange, options = {}) { return add({...options,type:'textfield',value:String(value),onChange}); },
    checkbox(text, value, onChange, options = {}) { return add({...options,type:'checkbox',text:String(text),value:!!value,onChange}); },
    slider(text, value, min, max, onChange, options = {}) { return add({...options,type:'slider',text:String(text),value,min,max,onChange}); },
    spacer(options = {}) { return add({...options,type:'spacer'}); },
    onResize(callback) { requireWindow(); active.onResize=callback; return api; },
    onClose(callback) { requireWindow(); active.onClose=callback; return api; },
    getWindow(id) { return named.get(id); },
    closeWindow(id) { const window=named.get(id); if (window) window.close(); if(window?.closed)named.delete(id); return api; },
  };
  api.delete=api.deleteWidget;
  api.remove=api.deleteWidget;
  api.hideWidget=api.hide;
  api.showWidget=api.show;
  api.addTextBox=api.addTextbox;
  api.modifyTextbox=api.modifyTextBox;
  api.startwindow=api.startWindow;
  api.endwindow=api.endWindow;
  return Object.freeze(api);
})();
