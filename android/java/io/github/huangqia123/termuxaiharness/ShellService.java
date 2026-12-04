package io.github.huangqia123.termuxaiharness;

import android.app.Service;
import android.content.Intent;
import android.os.IBinder;

import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.util.concurrent.TimeUnit;

/**
 * Shizuku UserService：这个 Service 由 Shizuku 以 shell 身份拉起，
 * 所以在这里 Runtime.exec 天然就是 shell 权限，不需要 root。
 */
public class ShellService extends Service {

    private final IRemoteShell.Stub binder = new IRemoteShell.Stub() {
        @Override
        public String exec(String cmd) {
            return runCmd(cmd, 15000);
        }
    };

    @Override
    public IBinder onBind(Intent intent) {
        return binder;
    }

    private String runCmd(String cmd, int timeoutMs) {
        Process p = null;
        try {
            p = Runtime.getRuntime().exec(new String[]{"sh", "-c", cmd});
            final Process proc = p;
            final ByteArrayOutputStream bos = new ByteArrayOutputStream();
            Thread t = new Thread(new Runnable() {
                public void run() {
                    try {
                        InputStream in = proc.getInputStream();
                        byte[] buf = new byte[4096];
                        int n;
                        while ((n = in.read(buf)) > 0) bos.write(buf, 0, n);
                        InputStream er = proc.getErrorStream();
                        while ((n = er.read(buf)) > 0) {
                            bos.write(buf, 0, n);
                        }
                    } catch (Exception ignored) { }
                }
            });
            t.start();
            if (!p.waitFor(timeoutMs, TimeUnit.MILLISECONDS)) {
                try { p.destroy(); } catch (Exception ignored) { }
                return "错误：命令超时";
            }
            t.join(1200);
            return new String(bos.toByteArray(), "UTF-8");
        } catch (Throwable e) {
            return "错误：" + e;
        } finally {
            if (p != null) try { p.destroy(); } catch (Exception ignored) { }
        }
    }
}
