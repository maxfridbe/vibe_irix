package org.vibe.irix;

import android.view.KeyEvent;
import android.view.inputmethod.BaseInputConnection;

/** Translate IME composition into egui events without duplicating committed text. */
public final class KeyboardConnection extends BaseInputConnection {
    private final KeyboardView target;
    private String composing;
    KeyboardConnection(KeyboardView target) {super(target,false);this.target=target;}
    @Override public boolean setComposingText(CharSequence text,int cursor) {
        if(composing==null) target.emit("enabled","");
        composing=text.toString();
        target.emit("preedit",composing);
        return true;
    }
    @Override public boolean commitText(CharSequence text,int cursor) {
        if(composing==null) target.emit("text",text.toString());
        else {target.emit("commit",text.toString());target.emit("disabled","");}
        composing=null;
        return true;
    }
    @Override public boolean finishComposingText() {
        if(composing!=null) {
            target.emit("commit",composing);
            target.emit("disabled","");
            composing=null;
        }
        return true;
    }
    @Override public boolean deleteSurroundingText(int before,int after) {
        finishComposingText();
        for(int i=0;i<Math.min(before,4096);i++) target.emit("key","Backspace");
        for(int i=0;i<Math.min(after,4096);i++) target.emit("key","Delete");
        return true;
    }
    @Override public boolean deleteSurroundingTextInCodePoints(int before,int after) {
        return deleteSurroundingText(before,after);
    }
    @Override public boolean sendKeyEvent(KeyEvent event) {return target.key(event);}
    @Override public boolean performEditorAction(int action) {
        finishComposingText();target.emit("key","Enter");return true;
    }
    @Override public void closeConnection() {finishComposingText();super.closeConnection();}
}
