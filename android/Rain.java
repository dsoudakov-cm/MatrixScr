package dev.matrixscr;

import android.content.Context;
import android.opengl.GLSurfaceView;
import static android.opengl.GLES20.*;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import javax.microedition.khronos.egl.EGLConfig;
import javax.microedition.khronos.opengles.GL10;

class Rain extends GLSurfaceView implements GLSurfaceView.Renderer {
    static void edgeToEdge(android.view.Window window) {
        int sdk = android.os.Build.VERSION.SDK_INT;
        if (sdk >= 28) {
            android.view.WindowManager.LayoutParams attrs = window.getAttributes();
            attrs.layoutInDisplayCutoutMode = sdk >= 30
                ? android.view.WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
                : android.view.WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
            window.setAttributes(attrs);
        }
        if (sdk >= 30) window.setDecorFitsSystemWindows(false);
    }

    static { System.loadLibrary("matrixscr"); }
    static native String labels(int i);
    static native int preset(int i);
    private static native float atlas(ByteBuffer pixels);
    private static native int frame(ByteBuffer vertices, float aspect, int options);

    volatile int options;
    volatile float intensity = 1f;
    private int intensityUniform;
    private final android.os.PowerManager power;
    private final android.content.SharedPreferences prefs;
    private final android.view.Choreographer ticker = android.view.Choreographer.getInstance();
    private long nextFrame, nextCheck;
    private boolean running;
    private volatile boolean saving;
    private volatile int heat;
    private int fps = 30;

    private final android.view.Choreographer.FrameCallback tick = new android.view.Choreographer.FrameCallback() {
        @Override public void doFrame(long now) {
            if (!running) return;
            if (now >= nextCheck) {
                saving = power.isPowerSaveMode();
                heat = android.os.Build.VERSION.SDK_INT >= 29 ? power.getCurrentThermalStatus() : 0;
                fps = Policy.fps(prefs.getInt("fps", 30), saving, heat);
                nextCheck = now + 2_000_000_000L;
            }
            // Allow for vsync jitter without accumulating timing error or catching up after stalls.
            if (now + 1_000_000 >= nextFrame) {
                long interval = 1_000_000_000L / fps;
                nextFrame = (now - nextFrame >= interval ? now : nextFrame) + interval;
                requestRender();
            }
            ticker.postFrameCallback(this);
        }
    };

    @Override public void onResume() {
        if (running) return;
        super.onResume();
        running = true;
        nextFrame = nextCheck = 0;
        ticker.postFrameCallback(tick);
    }

    @Override public void onPause() {
        running = false;
        ticker.removeFrameCallback(tick);
        super.onPause();
    }

    @Override protected void onDetachedFromWindow() {
        running = false;
        ticker.removeFrameCallback(tick);
        super.onDetachedFromWindow();
    }
    private float aspect = 1, focal;
    private int program;
    private ByteBuffer vertices = allocate(1024 * 1024);
    private static ByteBuffer allocate(int bytes) {
        return ByteBuffer.allocateDirect(bytes).order(ByteOrder.nativeOrder());
    }

    Rain(Context context) {
        super(context);
        power = context.getSystemService(android.os.PowerManager.class);
        prefs = context.getSharedPreferences("rain", 0);
        options = context.getSharedPreferences("rain", 0).getInt("options", preset(0));
        setEGLContextClientVersion(2);
        setRenderer(this);
        setRenderMode(RENDERMODE_WHEN_DIRTY);
    }

    private static int shader(int type, String source) {
        int s = glCreateShader(type);
        glShaderSource(s, source);
        glCompileShader(s);
        int[] ok = new int[1];
        glGetShaderiv(s, GL_COMPILE_STATUS, ok, 0);
        if (ok[0] == 0) throw new IllegalStateException(glGetShaderInfoLog(s));
        return s;
    }

    public void onSurfaceCreated(GL10 unused, EGLConfig config) {
        program = glCreateProgram();
        // Rust packs ARGB. On little-endian ARM the normalized bytes arrive as BGRA.
        int vs = shader(GL_VERTEX_SHADER,
            "attribute vec3 pos; attribute vec4 tint; attribute vec2 uv; uniform vec2 scale; uniform float intensity;" +
            "varying mediump vec2 tex; varying lowp vec3 color;" +
            "void main(){gl_Position=vec4(pos.xy*scale,0.,-pos.z);tex=uv;color=tint.bgr*intensity;}");
        int fs = shader(GL_FRAGMENT_SHADER,
            "precision mediump float; varying mediump vec2 tex; varying lowp vec3 color;" +
            "uniform sampler2D glyphs; void main(){gl_FragColor=vec4(color*texture2D(glyphs,tex).r,1.);}");
        glAttachShader(program, vs);
        glAttachShader(program, fs);
        glBindAttribLocation(program, 0, "pos");
        glBindAttribLocation(program, 1, "tint");
        glBindAttribLocation(program, 2, "uv");
        glLinkProgram(program);
        int[] id = new int[1];
        glGetProgramiv(program, GL_LINK_STATUS, id, 0);
        if (id[0] == 0) throw new IllegalStateException(glGetProgramInfoLog(program));
        glDeleteShader(vs);
        glDeleteShader(fs);
        glUseProgram(program);
        intensityUniform = glGetUniformLocation(program, "intensity");
        ByteBuffer pixels = allocate(512 * 512);
        focal = atlas(pixels);
        glGenTextures(1, id, 0);
        glBindTexture(GL_TEXTURE_2D, id[0]);
        glTexImage2D(GL_TEXTURE_2D, 0, GL_LUMINANCE, 512, 512, 0, GL_LUMINANCE, GL_UNSIGNED_BYTE, pixels);
        glGenerateMipmap(GL_TEXTURE_2D);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR_MIPMAP_LINEAR);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
        glEnable(GL_BLEND);
        glBlendFunc(GL_ONE, GL_ONE);
        for (int i = 0; i < 3; i++) glEnableVertexAttribArray(i);
        glClearColor(0, 0, 0, 1);
    }

    public void onSurfaceChanged(GL10 unused, int w, int h) {
        glViewport(0, 0, w, h);
        aspect = (float)w / Math.max(h, 1);
        glUniform2f(glGetUniformLocation(program, "scale"), focal / aspect, focal);
    }

    public void onDrawFrame(GL10 unused) {
        glClear(GL_COLOR_BUFFER_BIT);
        glUniform1f(intensityUniform, intensity);
        int count = frame(vertices, aspect, Policy.quality(options, saving, heat));
        if (count < 0) {
            vertices = allocate(-count * 2);
            return;
        }
        vertices.position(0);
        glVertexAttribPointer(0, 3, GL_FLOAT, false, 24, vertices);
        vertices.position(12);
        glVertexAttribPointer(1, 4, GL_UNSIGNED_BYTE, true, 24, vertices);
        vertices.position(16);
        glVertexAttribPointer(2, 2, GL_FLOAT, false, 24, vertices);
        glDrawArrays(GL_TRIANGLES, 0, count);
    }
}
