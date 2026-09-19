package org.vibe.irix;
import android.content.Context;
import android.database.Cursor;
import android.net.Uri;
import android.provider.DocumentsContract;
import java.io.IOException;
final class ScopedNames implements DocumentNames.Provider {
        private final Uri directory;
        private final Context context;
        ScopedNames(Context context,Uri directory) {this.context=context;this.directory=directory;}
            public String create(String mime,String name) throws Exception {Uri file=DocumentsContract.createDocument(context.getContentResolver(),directory,mime,name);return file==null?null:file.toString();}
            public String rename(String file,String name) throws Exception {Uri renamed=DocumentsContract.renameDocument(context.getContentResolver(),Uri.parse(file),name);return renamed==null?null:renamed.toString();}
            public String name(String file) throws Exception {
                try(Cursor cursor=context.getContentResolver().query(Uri.parse(file),new String[]{DocumentsContract.Document.COLUMN_DISPLAY_NAME},null,null,null)) {
                    if(cursor==null||!cursor.moveToFirst())throw new IOException("Cannot verify document filename");
                    return cursor.getString(0);
                }
            }
            public void delete(String file) throws Exception {DocumentsContract.deleteDocument(context.getContentResolver(),Uri.parse(file));}
    }
