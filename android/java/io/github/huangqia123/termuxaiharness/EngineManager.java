package io.github.huangqia123.termuxaiharness;

import android.content.Context;
import android.content.res.AssetManager;
import android.util.Log;

import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.ArrayList;
import java.util.List;

/**
 * 内嵌推理引擎：把 assets/engine 里的 llama-server 与依赖库解压到应用私有目录，
 * 有模型时自动拉起本地服务（127.0.0.1:8080）。
 */
public class EngineManager {

    private static final String TAG = "TAH-Engine";
    public static final int PORT = 8080;

    private final Context ctx;
    private final File root;
    private File bin;
    private final File lib;
    private Process proc;
    private volatile boolean wanted;
    /** 最近日志（环形，最多 40 行），用于把启动失败的真实原因回传前端 */
    private static final ArrayList<String> recent = new ArrayList<String>();
    private static final int RECENT_MAX = 80;

    public EngineManager(Context ctx) {
        this.ctx = ctx.getApplicationContext();
        this.root = new File(this.ctx.getFilesDir(), "engine");
        this.bin = new File(root, "llama-server");
        this.lib = new File(root, "lib");
    }

    public File getRoot() {
        return root;
    }

    /** 模型目录：files/models，用户可以往里放 gguf */
    public File getModelsDir() {
        File d = new File(ctx.getFilesDir(), "models");
        if (!d.exists()) d.mkdirs();
        return d;
    }

    public File firstModel() {
        File[] fs = getModelsDir().listFiles();
        if (fs == null) return null;
        for (File f : fs) {
            if (f.isFile() && f.getName().toLowerCase().endsWith(".gguf")) return f;
        }
        return null;
    }

    /**
     * Android 10 起 untrusted_app 域不允许 execve 应用私有目录里的可执行文件
     * （filesDir 下的 llama-server 会被 SELinux 拒绝，报 Permission denied）。
     * 所以二进制必须放在系统管理的 nativeLibraryDir 才能执行，
     * 而 .so 依赖库只是 dlopen，不需要执行权限，仍可从 files/engine/lib 提供。
     */
    private File nativeBin() {
        String dir = ctx.getApplicationInfo().nativeLibraryDir;
        if (dir == null) return null;
        File f = new File(dir, "libllama-server-bin.so");
        return (f.exists() && f.length() > 0) ? f : null;
    }

    private static void log(String line) {
        Log.i(TAG, line);
        synchronized (recent) {
            recent.add(line);
            while (recent.size() > RECENT_MAX) recent.remove(0);
        }
    }

    /** 前端可以拿到最近日志，用来解释为什么起不来 */
    public String recentLog() {
        StringBuilder sb = new StringBuilder();
        synchronized (recent) {
            for (String l : recent) sb.append(l).append('\n');
        }
        return sb.toString();
    }

    /** 首次启动把引擎解压出来 */
    public synchronized boolean installIfNeeded() {
        File nb = nativeBin();
        if (nb != null) {
            // v1.7.5：可执行二进制与 ggml backend 由 PackageManager 解压到 nativeLibraryDir；
            // 其余依赖（libllama*.so / libcrypto.so.3 等，名字不合 lib*.so 规则）仍从 assets 解压到 files/engine/lib。
            this.bin = nb;
            root.mkdirs();
            lib.mkdirs();
            File[] have = lib.listFiles();
            if (have == null || have.length == 0) {
                try {
                    copyAsset("engine/lib", lib);
                    File[] libs = lib.listFiles();
                    if (libs != null) for (File f : libs) f.setReadable(true, false);
                } catch (IOException e) {
                    log("解压依赖库失败: " + e);
                }
            }
            log("引擎二进制: " + nb.getAbsolutePath());
            log("nativeLibraryDir: " + nb.getParent());
            return true;
        }
        if (bin.exists() && bin.length() > 0) {
            bin.setExecutable(true);
            return true;
        }
        try {
            root.mkdirs();
            lib.mkdirs();
            copyAsset("engine");
            bin.setExecutable(true, false);
            File[] libs = lib.listFiles();
            if (libs != null) {
                for (File f : libs) f.setReadable(true, false);
            }
            Log.i(TAG, "engine installed at " + root.getAbsolutePath());
            return true;
        } catch (IOException e) {
            Log.e(TAG, "install failed", e);
            return false;
        }
    }

