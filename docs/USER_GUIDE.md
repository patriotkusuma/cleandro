# Panduan Pengguna Cleandro

Panduan singkat ini menjelaskan cara memasang, menghubungkan HP Android, menganalisa performa & bloatware, serta memulihkan aplikasi dengan aman menggunakan **Cleandro**.

---

## 1. Persiapan di HP Android

1. Buka **Settings → About phone → Software information**.
2. Ketuk **Build number** sebanyak **7 kali** hingga muncul *Developer mode has been turned on*.
3. Kembali ke **Settings → Developer options**, lalu aktifkan **USB debugging**.
4. Hubungkan HP ke komputer melalui kabel USB.
5. Saat muncul popup **"Allow USB debugging?"**, centang *Always allow from this computer* (opsional) lalu ketuk **Allow / Izinkan**.

---

## 2. Memilih Sumber ADB

Cleandro mencari binary `adb` secara otomatis dengan urutan:
1. Path kustom yang ditentukan pengguna.
2. Folder lokal **`./platform-tools/adb.exe`** (bisa diunduh via `scripts/bundle-adb.ps1`).
3. `adb` yang sudah terdaftar di `PATH` sistem.

Untuk mengunduh bundel resmi Android SDK Platform-Tools (Windows):
```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\bundle-adb.ps1
```

---

## 3. Menjalankan Cleandro

### A. Mode GUI Desktop (Rune, Rust ≥ 1.99)
```powershell
cd E:\projects\cleandro
cargo run -p cleandro-ui --features rune-ui
```
Fitur di GUI:
- **Dashboard:** KPI RAM, Swap, Storage, Baterai/Suhu, *stacked storage breakdown chart*, distribusi risiko aplikasi, CPU load, serta tombol **Bersihkan Aman**, **Trim Cache**, dan **Restart HP**.
- **Bloatware & Optimasi:** filter risiko berwarna, tombol **Nonaktifkan / Aktifkan** per paket, dan **Bersihkan Semua Aman** (otomatis backup JSON terlebih dahulu).
- **Keamanan & Izin:** audit **Overlay (`SYSTEM_ALERT_WINDOW`)**, **Accessibility Services**, **Notification Listeners (OTP)**, **Active Device Admins**, serta daftar paket yang dikunci profil aktif.
- **Backup & Restore:** buat snapshot JSON, ekspor laporan `.md`, dan pulihkan (*restore*) dari snapshot.
- **Pengaturan:** ganti **5 bahasa (`id`, `en`, `ms`, `zh`, `es`)** dan tema **Dark / Light Mode**.

### B. Mode CLI (Semua Platform, Binary Rilis)
```powershell
cleandro status
cleandro scan --profile elderly_banking --lang id
cleandro bloat safe
cleandro security
cleandro export
cleandro backup
cleandro backups
cleandro restore .\backups\<nama_file>.json
cleandro disable <package_id...>
cleandro enable <package_id...>
```

---

## 4. Memahami Profil Keamanan

| Profil | Cocok Untuk | Perlindungan Utama |
| --- | --- | --- |
| **`elderly_banking`** *(Default)* | Orang tua, pensiunan, pengguna aktif mobile banking | Mengunci SMS/OTP, Knox, Play Services, kamera/biometrik, anti-spam telepon (`com.hiya.star`), pelacak HP (`samsung.android.app.find`), dan seluruh aplikasi bank/e-wallet/pemerintahan Indonesia. |
| **`balanced`** | Penggunaan harian | Tetap mengunci inti sistem & bank utama, lebih fleksibel untuk fitur opsional. |
| **`aggressive`** | Power user | Hanya mengunci `HARD_BLOCKED_PACKAGES` & sistem inti anti-bootloop. |

---

## 5. Cara Memulihkan Aplikasi

Semua aksi default Cleandro memakai **`pm disable-user --user 0`** (bukan hapus permanen). Jika ingin mengaktifkan kembali paket tertentu:
- Lewat GUI: buka tab **Bloatware**, cari paketnya, lalu klik **Aktifkan** (atau gunakan **↺ Restore** di tab **Backup & Restore**).
- Lewat CLI: `cleandro enable <nama_paket>`.
- Setelah menonaktifkan bloatware, **restart HP sekali** agar semua layanan latar belakang berhenti bersih.

---

## 6. FAQ Singkat

- **Apakah perlu root?** Tidak. Semua perintah memakai ADB standar (`--user 0`).
- **Apakah aman untuk BRImo, BCA, Livin, Taspen?** Ya. Seluruh aplikasi tersebut masuk daftar *whitelist* yang otomatis terkunci di profil default **`elderly_banking`**.
- **Kenapa penyimpanan masih penuh setelah disable bloatware?** Menonaktifkan bloatware menghemat RAM, baterai, dan menghilangkan gangguan — bukan menghapus video/foto. Gunakan grafik **Distribusi Penyimpanan** di Dashboard untuk melihat apakah Video/Foto yang mendominasi.
