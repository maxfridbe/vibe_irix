// Retained-tree operations shared by all typed widget modifiers.
const __widgetTree = (() => {
  const containers = new Set(['row','column','scroll','menubar','menu']);
  const kinds = new Set([...containers,'label','canvas','image','button','checkbox','slider','scrollwheel','filebar','menuitem','separator','textfield','spacer']);
  function validate(root) {
    const ids=new Set(), objects=new Set(); let count=0;
    function visit(node, depth) {
      if(!node || typeof node!=='object' || !kinds.has(node.type) || depth>24 || ++count>512 || objects.has(node))
        throw new Error('Invalid widget tree: type, cycle, shared node or size limit');
      objects.add(node);
      if(node.id!==undefined) {
        if(typeof node.id!=='string' || !node.id || ids.has(node.id)) throw new Error('Widget IDs must be unique nonempty strings');
        ids.add(node.id);
      }
      if(node.children!==undefined && (!Array.isArray(node.children) || !containers.has(node.type)))
        throw new Error('Only containers accept children arrays');
      for(const child of node.children??[]) visit(child,depth+1);
    }
    visit(root,0);
  }
  function locate(named,id,windowId) {
    const matches=[];
    const visit=(node,parent,window)=> {
      if(node.id===id) matches.push({node,parent,window});
      for(const child of node.children??[]) visit(child,node,window);
    };
    for(const [name,window] of named) if(!window.closed && (windowId===undefined || name===windowId)) visit(window.content,null,window);
    if(matches.length!==1) throw new Error(`Control ${id}: expected one match, found ${matches.length}; use a window ID to disambiguate`);
    return matches[0];
  }
  function attached(window,node) {
    const visit=n=>n===node || (n.children??[]).some(visit);
    if(window.closed || !visit(window.content)) throw new Error('Widget was deleted or replaced');
  }
  // Validate proposed child arrays on a temporary tree; commit only after validation.
  function children(window,changes) {
    // Reject cycles/shared objects before cloning, using temporary arrays restored in finally.
    const old=[];
    try {
      for(const [node,value] of changes) {old.push([node,node.children]);node.children=value;}
      validate(window.content);
    } finally {for(const [node,value] of old) node.children=value;}
    for(const [node,value] of changes) node.children=value;
  }
  function refresh(target) {
    attached(target.window,target.node);
    const visit=(node,parent)=>node===target.node ? parent : (node.children??[]).map(child=>visit(child,node)).find(p=>p!==undefined);
    return {...target,parent:visit(target.window.content,null)};
  }
  function insert(target,items,after) {
    target=refresh(target);
    if(!target.parent) throw new Error('Cannot insert beside the window root');
    const additions=Array.isArray(items)?items:[items];
    const list=[...target.parent.children];
    list.splice(list.indexOf(target.node)+(after?1:0),0,...additions);
    children(target.window,new Map([[target.parent,list]]));
  }
  function remove(target) {
    target=refresh(target);
    if(!target.parent) throw new Error('Cannot delete the window root');
    children(target.window,new Map([[target.parent,target.parent.children.filter(n=>n!==target.node)]]));
  }
  function move(source,target,after) {
    source=refresh(source);target=refresh(target);
    if(source.window!==target.window || !source.parent || !target.parent) throw new Error('Move needs siblings or containers in the same window');
    if(source.node===target.node) return;
    const contains=node=>node===target.parent || (node.children??[]).some(contains);
    if(contains(source.node)) throw new Error('Cannot move a widget into its own subtree');
    const changes=new Map([[source.parent,source.parent.children.filter(n=>n!==source.node)]]);
    const list=[...(changes.get(target.parent)??target.parent.children)];
    list.splice(list.indexOf(target.node)+(after?1:0),0,source.node);
    changes.set(target.parent,list);
    children(source.window,changes);
  }
  function append(target,items,first) {
    attached(target.window,target.node);
    if(!containers.has(target.node.type)) throw new Error('Append/prepend requires a container');
    const additions=Array.isArray(items)?items:[items];
    const old=target.node.children??[];
    children(target.window,new Map([[target.node,first?[...additions,...old]:[...old,...additions]]]));
  }
  return Object.freeze({validate,locate,attached,children,insert,append,remove,move});
})();
