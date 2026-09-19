// Global declarations for Vibe IRIX TypeScript scripts. No browser/Node host.
type Size = number | 'grow' | 'fit' | `${number}%`;
type WidgetKind = 'canvas'|'row'|'column'|'scroll'|'label'|'image'|'button'|'checkbox'|'slider'|'scrollwheel'|'filebar'|'menubar'|'menu'|'menuitem'|'separator'|'textfield'|'spacer';
interface WidgetOptions {
  id?: string; width?: Size; height?: Size; gap?: number; padding?: number;
  horizontal?: boolean; aspectRatio?: number; visible?: boolean; enabled?: boolean;
  text?: string; onClick?: (value: any) => void;
}
interface Widget extends WidgetOptions {
  type: WidgetKind; children?: Widget[]; source?: string; value?: any;
  min?: number; max?: number; onChange?: (value: any) => void;
}
interface WindowSize { width: number; height: number; }
interface WindowOptions {
  x?: number; y?: number; visible?: boolean; resizable?: boolean;
  minSize?: [number,number]; maxSize?: [number,number]; desk?: number; sticky?: boolean;
  owner?: string; modal?: boolean;
  onBeforeClose?: () => boolean|void; onMove?: (state:WindowState) => void;
  onFocus?: (state:WindowState) => void; onBlur?: (state:WindowState) => void;
  onStateChange?: (state:WindowState) => void;
  title?: string; width?: number; height?: number; layout?: WidgetOptions;
  onResize?: (size: WindowSize) => void; onClose?: () => void;
}
interface Modification {
  setText(value: string): this; setValue(value: any): this; setSource(value: string): this;
  setEnabled(value: boolean): this; setVisible(value: boolean): this;
  setWidth(value: Size): this; setHeight(value: Size): this;
  setMin(value: number): this; setMax(value: number): this;
  setGap(value: number): this; setPadding(value: number): this;
  setHorizontal(value: boolean): this; setAspectRatio(value: number): this;
  setChildren(value: Widget[]): this;
  setOnChange(fn: (value: any) => void): this;
  setOnClick(fn: (value: any) => void): this;
  hide(): this; show(): this; delete(): this;
  insertBefore(value: Widget|Widget[]): this; insertAfter(value: Widget|Widget[]): this;
  append(value: Widget|Widget[]): this; prepend(value: Widget|Widget[]): this;
  moveBefore(id: string): this; moveAfter(id: string): this;
  endModify(): App; endmodify(): App;
}
interface App {
  startWindow(id: string, options?: WindowOptions): this; endWindow(): this; endwindow(): this;
  startRow(options?: WidgetOptions): this; endRow(): this;
  startColumn(options?: WidgetOptions): this; endColumn(): this;
  startScroll(options?: WidgetOptions): this; endScroll(): this;
  startMenuBar(options?: WidgetOptions): this; endMenuBar(): this;
  startMenu(text: string, options?: WidgetOptions): this; endMenu(): this;
  menuItem(text: string, onClick?: () => void, options?: WidgetOptions): this;
  separator(options?: WidgetOptions): this;
  label(text: string, options?: WidgetOptions): this;
  addLabel(id: string,text: string,options?: WidgetOptions): this;
  button(text: string,onClick?: () => void,options?: WidgetOptions): this;
  addButton(id: string,text: string,onClick?: () => void,options?: WidgetOptions): this;
  textField(value: string,onChange?: (value: string) => void,options?: WidgetOptions): this;
  addTextbox(id: string,value?: string,onChange?: (value: string) => void,options?: WidgetOptions): this;
  addTextBox: App['addTextbox'];
  checkbox(text: string,value: boolean,onChange?: (value: boolean) => void,options?: WidgetOptions): this;
  slider(text: string,value: number,min: number,max: number,onChange?: (value: number) => void,options?: WidgetOptions): this;
  scrollWheel: App['slider'];
  addScrollWheel(id: string,text: string,value: number,min: number,max: number,onChange?: (value: number) => void,options?: WidgetOptions): this;
  fileBar(value: string,onChange?: (value: string) => void,options?: WidgetOptions): this;
  addFileBar(id: string,value: string,onChange?: (value: string) => void,options?: WidgetOptions): this;
  image(source: string,options?: WidgetOptions): this; spacer(options?: WidgetOptions): this;
  onResize(callback: (size: WindowSize) => void): this; onClose(callback: () => void): this;
  getValue(id: string,windowId?: string): any; closeWindow(id: string): this;
  modifyWindow(id: string): WindowModification;
  getWindowState(id:string): WindowState;
  getWindows(): (WindowState & {id:string})[]; getActiveWindow():string|null;
  minimizeWindow(id:string):this; maximizeWindow(id:string):this; restoreWindow(id:string):this;
  focusWindow(id:string):this; hideWindow(id:string):this; showWindow(id:string):this;
  registerControl<P>(name:string,definition:CustomControl<P>):this;
  customControl<P>(name:string,id:string,props:P,options?:WidgetOptions):this;
  canvas(id:string,paint:(context:CanvasContext,size:CanvasSize,props:any)=>void,options?:CanvasOptions):this;
  modifyCanvas(id:string,windowId?:string):CanvasModification;
  modifyCustomControl(id:string,windowId?:string):CanvasModification;
  invalidate(id:string,windowId?:string):this;
  requestFrame(callback:(milliseconds:number)=>void):number; cancelFrame(id:number):void;
  modifyControl(id: string,windowId?: string): Modification;
  modifyTextBox: App['modifyControl']; modifyTextbox: App['modifyControl'];
  modifyLabel: App['modifyControl']; modifyButton: App['modifyControl'];
  modifyCheckbox: App['modifyControl']; modifySlider: App['modifyControl'];
  modifyScrollWheel: App['modifyControl']; modifyFileBar: App['modifyControl'];
  modifyImage: App['modifyControl']; modifyRow: App['modifyControl'];
  modifyColumn: App['modifyControl']; modifyScroll: App['modifyControl'];
  modifySpacer: App['modifyControl']; modifyMenuBar: App['modifyControl'];
  modifyMenu: App['modifyControl']; modifyMenuItem: App['modifyControl']; modifySeparator: App['modifyControl'];
  hide(id: string,windowId?: string): this; show(id: string,windowId?: string): this;
  deleteWidget(id: string,windowId?: string): this; delete: App['deleteWidget'];
  insertBefore(id: string,items?: Widget|Widget[],windowId?: string): this;
  insertAfter: App['insertBefore']; appendTo: App['insertBefore']; prependTo: App['insertBefore'];
  endInsert(): this; cancelInsert(): this;
  moveBefore(id: string,anchor: string,windowId?: string): this; moveAfter: App['moveBefore'];
}
declare const app: App;
interface ResourceOptions { signal?: AbortSignal; }
declare class AbortSignal { readonly aborted: boolean; throwIfAborted(): void; }
declare class AbortController { readonly signal: AbortSignal; abort(): void; }
interface ImageResource { source: string; width: number; height: number; }
declare const resources: {
  readText(path: string,options?: ResourceOptions): Promise<string>;
  readBytes(path: string,options?: ResourceOptions): Promise<Uint8Array>;
  loadImage(path: string,options?: ResourceOptions): Promise<ImageResource>;
};
interface FetchOptions extends ResourceOptions {
  method?: string; headers?: Record<string,string>|[string,string][];
  body?: string|ArrayBuffer|ArrayBufferView;
}
interface FetchResponse {
  readonly url: string; readonly status: number; readonly ok: boolean; readonly bodyUsed: boolean;
  readonly headers: { get(name: string): string|null; has(name: string): boolean };
  text(): Promise<string>; json(): Promise<any>; bytes(): Promise<Uint8Array>; arrayBuffer(): Promise<ArrayBuffer>;
}
declare function fetch(url: string,options?: FetchOptions): Promise<FetchResponse>;
interface Require { (path:"irix:gl"):GLModule; (path:"irix:settings"):ScriptSettings; (path: string): any; async(path: string): Promise<any>; }
declare const require: Require;
declare const module: {exports: any};
declare const exports: Record<string,any>;
declare const __dirname: string;
declare const __filename: string;
declare const console: {log(...args: any[]): void; warn(...args: any[]): void; error(...args: any[]): void};
interface WasmModule {
  exports: Record<string,(...args: (number|bigint)[]) => any>;
  memory: {read(offset:number,length:number): number[]; write(offset:number,data:ArrayLike<number>): void; readString(offset:number): string; writeString(offset:number,text:string): void; grow(pages:number): number};
  close(): void;
}
declare const irix: {
  resources: typeof resources;
  wasm: {load(source:string|ArrayLike<number>): WasmModule; loadAsync(source:string|ArrayLike<number>,options?:ResourceOptions): Promise<WasmModule>};
  row(children:Widget[],options?:WidgetOptions): Widget;
  column(children:Widget[],options?:WidgetOptions): Widget;
  createWindow(options: WindowOptions & {content?:Widget}): any;
};

