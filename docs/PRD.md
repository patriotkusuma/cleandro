# Cleandro — Product Requirements Document (PRD v2.0)

| Metadata | Detail |
| --- | --- |
| **Produk** | **Cleandro** — Modern Android Bloatware Analyzer & Performance Optimizer |
| **Versi Dokumen** | v2.0 (Roadmap Pasca-MVP `v0.1.0-mvp` → `v0.2.0` → `v1.0.0`) |
| **Tanggal** | 30 Desember 2026 |
| **Lokasi Proyek** | `E:\projects\cleandro` |
| **Repository** | `https://github.com/patriotkusuma/cleandro` (Apache-2.0, Public) |
| **Stack** | Rust (1.99+ untuk Rune UI) + **Rune** (`anomalyco/rune`, `wgpu`) + ADB |
| **Bahasa (i18n)** | `id`, `en`, `ms`, `zh`, `es` |

---

## 1. Visi & Prinsip Produk

1. **Aman untuk Pengguna Awam & Perbankan:** Default non-destruktif (`pm disable-user --user 0`), backup snapshot otomatis, dan *hard-block guardrail* agar tidak pernah menyebabkan *bootloop* atau mematikan SMS/OTP, Knox, Play Services, kamera/biometrik, atau aplikasi perbankan/pensiun (`Taspen`, `Mandiri Taspen`, `BRImo`, `BPJS`).
2. **Transparan & Offline-First:** Tidak ada telemetri, tidak ada server eksternal, seluruh analisa berjalan lokal di komputer.
3. **UI Modern & Tahan Lama:** Design System berlapis (`theme/tokens.rs` Light/Dark WCAG AA/AAA), native GPU rendering via **Rune**, tanpa WebView/Electron.
4. **Satu Alat untuk Semua HP Populer Indonesia:** Samsung, Xiaomi/Redmi/POCO, OPPO, Realme, Vivo/iQOO, Transsion (Infinix/Tecno/Itel), plus preload regional Indonesia (`com.srin.*`, `com.aura.oobe.samsung.gl`).

---

## 2. Pencapaian yang Sudah Selesai (`v0.1.0-mvp`)

- [x] Cargo workspace terpisah (`core`, `rules`, `i18n`, `ui`) + logo SVG/PNG/`.ico` + GitHub Actions CI.
- [x] ADB locator (custom → `./platform-tools/` → `PATH`) + skrip bundler `scripts/bundle-adb.ps1`.
- [x] Parser performa real-time: RAM, Swap, CPU load, uptime, storage `/data`, `dumpsys diskstats`, baterai, dan suhu/thermal.
- [x] Database JSON bloatware 85+ aturan lintas merek Indonesia + heuristik 4 tingkat risiko + profil *ElderlyBanking* / *Balanced* / *Aggressive*.
- [x] Engine i18n 5 bahasa (`id`, `en`, `ms`, `zh`, `es`) dengan test *key parity*.
- [x] Workflow CLI lengkap (`status`, `scan`, `bloat`, `security`, `export`, `backup`, `backups`, `restore`, `disable`, `enable`).
- [x] Dashboard GUI native GPU **Rune** dengan grafik KPI, *stacked storage chart*, distribusi risiko, CPU load, scroll area, aksi disable/enable per paket, audit overlay, backup/restore, log aktivitas, dan pengaturan 5 bahasa + Light/Dark.

---

## 3. Scope Pengembangan v0.2.0 (Dikerjakan Sekarang)

### 3.1 Audit Keamanan Perbankan Lengkap (`cleandro-core` + UI)
Menditeksi vektor penyalahgunaan paling umum pada malware perbankan Android:
- **Overlay Permission (`SYSTEM_ALERT_WINDOW`)** — aplikasi yang bisa menggambar di atas layar aplikasi bank.
- **Accessibility Services (`enabled_accessibility_services`)** — sering disalahgunakan untuk membaca/menekan layar otomatis.
- **Notification Listeners (`enabled_notification_listeners`)** — berpotensi membaca notifikasi **SMS/OTP**.
- **Active Device Admins (`dumpsys device_policy`)** — aplikasi dengan hak kontrol perangkat yang sulit dihapus.

### 3.2 Power Actions & Optimasi Cepat (`cleandro-core` + Controller + UI)
- **Bulk Clean Safe Bloatware:** 1 tombol **"Bersihkan Semua Aman"** di tab Bloatware (otomatis membuat backup snapshot JSON dulu, hanya menyentuh paket `RiskLevel::Safe` yang aktif & tidak terkunci).
- **Trim Cache (`pm trim-caches`):** membersihkan cache sementara yang aman untuk melegakan ruang.
- **Reboot Cepat (`adb reboot`):** tombol restart cepat di Dashboard (sangat membantu untuk HP dengan *uptime* > 7 hari).
- **Multi-Device Switcher:** pilih cepat perangkat aktif saat lebih dari 1 HP terhubung via ADB.

---

## 4. Roadmap Selanjutnya (`v0.3.0` → `v1.0.0`)

- [ ] **Search Input Real-Time** di tab Bloatware & Keamanan.
- [ ] **Pemindai Folder & File Terbesar (`/sdcard/`)** + helper backup media ke PC (mengatasi storage 90–95% penuh).
- [ ] **Wireless ADB (`adb pair` & `adb connect`)** langsung dari GUI.
- [ ] **Perbandingan *Before vs After*** performa (RAM, Swap, jumlah proses sebelum & sesudah optimasi/restart).
- [ ] **Ekspansi Database Bloatware** dari 85 → **300–500+ aturan** (kurasi *UAD-ng* + regional Indonesia).
- [ ] **Full i18n 5 Bahasa** untuk seluruh label UI yang masih statis.
- [ ] **Icon Window Windows (`build.rs` + `cleandro.ico`)** & **Screenshot UI otomatis (Rune headless)** di `README.md`.
- [ ] **Distribusi Release GUI Windows (`v1.0.0`)** dengan opsi bundel `platform-tools`.