    private void copyAsset(String dir, File dest) throws IOException {
        AssetManager am = ctx.getAssets();
        String[] names = am.list(dir);
        if (names == null || names.length == 0) return;
        for (String n : names) {
            String path = dir + "/" + n;
            String[] sub = am.list(path);
            if (sub != null && sub.length > 0) {
                copyAsset(path, dest);
            } else {
                File out = new File(dest, n);
                InputStream in = am.open(path);
                OutputStream os = new FileOutputStream(out);
                byte[] b = new byte[8192];
                int k;
                while ((k = in.read(b)) > 0) os.write(b, 0, k);
                in.close();
                os.close();
                out.setReadable(true, false);
            }
        }
    }

    private void copyAsset(String dir) throws IOException {
        AssetManager am = ctx.getAssets();
        String[] names = am.list(dir);
        if (names == null || names.length == 0) {
            copyFile(dir);
            return;
        }
        for (String n : names) {
            copyAsset(dir + "/" + n);
        }
    }

    private void copyFile(String path) throws IOException {
        File out = new File(root, path.substring("engine".length()).replaceFirst("^/", ""));
        out.getParentFile().mkdirs();
        InputStream in = ctx.getAssets().open(path);
        OutputStream os = new FileOutputStream(out);
        byte[] buf = new byte[8192];
        int n;
        while ((n = in.read(buf)) > 0) os.write(buf, 0, n);
        in.close();
        os.close();
        Log.i(TAG, "extracted " + out.getName() + " (" + out.length() / 1048576 + "MB)");
    }

    public synchronized boolean isRunning() {
        return proc != null && proc.isAlive();
    }

    /** 有模型就启动，没有就跳过 */
    public synchronized void startIfModel() {
        startWithOptions(4096, 0, 0);
    }

    /** v1.7.1：上下文、GPU 层数、线程都可配 */
    public synchronized void startWithOptions(int ctxSize, int ngl, int threads0) {
        if (isRunning()) return;
        File model = firstModel();
        if (model == null) {
            Log.i(TAG, "no model yet, engine idle");
            return;
        }
        if (!bin.exists()) {
            Log.w(TAG, "engine binary missing");
            return;
        }
        int threads = threads0 > 0 ? threads0 : Math.max(2, Math.min(6, Runtime.getRuntime().availableProcessors()));
        List<String> cmd = new ArrayList<>();
        cmd.add(bin.getAbsolutePath());
        cmd.add("-m");
        cmd.add(model.getAbsolutePath());
        cmd.add("--host");
        cmd.add("127.0.0.1");
        cmd.add("--port");
        cmd.add(String.valueOf(PORT));
        cmd.add("-c");
        cmd.add(String.valueOf(ctxSize > 0 ? ctxSize : 4096));
        if (ngl > 0) {
            cmd.add("-ngl");
            cmd.add(String.valueOf(ngl));
        }
        cmd.add("-t");
        cmd.add(String.valueOf(threads));
        cmd.add("--no-warmup");

        try {
            ProcessBuilder pb = new ProcessBuilder(cmd);
            pb.directory(root);
            pb.redirectErrorStream(true);
            String nativeDir = ctx.getApplicationInfo().nativeLibraryDir;
            pb.environment().put("LD_LIBRARY_PATH",
                    (nativeDir == null ? "" : nativeDir + ":") + lib.getAbsolutePath());
            // 新版 llama.cpp 的 ggml backend 是运行时 dlopen 的（日志里的
            // "no backends are loaded" 就是它没找到 libggml-cpu.so）。
            // 默认只在可执行文件所在目录找，所以这里把 nativeLibraryDir 显式指出来。
            if (nativeDir != null) {
                // 只给单一路径：这条变量被 ggml 当成"一个目录"，拼冒号会被当成不存在的库名
                pb.environment().put("GGML_BACKEND_PATH", nativeDir);
            }
            pb.environment().put("TMPDIR", ctx.getCacheDir().getAbsolutePath());
            try { new File(ctx.getFilesDir(), "engine.log").delete(); } catch (Exception ignored) { }
            log("启动: " + model.getName() + " ctx=" + ctxSize + " ngl=" + ngl + " t=" + threads);
            proc = pb.start();
            wanted = true;
            Thread pump = new Thread(new Pump(proc));
            pump.setDaemon(true);
            pump.start();
        } catch (IOException e) {
            log("启动失败: " + e);
        }
    }

    public synchronized void stop() {
        wanted = false;
        if (proc != null) {
            proc.destroy();
            proc = null;
        }
    }

