package dev.matrixscr;

import android.service.dreams.DreamService;
import android.content.SharedPreferences;
import android.os.PowerManager;
import android.os.SystemClock;
import android.widget.FrameLayout;
import android.widget.TextView;
import java.util.Calendar;

public final class Saver extends DreamService {
    private Rain rain;
    private TextView info;
    private SharedPreferences prefs;
    private long started;

    private final Runnable update = new Runnable() {
        @Override public void run() {
            int thermal = android.os.Build.VERSION.SDK_INT >= 29 ?
                getSystemService(PowerManager.class).getCurrentThermalStatus() : 0;
            int minutes = prefs.getInt("limit", 0);
            if (thermal >= 4 || (minutes > 0 && SystemClock.elapsedRealtime() - started >= minutes * 60000L)) {
                finish();
                return;
            }
            int hour = Calendar.getInstance().get(Calendar.HOUR_OF_DAY);
            float brightness = Policy.brightness(prefs.getInt("brightness", 25),
                    prefs.getBoolean("night", true), hour, thermal);
            rain.intensity = brightness;
            if (info != null) {
                info.setAlpha(brightness);
                android.os.BatteryManager battery = getSystemService(android.os.BatteryManager.class);
                int percent = battery.getIntProperty(android.os.BatteryManager.BATTERY_PROPERTY_CAPACITY);
                String time = android.text.format.DateFormat.getTimeFormat(Saver.this).format(new java.util.Date());
                info.setText(time + "    " + percent + "%" + (battery.isCharging() ? "  +" : ""));
                long minute = System.currentTimeMillis() / 60000L;
                info.setTranslationY(((minute % 7) - 3) * rain.getHeight() * .10f);
            }
            rain.postDelayed(this, 5000);
        }
    };

    @Override public void onAttachedToWindow() {
        super.onAttachedToWindow();
        setFullscreen(true);
        Rain.edgeToEdge(getWindow());
        setInteractive(false);
        prefs = getSharedPreferences("rain", 0);
        rain = new Rain(this);
        rain.intensity = Policy.brightness(prefs.getInt("brightness",25), prefs.getBoolean("night",true),
                Calendar.getInstance().get(Calendar.HOUR_OF_DAY),0);
        if (prefs.contains("savedStyle")) rain.options = prefs.getInt("savedStyle", rain.options);
        FrameLayout root = new FrameLayout(this);
        root.addView(rain);
        if (prefs.getBoolean("clock", false)) {
            info = new TextView(this);
            info.setTextColor(0xffdbffea);
            info.setTextSize(24);
            info.setShadowLayer(8,0,0,0xff000000);
            root.addView(info, new FrameLayout.LayoutParams(-2,-2,android.view.Gravity.CENTER));
        }
        setContentView(root);
    }

    @Override public void onDreamingStarted() {
        super.onDreamingStarted();
        started = SystemClock.elapsedRealtime();
        rain.onResume();
        rain.post(update);
    }
    @Override public void onDreamingStopped() {
        if (rain != null) {
            rain.removeCallbacks(update);
            rain.onPause();
        }
        super.onDreamingStopped();
    }
    @Override public void onDetachedFromWindow() {
        if (rain != null) rain.removeCallbacks(update);
        super.onDetachedFromWindow();
    }
}
