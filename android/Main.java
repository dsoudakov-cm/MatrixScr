package dev.matrixscr;

import android.app.Activity;
import android.content.Intent;
import android.graphics.drawable.GradientDrawable;
import android.os.Bundle;
import android.provider.Settings;
import android.view.*;
import android.widget.*;
import java.util.Random;

public final class Main extends Activity {
    private Rain rain;
    private android.content.SharedPreferences prefs;
    private static final int ACCENT = 0xff89ffc1;
    private void cycle(LinearLayout menu, String name, String key, String unit, int... choices) {
        Button b = button(menu, "", ACCENT, () -> {});
        Runnable show = () -> {
            int value = prefs.getInt(key,choices[0]);
            b.setText(name + "  ·  " + (value == 0 ? "Unlimited" : value + unit));
        };
        b.setOnClickListener(v -> {
            int index = 0;
            while (index < choices.length && choices[index] != prefs.getInt(key,choices[0])) index++;
            prefs.edit().putInt(key, choices[(index + 1) % choices.length]).apply();
            show.run();
        });
        show.run();
    }

    private void flag(LinearLayout menu, String label, String key, boolean initial) {
        Button b = button(menu, "", ACCENT, () -> {});
        Runnable show = () -> b.setText(label + "  ·  " + (prefs.getBoolean(key,initial) ? "On" : "Off"));
        b.setOnClickListener(v -> {
            prefs.edit().putBoolean(key,!prefs.getBoolean(key,initial)).apply();
            show.run();
        });
        show.run();
    }

    private void controls(LinearLayout menu) {
        button(menu, "Reduced motion", ACCENT, () -> apply(Policy.calm(rain.options)));
        cycle(menu, "Frame limit", "fps", " FPS", 30, 15, 60);
        TextView title = new TextView(this);
        title.setText("S C R E E N   S A V E R");
        title.setTextColor(0xffb0c8bb);
        title.setGravity(Gravity.CENTER);
        title.setPadding(0,dp(16),0,dp(8));
        menu.addView(title);
        Button style = button(menu, "", ACCENT, () -> {});
        Runnable refreshStyle = () -> style.setText(prefs.contains("savedStyle") ?
            "Style pinned  ·  Tap to follow app" : "Follow app  ·  Tap to pin current style");
        style.setOnClickListener(v -> {
            if (prefs.contains("savedStyle")) prefs.edit().remove("savedStyle").apply();
            else prefs.edit().putInt("savedStyle",rain.options).apply();
            refreshStyle.run();
        });
        refreshStyle.run();
        cycle(menu, "Rain intensity", "brightness", "%", 25, 15, 5, 50, 75, 100);
        flag(menu, "Dim to 5% from 22:00 to 07:00", "night", true);
        cycle(menu, "Stop after", "limit", " min", 0, 15, 30, 60, 120);
        flag(menu, "Moving clock and battery", "clock", false);
        button(menu, "Preview style and intensity", ACCENT, () -> {
            Intent preview = new Intent(this, Main.class);
            preview.putExtra("preview",true);
            startActivity(preview);
        });
    }
    private ScrollView sheet;
    private final Button[] rows = new Button[7];
    private final String[][] values = new String[7][];
    private final String[] names = {"Density", "Glyph size", "Palette", "Speed", "Trail", "Camera", "Effect"};
    private int dp(int n) { return Math.round(n * getResources().getDisplayMetrics().density); }

    private Button button(LinearLayout parent, String label, int color, Runnable action) {
        Button b = new Button(this);
        b.setText(label);
        b.setAllCaps(false);
        b.setTextColor(color);
        b.setTextSize(15);
        b.setMinimumHeight(dp(48));
        b.setMinWidth(0);
        b.setMinimumWidth(0);
        b.setMinHeight(dp(48));
        b.setPadding(dp(8), 0, dp(8), 0);
        b.setBackgroundResource(android.R.drawable.list_selector_background);
        b.setOnClickListener(v -> action.run());
        boolean inline = parent.getOrientation() == LinearLayout.HORIZONTAL;
        parent.addView(b, new LinearLayout.LayoutParams(inline ? 0 : -1, -2, inline ? 1 : 0));
        return b;
    }

    private void apply(int bits) {
        rain.options = bits;
        getSharedPreferences("rain", 0).edit().putInt("options", bits).apply();
        refresh();
    }

    private void refresh() {
        for (int i = 0; i < rows.length; i++)
            rows[i].setText(names[i] + "    ·    " + values[i][rain.options >> (4*i) & 15]);
    }

