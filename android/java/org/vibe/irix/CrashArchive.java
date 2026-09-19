package org.vibe.irix;

import android.content.*;
import android.database.Cursor;
import android.net.Uri;
import android.os.Build;
import android.provider.MediaStore;
import java.io.*;
import java.util.*;

/** Bundle previous and newly exported reports; never include older archives. */
final class CrashArchive {
    static String bundle(Context context) throws Exception {
        Map<String,Uri> reports=new TreeMap<>();
        if(Build.VERSION.SDK_INT>=29) {
            Uri collection=MediaStore.Downloads.EXTERNAL_CONTENT_URI;
            String[] columns={MediaStore.MediaColumns._ID,MediaStore.MediaColumns.DISPLAY_NAME};
            String where=MediaStore.MediaColumns.RELATIVE_PATH+" IN (?, ?) AND "+MediaStore.MediaColumns.IS_PENDING+"=0";
            try(Cursor cursor=context.getContentResolver().query(collection,columns,where,new String[]{"Download/vibeirix/crashes/","Download/vibeirix/crashes"},null)) {
                if(cursor==null)throw new IOException("Crash report directory unavailable");
                while(cursor.moveToNext()) {
                    String name=cursor.getString(1);
                    if(report(name))reports.put(name,ContentUris.withAppendedId(collection,cursor.getLong(0)));
                }
            }
        } else {
            Storage storage=new Storage(context);
            org.json.JSONObject reply=new org.json.JSONObject(storage.request("{\"op\":\"list\",\"path\":\"/crashes\"}"));
            if(reply.has("error"))throw new IOException(reply.getString("error"));
            org.json.JSONArray entries=reply.getJSONArray("ok");
            for(int i=0;i<entries.length();i++) {
                org.json.JSONArray entry=entries.getJSONArray(i);String path=entry.getString(0),name=new File(path).getName();
                if(!entry.getBoolean(1)&&report(name))reports.put(name,storage.fileUri(path));
            }
        }
        if(reports.isEmpty())return "No crash logs available to bundle";
        File archive=File.createTempFile("crash-bundle-",".tar.gz",context.getCacheDir());
        File staging=File.createTempFile("crash-entry-",".tmp",context.getCacheDir());
        String name="vibe-irix-crash-logs-"+System.currentTimeMillis()+".tar.gz";
        try {
            try(TarGzip tar=new TarGzip(new FileOutputStream(archive))) {
                for(Map.Entry<String,Uri> report:reports.entrySet()) {
                    try(InputStream input=context.getContentResolver().openInputStream(report.getValue());OutputStream output=new FileOutputStream(staging)) {
                        if(input==null)throw new IOException("Cannot read "+report.getKey());
                        byte[] buffer=new byte[8192];int count;while((count=input.read(buffer))!=-1)output.write(buffer,0,count);
                    }
                    tar.add(report.getKey(),staging);
                }
            }
            try(InputStream input=new FileInputStream(archive)){CrashReports.export(context,name,input);}
        } finally {archive.delete();staging.delete();}
        return "Send "+name+" ("+reports.size()+" logs) from Downloads/vibeirix/crashes";
    }
    private static boolean report(String name) {return name!=null&&(name.endsWith(".txt")||name.endsWith(".pb"));}
}