interface WindowState extends WindowSize {
  x:number; y:number; visible:boolean; focused:boolean; desk:number; sticky:boolean;
  state:'normal'|'minimized'|'maximized'; resizable:boolean; modal:boolean;
  minSize:[number,number]; maxSize:[number,number];
}
interface WindowModification {
  setTitle(value:string):this; setWidth(value:number):this; setHeight(value:number):this;
  setSize(width:number,height:number):this; setPosition(x:number,y:number):this;
  setX(value:number):this; setY(value:number):this;
  setMinSize(width:number,height:number):this; setMaxSize(width:number,height:number):this;
  setVisible(value:boolean):this; setResizable(value:boolean):this;
  setDesk(value:number):this; setSticky(value:boolean):this;
  setOwner(id:string|null):this; setModal(value:boolean):this;
  setContent(value:Widget):this;
  setOnResize(fn:((size:WindowSize)=>void)|null):this;
  setOnClose(fn:(()=>void)|null):this; setOnBeforeClose(fn:(()=>boolean|void)|null):this;
  setOnMove(fn:((state:WindowState)=>void)|null):this;
  setOnFocus(fn:((state:WindowState)=>void)|null):this; setOnBlur(fn:((state:WindowState)=>void)|null):this;
  setOnStateChange(fn:((state:WindowState)=>void)|null):this;
  hide():this; show():this; minimize():this; maximize():this; expand():this;
  restore():this; focus():this; lower():this; center():this;
  endModify():App; endmodify():App;
}
interface CanvasSize {width:number;height:number;}
type CanvasEvent =
 | ({type:'pointerDown'|'pointerUp';x:number;y:number;button:string;pointerType:'mouse'|'touch'|'pen';pressure:number;shift:boolean;ctrl:boolean;alt:boolean})
 | ({type:'pointerMove';x:number;y:number;dx:number;dy:number;dragging:boolean;pointerType:'mouse'|'touch'|'pen';pressure:number})
 | ({type:'keyDown'|'keyUp';key:string;repeat:boolean;shift:boolean;alt:boolean})
 | ({type:'wheel';dx:number;dy:number})
 | ({type:'resize';width:number;height:number})
 | ({type:'text';text:string}) | ({type:'pointerCancel'|'focus'|'blur'})
 | ({type:'contextMenu';x:number;y:number});