    private void toggle() {
        sheet.setVisibility(sheet.isShown() ? View.GONE : View.VISIBLE);
    }

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        Rain.edgeToEdge(getWindow());
        FrameLayout root = new FrameLayout(this);
        rain = new Rain(this);
        root.addView(rain);
        prefs = getSharedPreferences("rain",0);
        if (getIntent().getBooleanExtra("preview",false)) {
            rain.options = prefs.getInt("savedStyle",rain.options);
            rain.intensity = Policy.brightness(prefs.getInt("brightness",25),prefs.getBoolean("night",true),
                java.util.Calendar.getInstance().get(java.util.Calendar.HOUR_OF_DAY),0);
            rain.setOnClickListener(v -> finish());
            setContentView(root);
            return;
        }
        if (!prefs.getBoolean("intro",false)) {
            Toast.makeText(this,"Tap the rain for controls. Scroll down for screen saver setup.",Toast.LENGTH_LONG).show();
            prefs.edit().putBoolean("intro",true).apply();
        }
        sheet = new ScrollView(this);
        GradientDrawable panel = new GradientDrawable();
        panel.setColor(0xf0081510);
        panel.setCornerRadius(dp(22));
        panel.setStroke(dp(1), 0xff23583a);
        sheet.setBackground(panel);
        LinearLayout menu = new LinearLayout(this);
        menu.setPadding(dp(10), dp(10), dp(10), dp(10));
        menu.setOrientation(LinearLayout.VERTICAL);
        sheet.addView(menu);
        int mint = 0xff89ffc1;
        button(menu, "M A T R I X    /    Close", mint, this::toggle);
        LinearLayout presets = new LinearLayout(this);
        menu.addView(presets);
        button(presets, "Red pill", 0xffff7979, () -> apply(Rain.preset(1)));
        button(presets, "Blue pill", 0xff80caff, () -> apply(Rain.preset(2)));
        button(presets, "Reset", mint, () -> apply(Rain.preset(0)));
        for (int i = 0; i < rows.length; i++) {
            final int index = i, shift = i * 4;
            values[i] = Rain.labels(i).split("[|]");
            rows[i] = button(menu, "", 0xffecfff2, () -> {
                int next = ((rain.options >> shift & 15) + 1) % values[index].length;
                apply((rain.options & ~(15 << shift)) | (next << shift));
            });
        }
        button(menu, "Shuffle", mint, () -> {
            Random rng = new Random();
            int bits = 1 << 28;
            for (int i = 0; i < values.length; i++) bits |= rng.nextInt(values[i].length) << (4*i);
            apply(bits);
        });
        button(menu, "Preview live wallpaper", mint, () -> {
            Intent picker = new Intent(android.app.WallpaperManager.ACTION_CHANGE_LIVE_WALLPAPER);
            picker.putExtra(android.app.WallpaperManager.EXTRA_LIVE_WALLPAPER_COMPONENT,
                new android.content.ComponentName(this, Wall.class));
            try { startActivity(picker); }
            catch (android.content.ActivityNotFoundException e) {
                Toast.makeText(this,"Live wallpaper preview unavailable",Toast.LENGTH_SHORT).show();
            }
        });
        controls(menu);
        button(menu, "Android screen saver settings", mint, () -> {
            try { startActivity(new Intent(Settings.ACTION_DREAM_SETTINGS)); }
            catch (android.content.ActivityNotFoundException e) {
                Toast.makeText(this,"Screen saver settings unavailable",Toast.LENGTH_SHORT).show();
            }
        });
        refresh();
        FrameLayout.LayoutParams box = new FrameLayout.LayoutParams(
            Math.min(dp(360), getResources().getDisplayMetrics().widthPixels - dp(32)), -2, Gravity.CENTER);
        box.setMargins(0, dp(32), 0, dp(32));
        root.addView(sheet, box);
        sheet.setVisibility(View.GONE);
        rain.setOnClickListener(v -> toggle());
        setContentView(root);
    }

    @Override public void onWindowFocusChanged(boolean focus) {
        super.onWindowFocusChanged(focus);
        if (focus) getWindow().getDecorView().setSystemUiVisibility(
            View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION |
            View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN |
            View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_LAYOUT_STABLE);
    }
    @Override public void onResume() { super.onResume(); rain.onResume(); }
    @Override public void onPause() { rain.onPause(); super.onPause(); }
    @Override public void onBackPressed() {
        if (sheet != null && sheet.isShown()) toggle(); else super.onBackPressed();
    }
}
