# Cleandro

<p align="center">
  <img src="assets/brand/cleandro-logo.svg" alt="Cleandro Logo" width="280" />
</p>

<p align="center">
  <strong>Modern, safe, open-source Android bloatware analyzer &amp; performance optimizer — built with Rust &amp; Rune.</strong>
</p>

<p align="center">
  <a href="https://github.com/patriotkusuma/cleandro/actions/workflows/ci.yml"><img src="https://github.com/patriotkusuma/cleandro/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-0D9488.svg" alt="License" /></a>
</p>

---

## Tentang Cleandro (ID)

**Cleandro** adalah aplikasi open-source berbasis **Rust** dan **Rune** (`wgpu`, native GPU UI tanpa WebView) untuk menganalisa performa, mendeteksi potensi bloatware dari merek HP populer di Indonesia (**Samsung, Xiaomi/Redmi/POCO, OPPO, Realme, Vivo/iQOO, Infinix/Tecno/Itel**), menilai tingkat keamanan setiap paket, serta menonaktifkan (`disable-user`) dan memulihkan (*restore*) aplikasi dengan aman via ADB.

- **Aman & Reversible by Default** — menggunakan `pm disable-user --user 0`, bukan hapus permanen, dengan backup JSON otomatis sebelum perubahan.
- **Profil Aman Lansia & Perbankan** — mengunci SMS/OTP, Knox, Play Services, kamera/biometrik, anti-spam telepon (`com.hiya.star`), pelacak HP (`samsung.android.app.find`), dan aplikasi perbankan/pensiun (`Taspen`, `Mandiri Taspen`, `BRImo`, `BPJS`).
- **190+ Aturan Database Bloatware** — Samsung (`XID`), Xiaomi/Redmi/POCO (MIUI/HyperOS), OPPO/Realme (ColorOS/Realme UI), Vivo/iQOO, Transsion (Infinix/Tecno/Itel), layanan background Meta/Microsoft/Google/Amazon, regional ID (`com.srin.*`, `com.aura.oobe.samsung.gl`), plus *whitelist* bank/e-wallet/layanan publik Indonesia (`BCA`, `Livin`, `wondr`, `BSI`, `BRImo`, `Mandiri Taspen`, `Taspen`, `BPJS`, `SATUSEHAT`, `DJP`).
- **Audit Keamanan Perbankan Lengkap** — mendeteksi izin overlay (`SYSTEM_ALERT_WINDOW`), *Accessibility Services*, *Notification Listeners* (OTP), *Active Device Admins*, *sideload* non-Play Store, dan partisi preload (`/prism/`, `/preload/`, `/cust/`).
- **Dashboard GUI Native GPU (Rune)** — grafik KPI (RAM, Swap, Storage, Baterai/Suhu), *stacked storage breakdown chart*, distribusi risiko aplikasi, CPU load, *multi-device switcher*, *bulk clean* bloatware aman, `Trim Cache`, `Restart HP`, backup/restore snapshot, & ekspor laporan Markdown.
- **5 Bahasa (i18n)** — Indonesia (`id`), English (`en`), Melayu (`ms`), 简体中文 (`zh`), Español (`es`).
- **ADB Bundler + System Fallback** — mendukung `./platform-tools/` lokal atau `adb` di `PATH` sistem.
- **Offline-First & Tanpa Telemetri** — semua analisa berjalan lokal di komputer Anda.

## Quick Start

### 1. Siapkan ADB (opsional jika sudah ada di `PATH`)
```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\bundle-adb.ps1
```

### 2. Jalankan Cleandro (CLI — berjalan di Rust 1.88+)
```powershell
# Cek status perangkat
cargo run -p cleandro-ui -- status

# Scan performa, bloatware & audit keamanan (bahasa: id|en|ms|zh|es)
cargo run -p cleandro-ui -- scan --profile elderly_banking --lang id

# Backup daftar paket ke ./backups/
cargo run -p cleandro-ui -- backup

# Nonaktifkan paket (otomatis backup dulu, menolak paket terkunci)
cargo run -p cleandro-ui -- disable com.aura.oobe.samsung.gl com.facebook.appmanager

# Aktifkan kembali paket
cargo run -p cleandro-ui -- enable com.aura.oobe.samsung.gl
```

### 3. Jalankan GUI Desktop Native GPU (Rune)
> **Catatan:** Commit `anomalyco/rune` (`c69112b4`) yang digunakan pada feature flag `rune-ui` saat ini membutuhkan **Rust ≥ 1.99**.

```powershell
cargo run -p cleandro-ui --features rune-ui
```

## Workspace Structure

```text
cleandro/
├── assets/brand/        # Logo SVG, multi-size PNG icons, Windows .ico
├── crates/
│   ├── core/            # ADB locator/bundler, runner, dumpsys parsers, backup/restore
│   ├── rules/           # Bloatware database loader, validator, heuristics, safety profiles
│   ├── i18n/            # 5-language localization engine (id, en, ms, zh, es)
│   └── ui/              # Controller, CLI, Design System tokens, and Rune GPU UI shell
├── data/bloatware/      # 8 curated JSON rule files (85+ rules)
├── locales/             # Translation JSON files (key-parity tested)
└── scripts/             # ADB bundler helper scripts
```

## Status Proyek (`v0.1.0-mvp`)

- [x] **Batch 1:** Fondasi Cargo workspace, aset brand (logo SVG/PNG/`.ico`), dokumen open-source, CI, & repository publik.
- [x] **Batch 2:** `cleandro-core` — ADB locator/bundler, parser performa & `diskstats`, audit keamanan, backup/restore.
- [x] **Batch 3:** `cleandro-rules` — Database bloatware lintas merek Indonesia (85+ aturan) & heuristik 4 tingkat risiko.
- [x] **Batch 4:** `cleandro-i18n` (5 bahasa) + Design System **Rune** (Light/Dark, WCAG AA/AAA).
- [x] **Batch 5:** Integrasi end-to-end controller, CLI, & uji live pada perangkat nyata (Samsung & Xiaomi).
- [x] **Batch 6:** Finalisasi dokumentasi, build `--release` Windows, & rilis **`v0.1.0-mvp`**.

## Development

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release -p cleandro-ui
```

## License

Licensed under the [Apache License 2.0](LICENSE).
