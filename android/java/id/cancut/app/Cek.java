package id.cancut.app;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.job.JobInfo;
import android.app.job.JobParameters;
import android.app.job.JobScheduler;
import android.app.job.JobService;
import android.content.ComponentName;
import android.content.Context;
import android.content.SharedPreferences;
import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import org.json.JSONObject;

/** Cek versi baru secara berkala, juga saat aplikasi ditutup. Hanya memberi tahu:
 *  tanda tangan pembaruan diperiksa aplikasi sebelum apa pun diunduh. */
public class Cek extends JobService {
    private static final int TUGAS = 41;

    /** Alamat kosong berarti pengecekan otomatis dimatikan. */
    static void jadwalkan(Context c, String alamat) {
        JobScheduler js = c.getSystemService(JobScheduler.class);
        SharedPreferences s = c.getSharedPreferences("pembaruan", MODE_PRIVATE);
        String lama = s.getString("alamat", "");
        s.edit().putString("alamat", alamat).apply();
        if (alamat.isEmpty()) {
            js.cancel(TUGAS);
        } else if (!alamat.equals(lama) || js.getPendingJob(TUGAS) == null) {
            js.schedule(new JobInfo.Builder(TUGAS, new ComponentName(c, Cek.class))
                    .setRequiredNetworkType(JobInfo.NETWORK_TYPE_ANY)
                    .setPeriodic(6 * 3600_000L)
                    .setPersisted(true)
                    .build());
        }
    }

    static void beritahu(Context c, String versi) {
        NotificationManager m = c.getSystemService(NotificationManager.class);
        m.createNotificationChannel(new NotificationChannel("pembaruan", "Pembaruan", NotificationManager.IMPORTANCE_HIGH));
        PendingIntent buka = PendingIntent.getActivity(c, 0,
                c.getPackageManager().getLaunchIntentForPackage(c.getPackageName()), PendingIntent.FLAG_IMMUTABLE);
        m.notify(77, new Notification.Builder(c, "pembaruan")
                .setSmallIcon(c.getApplicationInfo().icon)
                .setContentTitle("Cucut " + versi + " tersedia")
                .setContentText("Ketuk untuk membuka dan memasang pembaruan.")
                .setContentIntent(buka)
                .setOnlyAlertOnce(true)
                .setAutoCancel(true)
                .build());
    }

    @Override
    public boolean onStartJob(JobParameters p) {
        new Thread(() -> {
            try {
                periksa();
                jobFinished(p, false);
            } catch (Exception e) {
                jobFinished(p, true);
            }
        }).start();
        return true;
    }

    @Override
    public boolean onStopJob(JobParameters p) {
        return true;
    }

    private void periksa() throws Exception {
        SharedPreferences s = getSharedPreferences("pembaruan", MODE_PRIVATE);
        String a = s.getString("alamat", "").replaceAll("/+$", "");
        if (!a.startsWith("https://")) {
            return;
        }
        // Aturan alamat sama dengan src/update.rs.
        if (a.startsWith("https://github.com/") && a.split("/").length == 5) {
            a += "/releases/latest/download";
        } else if (a.endsWith(".json")) {
            a = a.substring(0, a.lastIndexOf('/'));
        }
        HttpURLConnection h = (HttpURLConnection) new URL(a + "/pembaruan-android.json").openConnection();
        h.setConnectTimeout(15000);
        h.setReadTimeout(30000);
        ByteArrayOutputStream isi = new ByteArrayOutputStream();
        try (InputStream in = h.getInputStream()) {
            byte[] b = new byte[8192];
            for (int n; (n = in.read(b)) > 0 && isi.size() < 262144; ) {
                isi.write(b, 0, n);
            }
        } finally {
            h.disconnect();
        }
        String versi = new JSONObject(new JSONObject(isi.toString("UTF-8")).getString("release")).getString("version");
        String kini = getPackageManager().getPackageInfo(getPackageName(), 0).versionName;
        // Satu versi cukup diberitahukan sekali.
        if (angka(versi) > angka(kini) && !versi.equals(s.getString("diberitahu", ""))) {
            beritahu(this, versi);
            s.edit().putString("diberitahu", versi).apply();
        }
    }

    private static long angka(String v) {
        String[] p = v.split("\\.");
        return Long.parseLong(p[0]) * 1_000_000_000_000L + Long.parseLong(p[1]) * 1_000_000L + Long.parseLong(p[2]);
    }
}
