// Two-number calculator built entirely from fluent controls.
let left='12',right='3',result='Choose an operation';
function calculate(operator) {
  const a=Number(left),b=Number(right);
  if(!left.trim()||!right.trim()||!Number.isFinite(a)||!Number.isFinite(b))result='Enter two numbers';
  else if(operator==='/'&&b===0)result='Cannot divide by zero';
  else result=String(operator==='+'?a+b:operator==='-'?a-b:operator==='*'?a*b:a/b);
  render();
}
function render() {
  app.startWindow('calculator',{title:'Calculator',width:460,height:380})
    .label('First number')
    .textField(left,value=>{left=value;render();},{id:'left'})
    .label('Second number')
    .textField(right,value=>{right=value;render();},{id:'right'})
    .startRow({gap:8});
  for(const operator of ['+','-','*','/'])app.button(operator,()=>calculate(operator));
  app.endRow().label(`Result: ${result}`).endWindow();
}
render();
