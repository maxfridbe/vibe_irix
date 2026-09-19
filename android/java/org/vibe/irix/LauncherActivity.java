package org.vibe.irix;

import android.app.*;
import android.content.*;
import android.net.Uri;
import android.os.*;
import android.provider.DocumentsContract;
import android.widget.*;

/** Java-only recovery screen: usable even if the native library fails to start. */
public final class LauncherActivity extends Activity {
    private TextView status;
    private static final int FOLDER=42;
    @Override public void onCreate(Bundle state) {
        CrashReports.install(this);CrashReports.stage(this,"launcher-create");super.onCreate(state);
        LinearLayout panel=new LinearLayout(this);panel.setOrientation(LinearLayout.VERTICAL);panel.setPadding(24,24,24,24);
        TextView title=new TextView(this);title.setText("Vibe IRIX — Storage & Recovery");title.setTextSize(24);panel.addView(title);
        TextView help=new TextView(this);help.setText("Choose or create Downloads/vibeirix in the folder picker. It mounts at /mnt/android. The built-in IRIX filesystem stays virtual and read-only. No all-files permission is needed.\nExport crash logs here. Folder and graphics changes require fully closing and reopening the app.");panel.addView(help);
        Button folder=new Button(this);folder.setText("Choose Downloads/vibeirix");panel.addView(folder);
        folder.setOnClickListener(v->{
            Intent intent=new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE);
            intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION|Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION|Intent.FLAG_GRANT_PREFIX_URI_PERMISSION);
            if(Build.VERSION.SDK_INT>=26) intent.putExtra(DocumentsContract.EXTRA_INITIAL_URI,Uri.parse("content://com.android.externalstorage.documents/document/primary%3ADownload%2Fvibeirix"));
            startActivityForResult(intent,FOLDER);
        });
        SharedPreferences prefs=getSharedPreferences(Storage.PREFS,0);
        CheckBox graphics=new CheckBox(this);graphics.setText("Compatibility graphics (OpenGL ES)");graphics.setChecked(prefs.getBoolean("gles",true));panel.addView(graphics);
        graphics.setOnCheckedChangeListener((button,value)->prefs.edit().putBoolean("gles",value).apply());
        CheckBox audio=new CheckBox(this);audio.setText("Enable hardware audio (off for crash diagnosis)");audio.setChecked(prefs.getBoolean("audio",false));panel.addView(audio);
        audio.setOnCheckedChangeListener((button,value)->prefs.edit().putBoolean("audio",value).apply());
        Button start=new Button(this);start.setText("Start desktop");panel.addView(start);
        start.setOnClickListener(v->startActivity(new Intent(this,VibeActivity.class)));
        Button reports=new Button(this);reports.setText("Export crash reports (.tar.gz)");panel.addView(reports);
        status=new TextView(this);panel.addView(status);
        reports.setOnClickListener(v->collect());
        ScrollView scroll=new ScrollView(this);scroll.addView(panel);setContentView(scroll);CrashReports.stage(this,"launcher-ready");collect();
    }
    private void collect() {
        status.setText("Collecting reports…");
        new Thread(()-> {String result=CrashReports.collect(this);runOnUiThread(()->status.setText(result+"\nStorage: "+(Storage.tree(this)==null?"not selected (private virtual files)":Storage.tree(this).toString())));},"irix-reports").start();
    }
    @Override protected void onActivityResult(int request,int result,Intent data) {
        super.onActivityResult(request,result,data);
        if(request!=FOLDER || result!=RESULT_OK || data==null || data.getData()==null) return;
        Uri tree=data.getData();
        try {
            getContentResolver().takePersistableUriPermission(tree,data.getFlags()&(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION));
            getSharedPreferences(Storage.PREFS,0).edit().putString(Storage.TREE,tree.toString()).apply();
            status.setText("Folder connected. Fully close and reopen the app to initialize its IRIX directories.");
        } catch(Exception error) {status.setText("Could not grant folder access: "+error);}
    }
}