interface CanvasOptions extends WidgetOptions {props?:unknown;onInput?:(event:CanvasEvent)=>void;}
interface CustomControl<P> {
  paint(context:CanvasContext,size:CanvasSize,props:P):void;
  onInput?(event:CanvasEvent,props:P,id:string,windowId:string):void;
}
interface CanvasModification extends Modification {
  setProps(value:unknown):this;
  setOnPaint(value:(context:CanvasContext,size:CanvasSize,props:any)=>void):this;
  setOnInput(value:(event:CanvasEvent)=>void):this;
}
interface CanvasContext {
  getContext(kind:"gl",size?:CanvasSize):GLContext;
  mesh(points:[number,number][],colors:[number,number,number,number][]):void;
  fillStyle:string;strokeStyle:string;lineWidth:number;fontSize:number;
  save():void;restore():void;translate(x:number,y:number):void;scale(x:number,y?:number):void;
  rotate(radians:number):void;resetTransform():void;
  beginPath():void;moveTo(x:number,y:number):void;lineTo(x:number,y:number):void;closePath():void;
  rect(x:number,y:number,width:number,height:number):void;
  arc(x:number,y:number,radius:number,start:number,end:number,anticlockwise?:boolean):void;
  bezierCurveTo(x1:number,y1:number,x2:number,y2:number,x:number,y:number):void;
  fill():void;stroke():void;
  fillRect(x:number,y:number,width:number,height:number):void;
  strokeRect(x:number,y:number,width:number,height:number):void;
  clipRect(x:number,y:number,width:number,height:number):void;
  fillText(text:string,x:number,y:number):void;
  drawImage(source:string|ImageResource,x:number,y:number,width:number,height:number):void;
}

/** Early immediate-mode subset, not a full OpenGL/WebGL implementation. */
interface GLConstants {
  readonly POINTS:0; readonly LINES:1; readonly LINE_LOOP:2; readonly LINE_STRIP:3;
  readonly TRIANGLES:4; readonly TRIANGLE_STRIP:5; readonly TRIANGLE_FAN:6; readonly QUADS:7;
  readonly MODELVIEW:5888; readonly PROJECTION:5889; readonly COLOR_BUFFER_BIT:16384;
}
interface GLModule extends GLConstants { createContext(canvas:CanvasContext,size:CanvasSize):GLContext; }
interface GLContext extends GLConstants {
  matrixMode(mode:number):void; loadIdentity():void; multMatrixf(matrix:number[]):void;
  pushMatrix():void; popMatrix():void; translatef(x:number,y:number,z:number):void;
  scalef(x:number,y:number,z:number):void; rotatef(degrees:number,x:number,y:number,z:number):void;
  ortho(left:number,right:number,bottom:number,top:number,near:number,far:number):void;
  frustum(left:number,right:number,bottom:number,top:number,near:number,far:number):void;
  viewport(x:number,y:number,width:number,height:number):void;
  color3f(r:number,g:number,b:number):void; color4f(r:number,g:number,b:number,a:number):void;
  clearColor(r:number,g:number,b:number,a:number):void; clear(mask:number):void;
  lineWidth(width:number):void; begin(primitive:number):void; end():void;
  vertex2f(x:number,y:number):void; vertex3f(x:number,y:number,z:number):void;
}
declare const gl: GLModule;
type SettingValue = null | boolean | number | string | SettingValue[] | {[key:string]:SettingValue};
interface ScriptSettings {
  /** Derived from the executable's normalized VFS path; shared by its imported modules. */
  readonly executableKey:string;
  getOS(key:string):SettingValue;
  get(key:string,fallback?:SettingValue):SettingValue;
  /** Queues an in-memory update for desktop autosave; not a disk-flush acknowledgement. */
  set(key:string,value:SettingValue):SettingValue;
  delete(key:string):boolean;
}
