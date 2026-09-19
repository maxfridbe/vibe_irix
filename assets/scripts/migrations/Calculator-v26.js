// Build once. Read retained textbox values and modify just the result label.
function calculate(operator) {
  const left=app.getValue('left'),right=app.getValue('right');
  const a=Number(left),b=Number(right);
  let result;
  if(!left.trim()||!right.trim()||!Number.isFinite(a)||!Number.isFinite(b))result='Enter two numbers';
  else if(operator==='/'&&b===0)result='Cannot divide by zero';
  else result=String(operator==='+'?a+b:operator==='-'?a-b:operator==='*'?a*b:a/b);
  app.modifyLabel('result').setText(`Result: ${result}`).endModify();
}
app.startWindow('calculator',{title:'Calculator',width:460,height:380})
  .label('First number')
  .addTextbox('left','12')
  .label('Second number')
  .addTextbox('right','3')
  .startRow({gap:8});
for(const operator of ['+','-','*','/'])app.button(operator,()=>calculate(operator));
app.endRow().addLabel('result','Result: Choose an operation').endWindow();
