package org.vibe.irix;

import android.content.*;
import android.database.Cursor;
import android.net.Uri;
import android.provider.DocumentsContract;
import org.json.*;
import java.io.*;
import java.nio.charset.StandardCharsets;

/** Scoped document-tree storage: mount-relative paths stay inside the granted tree. */
public final class Storage {
    static final String PREFS="vibeirix", TREE="tree";
    private final Context context;
    Storage(Context context) { this.context=context; }
    static Uri tree(Context context) {
        String value=context.getSharedPreferences(PREFS,0).getString(TREE,null);
        return value==null ? null : Uri.parse(value);
    }
    private Uri root() throws IOException {
        Uri tree=tree(context);
        if(tree==null) throw new IOException("Choose Downloads/vibeirix in the launcher first");
        return DocumentsContract.buildDocumentUriUsingTree(tree,DocumentsContract.getTreeDocumentId(tree));
    }
    private Uri child(Uri parent,String name) throws Exception {
        Uri query=DocumentsContract.buildChildDocumentsUriUsingTree(parent,DocumentsContract.getDocumentId(parent));
        String[] columns={DocumentsContract.Document.COLUMN_DOCUMENT_ID,DocumentsContract.Document.COLUMN_DISPLAY_NAME};
        try(Cursor cursor=context.getContentResolver().query(query,columns,null,null,null)) {
            if(cursor!=null) while(cursor.moveToNext()) if(name.equals(cursor.getString(1)))
                return DocumentsContract.buildDocumentUriUsingTree(parent,cursor.getString(0));
        }
        return null;
    }
    private DocumentNames.Provider names(Uri directory) {return new ScopedNames(context,directory);}
    private boolean wasmHeader(Uri file) throws Exception {
        try(InputStream input=context.getContentResolver().openInputStream(file)) {
            if(input==null)return false;
            return input.read()==0 && input.read()==97 && input.read()==115 && input.read()==109;
        }
    }
    private Uri resolve(String path,boolean directories) throws Exception {
        Uri current=root();
        for(String part:path.split("/")) {
            if(part.isEmpty()) continue;
            if(part.equals(".")||part.equals("..")||part.indexOf('\0')>=0) throw new IOException("Invalid virtual path");
            Uri next=child(current,part);
            if(next==null && directories) next=DocumentsContract.createDocument(context.getContentResolver(),current,DocumentsContract.Document.MIME_TYPE_DIR,part);
            if(next==null) throw new FileNotFoundException(path);
            current=next;
        }
        return current;
    }
    void writeReport(String name,InputStream input,String mime) throws Exception {
        if(name.contains("/")||name.equals(".."))throw new IOException("Invalid report name");
        Uri directory=resolve("/crashes",true);
        Uri file=DocumentsContract.createDocument(context.getContentResolver(),directory,mime,name);
        if(file==null)throw new IOException("Cannot create report");
        try(OutputStream output=context.getContentResolver().openOutputStream(file,"wt")) {
            if(output==null)throw new IOException("Cannot write report");
            byte[] buffer=new byte[8192];int count;while((count=input.read(buffer))!=-1)output.write(buffer,0,count);
        } catch(Exception error) {DocumentsContract.deleteDocument(context.getContentResolver(),file);throw error;}
    }
    public Uri fileUri(String path) throws Exception {return resolve(path,false);}
    private boolean matchesPrevious(Uri file,String previous) throws IOException {
        try(InputStream input=context.getContentResolver().openInputStream(file)) {
            if(input==null)throw new IOException("Cannot read existing demo");
            ByteArrayOutputStream bytes=new ByteArrayOutputStream();
            byte[] buffer=new byte[8192];int count;
            while((count=input.read(buffer))!=-1) {
                if(bytes.size()+count>1000000)return false;
                bytes.write(buffer,0,count);
            }
            return previous.equals(new String(bytes.toByteArray(),StandardCharsets.UTF_8));
        }
    }
    public synchronized String request(String json) {
        try {
            JSONObject request=new JSONObject(json);
            String operation=request.getString("op"), path=request.optString("path","/");
            Object result;
            if(operation.equals("mounted")) result=tree(context)!=null;
            else if(operation.equals("list")) {
                Uri parent=resolve(path,false);
                Uri query=DocumentsContract.buildChildDocumentsUriUsingTree(parent,DocumentsContract.getDocumentId(parent));
                JSONArray entries=new JSONArray();
                String[] columns={DocumentsContract.Document.COLUMN_DISPLAY_NAME,DocumentsContract.Document.COLUMN_MIME_TYPE};
                try(Cursor cursor=context.getContentResolver().query(query,columns,null,null,null)) {
                    if(cursor==null) throw new IOException("Directory is unavailable");
                    while(cursor.moveToNext()) {
                        String name=cursor.getString(0);
                        if(name.contains("/")||name.equals(".")||name.equals("..")) continue;
                        entries.put(new JSONArray().put(path.equals("/")?"/"+name:path+"/"+name).put(DocumentsContract.Document.MIME_TYPE_DIR.equals(cursor.getString(1))));
                    }
                }
                result=entries;
            } else if(operation.equals("stat")) {
                String[] columns={DocumentsContract.Document.COLUMN_SIZE,DocumentsContract.Document.COLUMN_LAST_MODIFIED};
                try(Cursor cursor=context.getContentResolver().query(resolve(path,false),columns,null,null,null)) {
                    if(cursor==null || !cursor.moveToFirst()) throw new IOException("Metadata unavailable");
                    long bytes=cursor.isNull(0)?0:Math.max(0,cursor.getLong(0));
                    long modified=cursor.isNull(1)?0:cursor.getLong(1)/1000;
                    result=new JSONObject().put("bytes",bytes).put("modified",modified>0?modified:JSONObject.NULL);
                }
            } else if(operation.equals("read") || operation.equals("readBytes")) {
                try(InputStream input=context.getContentResolver().openInputStream(resolve(path,false))) {
                    if(input==null) throw new IOException("Cannot open file");
                    ByteArrayOutputStream bytes=new ByteArrayOutputStream();byte[] buffer=new byte[8192];int count;
                    while((count=input.read(buffer))!=-1) {if(bytes.size()+count>8*1024*1024) throw new IOException("Text file exceeds 8 MB");bytes.write(buffer,0,count);}
                    result=operation.equals("readBytes")?android.util.Base64.encodeToString(bytes.toByteArray(),android.util.Base64.NO_WRAP):new String(bytes.toByteArray(),StandardCharsets.UTF_8);
                }
            } else if(operation.equals("mkdir")) {
                String parent=path.substring(0,Math.max(0,path.lastIndexOf('/'))), name=path.substring(path.lastIndexOf('/')+1);
                Uri directory=resolve(parent,false);
                if(child(directory,name)!=null) throw new IOException("Already exists");
                if(DocumentsContract.createDocument(context.getContentResolver(),directory,DocumentsContract.Document.MIME_TYPE_DIR,name)==null) throw new IOException("Cannot create directory");
                result=true;
            } else if(operation.equals("write") || operation.equals("writeBytes") || operation.equals("seed") || operation.equals("seedBytes")) {
                boolean seed=operation.equals("seed")||operation.equals("seedBytes");
                boolean binary=operation.equals("seedBytes")||operation.equals("writeBytes");
                if(seed && !binary && request.isNull("text")) {resolve(path,true);result=true;}
                else {
                    String parent=path.substring(0,Math.max(0,path.lastIndexOf('/'))), name=path.substring(path.lastIndexOf('/')+1);
                    if(name.isEmpty()||name.equals(".")||name.equals("..")) throw new IOException("Invalid file name");
                    Uri directory=resolve(parent,seed),file=child(directory,name);
                    DocumentNames.Provider provider=names(directory);
                    if(file==null && seed && (name.endsWith(".js")||name.endsWith(".wasm"))) {
                        Uri legacy=child(directory,name+".txt");
                        if(legacy!=null)file=Uri.parse(DocumentNames.exact(provider,legacy.toString(),name));
                    }
                    if(seed && binary && (path.equals("/usr/people/guest/demo/sqlite.wasm")||path.equals("/usr/people/guest/demos/sqlite.wasm")) && file!=null && !wasmHeader(file)) {
                        // Preserve malformed earlier text exports before replacing the bundled binary.
                        file=Uri.parse(DocumentNames.exact(provider,file.toString(),"sqlite.wasm.invalid-"+System.currentTimeMillis()+".backup"));
                        file=null;
                    }
                    boolean exists=file!=null;
                    if(file==null) file=Uri.parse(DocumentNames.create(provider,ShareProvider.mime(name),name));
                    if(file==null) throw new IOException("Cannot create file");
                    boolean upgrade=seed && !binary && exists && request.opt("previous") instanceof String && matchesPrevious(file,request.getString("previous"));
                    if(!seed || !exists || upgrade) try(OutputStream output=context.getContentResolver().openOutputStream(file,"wt")) {
                        if(output==null) throw new IOException("Cannot write file");
                        output.write(binary?android.util.Base64.decode(request.getString(seed?"bytes":"text"),android.util.Base64.DEFAULT):request.getString("text").getBytes(StandardCharsets.UTF_8));
                    }
                    result=true;
                }
            } else throw new IOException("Unknown storage operation");
            return new JSONObject().put("ok",result).toString();
        } catch(Exception error) {
            try {return new JSONObject().put("error",error.toString()).toString();} catch(JSONException impossible) {return "{\"error\":\"Storage failure\"}";}
        }
    }
}
