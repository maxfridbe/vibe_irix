// Open in Jot and Run JS. Real SQLite compiled to WASM, private to this run.
const db = irix.sqlite.open('./sqlite.wasm');
db.query('CREATE TABLE inventory (id INTEGER PRIMARY KEY, name TEXT NOT NULL, quantity REAL NOT NULL)');
for (const [name, quantity] of [['Indigo workstation',2],['O2 workstation',4],['Octane workstation',3],['Onyx rack',1],['Granite keyboard',8],['Spaceball controller',5],['CRT monitor',6]]) {
  db.query('INSERT INTO inventory(name, quantity) VALUES (?, ?)', [name, quantity]);
}
let name = '', quantity = '1', sql = 'SELECT id, name, quantity FROM inventory ORDER BY id';
let status = `SQLite ${db.version} • WASM • in-memory database`;
let result = db.query(sql), page = 0, pageSize = 6;
function run(action) {
  try {action();} catch(error) {status = String(error);}
  render();
}
function query() {
  result = db.query(sql); page = 0;
  status = `${result.rows.length} rows; ${result.changes} changes from last write`;
}
function render() {
  app.startWindow('database', {title:'SQLite Database — WASM', width:730, height:580})
    .onClose(() => db.close())
    .onResize(({height}) => {pageSize=Math.max(1,Math.min(10,Math.floor((height-350)/33)));page=0;render();})
    .label('Inventory database')
    .label(status)
    .startRow({gap:8})
      .label('Item name', {width:'55%'})
      .label('Quantity', {width:'20%'})
      .spacer()
    .endRow()
    .startRow({gap:8})
      .textField(name, value => {name=value;render();}, {id:'item-name', width:'55%'})
      .textField(quantity, value => {quantity=value;render();}, {id:'item-quantity', width:'20%'})
      .button('Add item', () => run(() => {
        if(!name.trim()||!Number.isFinite(Number(quantity)))throw Error('Enter a name and numeric quantity');
        db.query('INSERT INTO inventory(name, quantity) VALUES (?, ?)', [name.trim(), Number(quantity)]);
        name=''; sql='SELECT id, name, quantity FROM inventory ORDER BY id'; query();
      }), {id:'add'})
    .endRow()
    .label('SQL — one statement; use ? parameters in scripts')
    .textField(sql, value => {sql=value;render();}, {id:'sql'})
    .startRow({gap:8})
      .button('Run SQL', () => run(query), {id:'query'})
      .button('Inventory', () => run(() => {sql='SELECT id, name, quantity FROM inventory ORDER BY id';query();}))
      .button('Totals', () => run(() => {sql='SELECT count(*) AS models, sum(quantity) AS total FROM inventory';query();}))
    .endRow();
  app.startRow({gap:10});
  for(const column of result.columns.slice(0,5))app.label(column,{width:'grow'});
  app.endRow();
  for(const row of result.rows.slice(page*pageSize,(page+1)*pageSize)) {
    app.startRow({gap:10});
    for(const value of row.slice(0,5))app.label(value===null?'NULL':String(value),{width:'grow'});
    app.endRow();
  }
  app.spacer({height:'grow'})
    .startRow({gap:8})
      .button('Previous', () => {page--;render();}, {enabled:page>0})
      .label(`Page ${page+1} of ${Math.max(1,Math.ceil(result.rows.length/pageSize))}`)
      .button('Next', () => {page++;render();}, {enabled:(page+1)*pageSize<result.rows.length})
    .endRow()
    .label('Data lasts until Stop JS or window close. SQL supports UPDATE / DELETE.')
  .endWindow();
}
render();
