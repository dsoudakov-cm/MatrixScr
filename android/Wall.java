package dev.matrixscr;

import android.service.wallpaper.WallpaperService;
import android.view.SurfaceHolder;

public final class Wall extends WallpaperService {
    @Override public Engine onCreateEngine() { return new RainEngine(); }

    private final class RainEngine extends Engine {
        // GLSurfaceView registers its renderer against the engine-owned surface.
        private final class Background extends Rain {
            Background() { super(Wall.this); }
            @Override public SurfaceHolder getHolder() { return RainEngine.this.getSurfaceHolder(); }
            void release() { super.onDetachedFromWindow(); }
        }
        private Background renderer;
        @Override public void onCreate(SurfaceHolder holder) {
            super.onCreate(holder);
            renderer = new Background();
            renderer.onPause();
        }
        @Override public void onVisibilityChanged(boolean visible) {
            if (renderer == null) return;
            if (visible) {
                renderer.options = getSharedPreferences("rain",0).getInt("options",Rain.preset(0));
                renderer.onResume();
            } else renderer.onPause();
        }
        @Override public void onDestroy() {
            if (renderer != null) {
                renderer.getHolder().removeCallback(renderer);
                renderer.release();
                renderer = null;
            }
            super.onDestroy();
        }
    }
}
