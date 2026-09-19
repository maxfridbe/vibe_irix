package org.vibe.irix;

import android.app.*;
import android.content.*;
import android.os.*;
import android.provider.MediaStore;
import java.io.*;
import java.nio.charset.StandardCharsets;

/** Export app-owned reports without needing broad external-storage permission. */
public final class CrashReports {
    private static boolean installed;
    private static volatile String phase="process-start";
    static void stage(Context context,String value) {
        phase=value;
        if(Build.VERSION.SDK_INT<30) return;
        try {
            String summary="version="+context.getPackageManager().getPackageInfo(context.getPackageName(),0).versionName+"; stage="+value;
            ((ActivityManager)context.getSystemService(Context.ACTIVITY_SERVICE)).setProcessStateSummary(summary.getBytes(StandardCharsets.UTF_8));
        } catch(Exception error) {android.util.Log.w("VibeIRIX","Cannot record process stage",error);}
    }
    private static String header(Context context) {
        String version="unknown";
        try {version=context.getPackageManager().getPackageInfo(context.getPackageName(),0).versionName;} catch(Exception ignored) {}
        return "Crash-time version: "+version+"\nStage: "+phase+"\nUTC: "+java.time.Instant.now()+"\nPID: "+android.os.Process.myPid()+"\nDevice: "+Build.MANUFACTURER+" "+Build.MODEL+"\nAndroid: "+Build.VERSION.RELEASE+" / API "+Build.VERSION.SDK_INT+"\n";
    }
    static synchronized void install(Context owner) {
        if(installed) return;
        Context context=owner.getApplicationContext();
        installed=true;
        Thread.UncaughtExceptionHandler previous=Thread.getDefaultUncaughtExceptionHandler();
        Thread.setDefaultUncaughtExceptionHandler((thread,error)-> {
            try {
                StringWriter text=new StringWriter();text.write(header(context));text.write("Thread: "+thread.getName()+"\n\n");error.printStackTrace(new PrintWriter(text));
                File file=new File(context.getFilesDir(),"panic-java-"+System.currentTimeMillis()+".txt");
                try(FileOutputStream output=new FileOutputStream(file)) {output.write(text.toString().getBytes(StandardCharsets.UTF_8));}
            } catch(Exception ignored) {android.util.Log.e("VibeIRIX","Unable to save Java crash",ignored);}
            if(previous!=null) previous.uncaughtException(thread,error);
            else android.os.Process.killProcess(android.os.Process.myPid());
        });
    }
    static void export(Context context,String name,InputStream input) throws Exception {
        String mime=name.endsWith(".tar.gz")?"application/gzip":name.endsWith(".pb")?"application/octet-stream":"text/plain";
        if(Build.VERSION.SDK_INT>=29) {
            ContentValues values=new ContentValues();
            values.put(MediaStore.MediaColumns.DISPLAY_NAME,name);
            values.put(MediaStore.MediaColumns.MIME_TYPE,mime);
            values.put(MediaStore.MediaColumns.RELATIVE_PATH,Environment.DIRECTORY_DOWNLOADS+"/vibeirix/crashes");
            values.put(MediaStore.MediaColumns.IS_PENDING,1);
            android.net.Uri uri=context.getContentResolver().insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI,values);
            if(uri==null) throw new IOException("Cannot create Downloads report");
            try(OutputStream output=context.getContentResolver().openOutputStream(uri)) {copy(input,output);}
            catch(Exception error) {context.getContentResolver().delete(uri,null,null);throw error;}
            values.clear();values.put(MediaStore.MediaColumns.IS_PENDING,0);
            context.getContentResolver().update(uri,values,null,null);
        } else {
            // Android 8/9 uses the granted SAF tree for public export.
            new Storage(context).writeReport(name,input,mime);
        }
    }
    private static void copy(InputStream input,OutputStream output) throws IOException {
        if(input==null || output==null) throw new IOException("Report stream unavailable");
        byte[] buffer=new byte[8192];int count;
        while((count=input.read(buffer))!=-1) output.write(buffer,0,count);
    }
    static synchronized String collect(Context context) {
        int reports=0;
        try {
            File[] pending=context.getFilesDir().listFiles((dir,name)->name.startsWith("panic-") || name.startsWith("startup-"));
            if(pending!=null) for(File file:pending) {
                try(InputStream input=new FileInputStream(file)) {export(context,file.getName(),input);}
                if(!file.delete()) android.util.Log.w("VibeIRIX","Cannot remove exported report");
                reports++;
            }
            if(Build.VERSION.SDK_INT>=30) {
                SharedPreferences prefs=context.getSharedPreferences(Storage.PREFS,0);
                long since=prefs.getLong("reportedExit",0), newest=since;
                ActivityManager manager=(ActivityManager)context.getSystemService(Context.ACTIVITY_SERVICE);
                for(ApplicationExitInfo exit:manager.getHistoricalProcessExitReasons(context.getPackageName(),0,8)) {
                    if(exit.getTimestamp()<=since) continue;
                    newest=Math.max(newest,exit.getTimestamp());
                    if(exit.getReason()!=ApplicationExitInfo.REASON_CRASH && exit.getReason()!=ApplicationExitInfo.REASON_CRASH_NATIVE && exit.getReason()!=ApplicationExitInfo.REASON_ANR && exit.getReason()!=ApplicationExitInfo.REASON_LOW_MEMORY) continue;
                    String base="exit-"+exit.getTimestamp();
                    android.content.pm.PackageInfo installedPackage=context.getPackageManager().getPackageInfo(context.getPackageName(),0);
                    byte[] state=exit.getProcessStateSummary();
                    String crashState=state==null?"unknown (this historical process supplied no version/stage)":new String(state,StandardCharsets.UTF_8);
                    String text="Exported by installed Vibe IRIX "+installedPackage.versionName+" (not necessarily the crashed version)\nCrash-time state: "+crashState+"\nCrash UTC: "+java.time.Instant.ofEpochMilli(exit.getTimestamp())+"\nPackage last updated UTC: "+java.time.Instant.ofEpochMilli(installedPackage.lastUpdateTime)+"\nCrash predates installed package update: "+(exit.getTimestamp()<installedPackage.lastUpdateTime)+"\nFor Java exception details, also send panic-java-*.txt or panic-load-*.txt from this directory.\nDevice: "+Build.MANUFACTURER+" "+Build.MODEL+"\nAndroid: "+Build.VERSION.RELEASE+" / API "+Build.VERSION.SDK_INT+"\nABI: "+java.util.Arrays.toString(Build.SUPPORTED_ABIS)+"\n"+exit.toString()+"\n";
                    export(context,base+".txt",new ByteArrayInputStream(text.getBytes(StandardCharsets.UTF_8)));
                    if(Build.VERSION.SDK_INT>=31) try(InputStream trace=exit.getTraceInputStream()) {
                        if(trace!=null) export(context,base+(exit.getReason()==ApplicationExitInfo.REASON_CRASH_NATIVE?".pb":"-trace.txt"),trace);
                    }
                    reports++;
                }
                prefs.edit().putLong("reportedExit",newest).apply();
            }
            return reports+" new reports exported.\n"+CrashArchive.bundle(context);
        } catch(Exception error) {return "Existing reports kept; export or bundling failed: "+error;}
    }
}
