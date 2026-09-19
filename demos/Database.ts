// SQLite is an ordinary local TypeScript module wrapping exported WASM C functions.
const sqlite = require('./sqlite.ts');
const db = sqlite.open();
const inventorySQL = 'SELECT id, name, quantity FROM inventory ORDER BY id';
db.query('CREATE TABLE inventory (id INTEGER PRIMARY KEY, name TEXT NOT NULL, quantity REAL NOT NULL)');
for (const [name, quantity] of [['Indigo workstation',2],['O2 workstation',4],['Octane workstation',3],['Onyx rack',1],['Granite keyboard',8],['Spaceball controller',5],['CRT monitor',6]]) {
  db.query('INSERT INTO inventory(name, quantity) VALUES (?, ?)', [name, quantity]);
}
let status = `SQLite ${db.version} • WASM • in-memory database`;
let result = db.query(inventorySQL), page = 0, pageSize = 6;
function update() {
  const label = value => ({type:'label', text:value===null?'NULL':String(value), width:'grow'});
  const rows = [irix.row(result.columns.slice(0,5).map(label), {gap:10})];
  for(const row of result.rows.slice(page*pageSize,(page+1)*pageSize)) rows.push(irix.row(row.slice(0,5).map(label), {gap:10}));
  app.modifyColumn('results').setChildren(rows).endModify()
    .modifyLabel('status').setText(status).endModify()
    .modifyLabel('page').setText(`Page ${page+1} of ${Math.max(1,Math.ceil(result.rows.length/pageSize))}`).endModify()
    .modifyButton('previous').setEnabled(page>0).endModify()
    .modifyButton('next').setEnabled((page+1)*pageSize<result.rows.length).endModify();
}
function run(action) {
  try {action();} catch(error) {status=String(error);}
  update();
}
function query(sql=app.getValue('sql')) {
  app.modifyTextBox('sql').setValue(sql).endModify();
  result=db.query(sql);page=0;
  status=`${result.rows.length} rows; ${result.changes} changes from last write`;
}
app.startWindow('database', {title:'SQLite Database — WASM', width:730, height:580})
  .onClose(() => db.close())
  .onResize(({height}) => {pageSize=Math.max(1,Math.min(10,Math.floor((height-350)/33)));page=0;update();})
  .label('Inventory database')
  .addLabel('status', status)
  .startRow({gap:8})
    .label('Item name', {width:'55%'}).label('Quantity', {width:'20%'}).spacer()
  .endRow()
  .startRow({gap:8})
    .addTextbox('item-name', '', undefined, {width:'55%'})
    .addTextbox('item-quantity', '1', undefined, {width:'20%'})
    .addButton('add', 'Add item', () => run(() => {
      const name=app.getValue('item-name'), quantity=Number(app.getValue('item-quantity'));
      if(!name.trim()||!Number.isFinite(quantity))throw Error('Enter a name and numeric quantity');
      db.query('INSERT INTO inventory(name, quantity) VALUES (?, ?)', [name.trim(), quantity]);
      app.modifyTextBox('item-name').setValue('').endModify();
      query(inventorySQL);
    }))
  .endRow()
  .label('SQL — one statement; use ? parameters in scripts')
  .addTextbox('sql', inventorySQL)
  .startRow({gap:8})
    .addButton('query', 'Run SQL', () => run(() => query()))
    .button('Inventory', () => run(() => query(inventorySQL)))
    .button('Totals', () => run(() => query('SELECT count(*) AS models, sum(quantity) AS total FROM inventory')))
  .endRow()
  .startColumn({id:'results',gap:6}).endColumn()
  .spacer({height:'grow'})
  .startRow({gap:8})
    .addButton('previous', 'Previous', () => {page--;update();})
    .addLabel('page', '')
    .addButton('next', 'Next', () => {page++;update();})
  .endRow()
  .label('Data lasts until Stop TS or window close. SQL supports UPDATE / DELETE.')
.endWindow();
update();
