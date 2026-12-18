package dev.matrixscr;

// Pure functions shared by the preview, dream and wallpaper.
final class Policy {
    static int fps(int requested, boolean saving, int thermal) {
        if (thermal >= 4) return 1;
        if (thermal >= 3) return 10;
        if (saving || thermal >= 2) return Math.min(requested, 15);
        return requested;
    }
    static int quality(int bits, boolean saving, int thermal) {
        if (thermal >= 3) return bits & ~15;
        if (saving || thermal >= 2) return (bits & ~15) | Math.min(bits & 15, 1);
        return bits;
    }
    static float brightness(int percent, boolean night, int hour, int thermal) {
        if (thermal >= 3 || (night && (hour >= 22 || hour < 7))) return .05f;
        return percent / 100f;
    }
    static int calm(int bits) {
        // Still camera, quarter speed, classic effect.
        return bits & ~0x0ff0f000;
    }
}
