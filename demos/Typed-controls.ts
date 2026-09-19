// Oxc compiles this locally. Types never become files in the virtual filesystem.
interface CounterState { count: number; name: string; }
const state: CounterState = { count: 0, name: 'IRIX' };
function identity<T>(value: T): T { return value; }
function update(): void {
  app.modifyLabel('greeting').setText(`Hello ${state.name}: ${state.count} clicks`).endModify();
}
app.startWindow('typed',{title:'TypeScript Controls',width:520,height:300})
  .addLabel('greeting','Hello IRIX: 0 clicks')
  .addTextbox('name',state.name,(value: string): void => { state.name=value; update(); })
  .button('Count',( ): void => { state.count=identity<number>(state.count+1); update(); })
  .scrollWheel('Count',0,0,100,(value: number): void => { state.count=Math.round(value); update(); },{id:'wheel'})
  .onResize((size: {width:number;height:number}): void => {
    app.modifyLabel('size').setText(`${Math.round(size.width)} × ${Math.round(size.height)}`).endModify();
  })
  .addLabel('size','Resize this window')
.endWindow();
