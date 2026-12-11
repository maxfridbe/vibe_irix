package org.vibe.irix;

import android.app.NativeActivity;
import android.content.*;
import android.os.Bundle;
import java.io.*;
import java.nio.charset.StandardCharsets;

public final class VibeActivity extends NativeActivity {
    private Storage storage;
    private KeyboardView keyboard;
    @Override public void onCreate(Bundle state) {
        CrashReports.install(this);CrashReports.stage(this,"native-activity-create");storage=new Storage(this);
        try {
            try(FileOutputStream out=new FileOutputStream(new File(getFilesDir(),"startup-"+System.currentTimeMillis()+".txt"))) {
                out.write(("Starting native desktop\nAndroid "+android.os.Build.VERSION.RELEASE+"\nDevice "+android.os.Build.MODEL+"\nGLES="+compatibilityGraphics()+"\nAudio="+hardwareAudio()+"\n").getBytes(StandardCharsets.UTF_8));
            }
        } catch(IOException error) {android.util.Log.w("VibeIRIX","Cannot write startup marker",error);}
        try {
            CrashReports.stage(this,"native-library-load");
            super.onCreate(state);
            applyFullscreen();
            keyboard=new KeyboardView(this);
            addContentView(keyboard,new android.view.ViewGroup.LayoutParams(1,1));
            getWindow().setSoftInputMode(
                android.view.WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_HIDDEN
                | android.view.WindowManager.LayoutParams.SOFT_INPUT_ADJUST_NOTHING);
            CrashReports.stage(this,"native-activity-created");
        } catch(RuntimeException | Error error) {
            try(FileOutputStream out=new FileOutputStream(new File(getFilesDir(),"panic-load-"+System.currentTimeMillis()+".txt"))) {
                StringWriter text=new StringWriter();error.printStackTrace(new PrintWriter(text));out.write(text.toString().getBytes(StandardCharsets.UTF_8));
            } catch(IOException writeError) {android.util.Log.e("VibeIRIX","Could not save startup exception",writeError);}
            throw error;
        }
    }
    @Override protected void onResume() {
        super.onResume();
        applyFullscreen();
        setLauncherOverlayVisible(false);
    }
    @Override protected void onPause() {
        setLauncherOverlayVisible(true);
        super.onPause();
    }
    @Override public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) applyFullscreen();
    }
    private void applyFullscreen() {
        getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_FULLSCREEN);
        android.view.View decor = getWindow().getDecorView();
        if (decor != null) {
            decor.setSystemUiVisibility(
                android.view.View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                | android.view.View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                | android.view.View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                | android.view.View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                | android.view.View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                | android.view.View.SYSTEM_UI_FLAG_FULLSCREEN
            );
        }
    }
    private void setLauncherOverlayVisible(boolean visible) {
        final String val = visible ? "true" : "false";
        new Thread(() -> {
            try {
                new ProcessBuilder(
                    "/system/xbin/su", "0", "am", "broadcast",
                    "-a", "com.vibecoding.frame159klauncher.SET_OVERLAY_VISIBLE",
                    "--ez", "visible", val
                ).start();
            } catch (Exception ignored) {
                Intent intent = new Intent("com.vibecoding.frame159klauncher.SET_OVERLAY_VISIBLE");
                intent.setPackage("com.vibecoding.frame159klauncher");
                intent.putExtra("visible", visible);
                sendBroadcast(intent);
            }
        }, "overlay-toggle").start();
    }
    public String openRecovery() {
        runOnUiThread(()->startActivity(new Intent(this,LauncherActivity.class)));
        return "";
    }
    public String keyboardState(String state) {
        // In-app on-screen keyboard handles text entry; keep Android system IME hidden.
        runOnUiThread(()-> {
            if (keyboard != null) keyboard.activate(false, false);
        });
        return "";
    }
    public String keyboardEvents() {
        return keyboard != null ? keyboard.drain() : "[]";
    }
    public String systemTime() {
        java.text.SimpleDateFormat sdf = new java.text.SimpleDateFormat("yyyy-MM-dd'T'HH:mm:ssXXX", java.util.Locale.US);
        return sdf.format(new java.util.Date());
    }
    public String storageRequest(String json) {return storage.request(json);}
    public boolean compatibilityGraphics() {return getSharedPreferences(Storage.PREFS,0).getBoolean("gles",true);}
    public boolean hardwareAudio() {return getSharedPreferences(Storage.PREFS,0).getBoolean("audio",false);}
    public String clipboardText() {
        ClipboardManager clipboard=(ClipboardManager)getSystemService(CLIPBOARD_SERVICE);
        ClipData clip=clipboard.getPrimaryClip();
        if(clip==null || clip.getItemCount()==0) return "";
        CharSequence text=clip.getItemAt(0).coerceToText(this);
        return text==null?"":text.toString();
    }
    public String shareRequest(String json) {
        try {
            org.json.JSONObject request=new org.json.JSONObject(json);
            String path=request.getString("path");
            android.net.Uri uri=!request.isNull("mountedPath")?storage.fileUri(request.getString("mountedPath")):ShareProvider.cache(this,path,android.util.Base64.decode(request.getString("bytes"),android.util.Base64.DEFAULT));
            Intent send=new Intent(Intent.ACTION_SEND);
            send.setType(ShareProvider.mime(path));
            send.putExtra(Intent.EXTRA_STREAM,uri);
            send.setClipData(ClipData.newRawUri("Vibe IRIX file",uri));
            send.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
            runOnUiThread(()-> {
                try {startActivity(Intent.createChooser(send,"Send file"));}
                catch(RuntimeException error) {android.widget.Toast.makeText(this,"Could not share file: "+error.getMessage(),android.widget.Toast.LENGTH_LONG).show();}
            });
            return "";
        } catch(Exception error) {return error.toString();}
    }

}
