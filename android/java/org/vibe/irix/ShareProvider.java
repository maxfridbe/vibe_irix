package org.vibe.irix;

import android.content.*;
import android.database.Cursor;
import android.database.MatrixCursor;
import android.net.Uri;
import android.os.ParcelFileDescriptor;
import android.provider.OpenableColumns;
import android.webkit.MimeTypeMap;
import java.io.*;
import java.nio.charset.StandardCharsets;

/** Read-only, grant-based access to a private share copy. Not exported publicly. */
public final class ShareProvider extends ContentProvider {
    static Uri cache(Context context,String name,byte[] bytes) throws IOException {
        name=new File(name).getName();
        if(name.isEmpty()||name.equals(".")||name.equals("..")) name="document.txt";
        File directory=new File(context.getCacheDir(),"share/"+java.util.UUID.randomUUID());
        if(!directory.mkdirs()) throw new IOException("Cannot create share directory");
        File file=new File(directory,name);
        try(OutputStream output=new FileOutputStream(file)) {output.write(bytes);}
        return new Uri.Builder().scheme("content").authority(context.getPackageName()+".share").appendPath(directory.getName()).appendPath(name).build();
    }
    private File file(Uri uri) throws FileNotFoundException {
        try {
            if(uri.getPathSegments().size()!=2) throw new IOException("Invalid shared path");
            File root=new File(getContext().getCacheDir(),"share").getCanonicalFile();
            File file=new File(root,uri.getPathSegments().get(0)+"/"+uri.getPathSegments().get(1)).getCanonicalFile();
            if(!file.getPath().startsWith(root.getPath()+File.separator)||!file.isFile()) throw new IOException("Shared file unavailable");
            return file;
        } catch(IOException error) {throw new FileNotFoundException(error.getMessage());}
    }
    static String mime(String name) {
        String lower=name.toLowerCase(java.util.Locale.ROOT);
        if(lower.endsWith(".ts"))return "text/plain";
        if(lower.endsWith(".js"))return "application/javascript";
        if(lower.endsWith(".mjs"))return "application/octet-stream";
        if(lower.endsWith(".wasm"))return "application/wasm";
        if(lower.endsWith(".md"))return "text/markdown";
        if(lower.endsWith(".showcase"))return "application/octet-stream";
        int dot=name.lastIndexOf('.');
        String type=dot<0?null:MimeTypeMap.getSingleton().getMimeTypeFromExtension(name.substring(dot+1).toLowerCase(java.util.Locale.ROOT));
        return type==null?"application/octet-stream":type;
    }
    @Override public boolean onCreate() {return true;}
    @Override public String getType(Uri uri) {return mime(uri.getLastPathSegment());}
    @Override public ParcelFileDescriptor openFile(Uri uri,String mode) throws FileNotFoundException {
        if(!mode.equals("r")) throw new FileNotFoundException("Shared files are read-only");
        return ParcelFileDescriptor.open(file(uri),ParcelFileDescriptor.MODE_READ_ONLY);
    }
    @Override public Cursor query(Uri uri,String[] projection,String selection,String[] args,String order) {
        String[] columns=projection==null?new String[]{OpenableColumns.DISPLAY_NAME,OpenableColumns.SIZE}:projection;
        MatrixCursor cursor=new MatrixCursor(columns);
        try {
            File file=file(uri);Object[] values=new Object[columns.length];
            for(int i=0;i<columns.length;i++) values[i]=columns[i].equals(OpenableColumns.DISPLAY_NAME)?file.getName():columns[i].equals(OpenableColumns.SIZE)?file.length():null;
            cursor.addRow(values);
        } catch(FileNotFoundException ignored) { /* Empty cursor for an expired share. */ }
        return cursor;
    }
    @Override public Uri insert(Uri uri,ContentValues values) {throw new UnsupportedOperationException("Read only");}
    @Override public int update(Uri uri,ContentValues values,String selection,String[] args) {throw new UnsupportedOperationException("Read only");}
    @Override public int delete(Uri uri,String selection,String[] args) {throw new UnsupportedOperationException("Read only");}
}
