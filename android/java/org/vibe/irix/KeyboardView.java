package org.vibe.irix;

import android.content.Context;
import android.text.InputType;
import android.view.KeyEvent;
import android.view.View;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.InputMethodManager;
import java.util.concurrent.ConcurrentLinkedQueue;
import org.json.JSONArray;

/** A non-rendering IME endpoint; egui retains text, selection and rendering. */
public final class KeyboardView extends View {
    private final ConcurrentLinkedQueue<JSONArray> events=new ConcurrentLinkedQueue<>();
    private boolean editing;
    public KeyboardView(Context context) {
        super(context);
        setFocusable(false);
        setFocusableInTouchMode(false);
    }
    void emit(String kind,String text) {events.add(new JSONArray().put(kind).put(text));}
    String drain() {
        JSONArray batch=new JSONArray();
        JSONArray event;
        while((event=events.poll())!=null) batch.put(event);
        return batch.toString();
    }
    void activate(boolean enabled,boolean tapped) {
        boolean changed=editing!=enabled;
        editing=enabled;
        InputMethodManager manager=(InputMethodManager)getContext().getSystemService(Context.INPUT_METHOD_SERVICE);
        if(enabled && (changed || tapped)) {
            setFocusable(true);
            setFocusableInTouchMode(true);
            requestFocus();
            if(changed) manager.restartInput(this);
            manager.showSoftInput(this,InputMethodManager.SHOW_IMPLICIT);
        } else if(!enabled && changed) {
            manager.hideSoftInputFromWindow(getWindowToken(),0);
            clearFocus();
            setFocusable(false);
            setFocusableInTouchMode(false);
        }
    }
    @Override public boolean onCheckIsTextEditor() {return editing;}
    @Override public InputConnection onCreateInputConnection(EditorInfo info) {
        // The desktop edits commands, paths and code: preserve literal punctuation/spaces.
        // Visible-password is an IME hint only; egui continues to display normal text.
        // Keep multiline and Unicode input; do not force an ASCII-only keyboard.
        info.inputType=InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD
            |InputType.TYPE_TEXT_FLAG_MULTI_LINE|InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS;
        info.imeOptions=EditorInfo.IME_FLAG_NO_EXTRACT_UI|EditorInfo.IME_FLAG_NO_FULLSCREEN
            |EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING|EditorInfo.IME_ACTION_NONE;
        info.initialSelStart=info.initialSelEnd=0;
        return new KeyboardConnection(this);
    }
    @Override public boolean onKeyDown(int code,KeyEvent event) {
        return editing && key(event) || super.onKeyDown(code,event);
    }
    @Override public boolean onKeyUp(int code,KeyEvent event) {
        return editing && code!=KeyEvent.KEYCODE_BACK || super.onKeyUp(code,event);
    }
    boolean key(KeyEvent event) {
        if(event.getKeyCode()==KeyEvent.KEYCODE_BACK) return false;
        if(event.getAction()!=KeyEvent.ACTION_DOWN) return true;
        switch(event.getKeyCode()) {
            case KeyEvent.KEYCODE_DEL: emit("key","Backspace");return true;
            case KeyEvent.KEYCODE_FORWARD_DEL: emit("key","Delete");return true;
            case KeyEvent.KEYCODE_ENTER: emit("key","Enter");return true;
            case KeyEvent.KEYCODE_TAB: emit("key","Tab");return true;
            case KeyEvent.KEYCODE_DPAD_LEFT: emit("key","ArrowLeft");return true;
            case KeyEvent.KEYCODE_DPAD_RIGHT: emit("key","ArrowRight");return true;
            case KeyEvent.KEYCODE_DPAD_UP: emit("key","ArrowUp");return true;
            case KeyEvent.KEYCODE_DPAD_DOWN: emit("key","ArrowDown");return true;
            default:
                int character=event.getUnicodeChar();
                if(character!=0 && Character.isValidCodePoint(character)) {
                    emit("text",new String(Character.toChars(character)));return true;
                }
                return false;
        }
    }
}
