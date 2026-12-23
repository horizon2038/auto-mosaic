package local.automosaic;

import android.app.Activity;
import android.content.Intent;
import android.graphics.*;
import android.net.Uri;
import android.os.Bundle;
import android.view.*;
import android.widget.*;
import java.io.*;
import java.util.concurrent.*;

public final class Editor extends Activity {
    static { System.loadLibrary("auto_mosaic"); }
    private static native void init();
    private static native byte[] open(byte[] data);
    private static native byte[] edit(int action, float x, float y, float u, float v);
    private static native byte[] export();
    private static native int status();

    private static final int OPEN = 1, SAVE = 2;
    private final ExecutorService worker = Executors.newSingleThreadExecutor();
    private Pad pad;
    private TextView hint;
    private Button choose, undo, redo, save;
    private boolean busy;
    private int flags;

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setBackgroundColor(0xff17181f);
        root.setOnApplyWindowInsetsListener((v, i) -> {
            v.setPadding(i.getSystemWindowInsetLeft(), i.getSystemWindowInsetTop(),
                         i.getSystemWindowInsetRight(), i.getSystemWindowInsetBottom());
            return i;
        });
        LinearLayout tools = new LinearLayout(this);
        choose = button(tools, "開く", v -> startActivityForResult(
                new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("image/*")
                        .addCategory(Intent.CATEGORY_OPENABLE), OPEN));
        undo = button(tools, "戻す", v -> change(1));
        redo = button(tools, "やり直す", v -> change(2));
        save = button(tools, "保存", v -> startActivityForResult(
                new Intent(Intent.ACTION_CREATE_DOCUMENT).setType("image/png")
                        .addCategory(Intent.CATEGORY_OPENABLE)
                        .putExtra(Intent.EXTRA_TITLE, "mosaic.png"), SAVE));
        root.addView(tools);
        pad = new Pad();
        root.addView(pad, new LinearLayout.LayoutParams(-1, 0, 1));
        hint = new TextView(this);
        hint.setGravity(Gravity.CENTER);
        hint.setPadding(24, 36, 24, 36);
        hint.setTextColor(0xffcbc1ff);
        root.addView(hint);
        setContentView(root);
        update(false, "画像を開いてください");
    }

    private Button button(LinearLayout bar, String text, View.OnClickListener listener) {
        Button b = new Button(this);
        b.setText(text);
        b.setTextSize(13);
        b.setOnClickListener(listener);
        bar.addView(b, new LinearLayout.LayoutParams(0, -2, 1));
        return b;
    }

    private void update(boolean working, String message) {
        busy = working;
        choose.setEnabled(!busy);
        undo.setEnabled(!busy && (flags & 2) != 0);
        redo.setEnabled(!busy && (flags & 4) != 0);
        save.setEnabled(!busy && (flags & 1) != 0);
        hint.setText(message);
    }

    private void change(int action) {
        perform(() -> edit(action, 0, 0, 0, 0));
    }

    private void perform(Callable<byte[]> work) {
        perform(work, false);
    }

    private void perform(Callable<byte[]> work, boolean saving) {
        update(true, "処理中…");
        worker.execute(() -> {
            try {
                init();
                byte[] png = work.call();
                if (!saving && png == null) throw new IOException();
                Bitmap image = saving ? null : BitmapFactory.decodeByteArray(png, 0, png.length);
                if (!saving && image == null) throw new IOException();
                int state = status();
                runOnUiThread(() -> {
                    flags = state;
                    if (image != null) pad.setImageBitmap(image);
                    update(false, saving ? "保存しました" :
                            (flags & 8) != 0 ? "顔検出に失敗しました。ドラッグで手動追加できます" :
                            "隠したい範囲をドラッグで追加できます");
                });
            } catch (Exception e) {
                runOnUiThread(() -> update(false, "画像を処理できませんでした"));
            }
        });
    }

    @Override protected void onActivityResult(int request, int result, Intent data) {
        super.onActivityResult(request, result, data);
        if (result != RESULT_OK || data == null || data.getData() == null) return;
        Uri uri = data.getData();
        if (request == OPEN) perform(() -> {
            try (InputStream in = getContentResolver().openInputStream(uri);
                 ByteArrayOutputStream out = new ByteArrayOutputStream()) {
                byte[] buf = new byte[32768];
                for (int n; (n = in.read(buf)) != -1;) out.write(buf, 0, n);
                return open(out.toByteArray());
            }
        });
        if (request == SAVE) perform(() -> {
            byte[] png = export();
            if (png == null) throw new IOException();
            try (OutputStream out = getContentResolver().openOutputStream(uri)) {
                out.write(png);
            }
            return null;
        }, true);
    }

    @Override protected void onDestroy() {
        worker.shutdown();
        super.onDestroy();
    }

    private final class Pad extends ImageView {
        final Paint stroke = new Paint();
        final RectF frame = new RectF();
        float x, y, u, v;
        boolean drawing;

        Pad() {
            super(Editor.this);
            setScaleType(ScaleType.FIT_CENTER);
            stroke.setStyle(Paint.Style.STROKE);
            stroke.setStrokeWidth(5);
            stroke.setColor(0xff6ce5d3);
        }

        @Override protected void onDraw(Canvas canvas) {
            super.onDraw(canvas);
            if (drawing) canvas.drawRect(Math.min(x,u), Math.min(y,v), Math.max(x,u), Math.max(y,v), stroke);
        }

        @Override public boolean onTouchEvent(MotionEvent event) {
            if (busy || getDrawable() == null) return false;
            u = event.getX();
            v = event.getY();
            switch (event.getActionMasked()) {
                case MotionEvent.ACTION_DOWN:
                    frame.set(getDrawable().getBounds());
                    getImageMatrix().mapRect(frame);
                    if (!frame.contains(u,v)) return false;
                    x = u; y = v; drawing = true;
                    break;
                case MotionEvent.ACTION_CANCEL:
                    drawing = false;
                    break;
                case MotionEvent.ACTION_UP:
                    drawing = false;
                    if (Math.abs(u-x) > 5 && Math.abs(v-y) > 5) {
                        float a = (x-frame.left)/frame.width(), b = (y-frame.top)/frame.height();
                        float c = (u-frame.left)/frame.width(), d = (v-frame.top)/frame.height();
                        perform(() -> edit(0,a,b,c,d));
                    }
                    break;
            }
            invalidate();
            return true;
        }
    }
}