    /** 读模型文件头，区分"文件坏了"和"引擎不认" */
    public String modelInfoJson() {
        File m = firstModel();
        if (m == null) return "{\"none\":true}";
        String magic = "?";
        long ver = -1;
        long tensors = -1;
        try {
            java.io.RandomAccessFile raf = new java.io.RandomAccessFile(m, "r");
            byte[] b4 = new byte[4];
            raf.readFully(b4);
            magic = new String(b4, "US-ASCII");
            byte[] v = new byte[4];
            raf.readFully(v);
            ver = (v[0] & 0xFFL) | ((v[1] & 0xFFL) << 8) | ((v[2] & 0xFFL) << 16) | ((v[3] & 0xFFL) << 24);
            byte[] t = new byte[8];
            raf.readFully(t);
            tensors = 0;
            for (int i = 7; i >= 0; i--) tensors = (tensors << 8) | (t[i] & 0xFFL);
            raf.close();
        } catch (Exception e) {
            magic = "read-error:" + e.getClass().getSimpleName();
        }
        return "{\"name\":\"" + m.getName() + "\",\"size\":" + m.length() +
                ",\"magic\":\"" + magic + "\",\"version\":" + ver + ",\"tensors\":" + tensors + "}";
    }

    public String statusJson() {
        File m = firstModel();
        return "{\"installed\":" + (bin.exists()) +
                ",\"size\":" + (m == null ? 0 : m.length()) +
                ",\"running\":" + isRunning() +
                ",\"port\":" + PORT +
                ",\"model\":\"" + (m == null ? "" : m.getName()) + "\"}";
    }

    public interface Progress {
        void onProgress(int percent);
    }

    /** 把用户通过系统文件选择器挑的 gguf 复制到 files/models */
    public String importModel(android.net.Uri uri) {
        return importModel(uri, null);
    }

    public String importModel(android.net.Uri uri, Progress cb) {
        try {
            String name = displayName(uri);
            if (name == null || name.length() == 0) name = "imported.gguf";
            if (!name.toLowerCase().endsWith(".gguf")) {
                return "{\"error\":\"只能导入 .gguf 文件，这个文件名是 " + name + "\"}";
            }
            File out = new File(getModelsDir(), name);
            InputStream in = ctx.getContentResolver().openInputStream(uri);
            if (in == null) return "{\"error\":\"读不到这个文件\"}";
            OutputStream os = new java.io.FileOutputStream(out);
            byte[] buf = new byte[8192];
            int n;
            long total = 0;
            long expected = sizeOf(uri);
            int lastPct = -1;
            while ((n = in.read(buf)) > 0) {
                os.write(buf, 0, n);
                total += n;
                if (cb != null && expected > 0) {
                    int pct = (int) (total * 100 / expected);
                    if (pct != lastPct) {
                        lastPct = pct;
                        cb.onProgress(Math.min(100, pct));
                    }
                }
            }
            if (cb != null) cb.onProgress(100);
            in.close();
            os.close();
            Log.i(TAG, "model imported: " + name + " " + total / 1048576 + "MB");
            return "{\"path\":\"" + out.getAbsolutePath() + "\",\"name\":\"" + name +
                    "\",\"size\":" + total + ",\"dir\":\"" + getModelsDir().getAbsolutePath() + "\"}";
        } catch (Exception e) {
            Log.e(TAG, "import failed", e);
            return "{\"error\":\"导入失败：" + String.valueOf(e.getMessage()).replace("\"", "'") + "\"}";
        }
    }

    private long sizeOf(android.net.Uri uri) {
        android.database.Cursor c = null;
        try {
            c = ctx.getContentResolver().query(uri, null, null, null, null);
            if (c != null && c.moveToFirst()) {
                int idx = c.getColumnIndex(android.provider.OpenableColumns.SIZE);
                if (idx >= 0) return c.getLong(idx);
            }
        } catch (Exception ignored) {
        } finally {
            if (c != null) c.close();
        }
        return 0;
    }

    private String displayName(android.net.Uri uri) {
        android.database.Cursor c = null;
        try {
            c = ctx.getContentResolver().query(uri, null, null, null, null);
            if (c != null && c.moveToFirst()) {
                int idx = c.getColumnIndex(android.provider.OpenableColumns.DISPLAY_NAME);
                if (idx >= 0) return c.getString(idx);
            }
        } catch (Exception ignored) {
        } finally {
            if (c != null) c.close();
        }
        String p = uri.getLastPathSegment();
        return p == null ? "" : p;
    }

    private static class Pump implements Runnable {
        private final Process p;

        Pump(Process p) {
            this.p = p;
        }

        @Override
        public void run() {
            try {
                java.io.BufferedReader br = new java.io.BufferedReader(
                        new java.io.InputStreamReader(p.getInputStream()));
                String line;
                while ((line = br.readLine()) != null) {
                    log(line);
                }
            } catch (Exception ignored) {
            }
        }
    }
}
