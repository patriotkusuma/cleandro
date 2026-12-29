# Cleandro

<p align="center">
  <img src="assets/brand/cleandro-logo.svg" alt="Cleandro Logo" width="280" />
</p>

<p align="center">
  <strong>Modern, safe, open-source Android bloatware analyzer &amp; performance optimizer — built with Rust &amp; Rune.</strong>
</p>

---

## Tentang Cleandro (ID)

**Cleandro** adalah aplikasi desktop open-source berbasis **Rust** dan **Rune** (`wgpu`, native GPU UI tanpa WebView) untuk menganalisa performa, mendeteksi potensi bloatware dari merek HP populer di Indonesia (**Samsung, Xiaomi/Redmi/POCO, OPPO, Realme, Vivo/iQOO, Infinix/Tecno/Itel**), menilai tingkat keamanan setiap paket, serta menonaktifkan (`disable-user`) dan memulihkan (*restore*) aplikasi dengan aman via ADB.

- **Aman & Reversible by Default** — menggunakan `pm disable-user --user 0`, bukan hapus permanen, dengan backup otomatis sebelum perubahan.
- **Profil Aman Lansia & Perbankan** — mengunci SMS/OTP, Knox, Play Services, kamera/biometrik, dan aplikasi perbankan/pensiun.
- **5 Bahasa (i18n)** — Indonesia (`id`), English (`en`), Melayu (`ms`), 简体中文 (`zh`), Español (`es`).
- **ADB Bundler + System Fallback** — mendukung `./platform-tools/` lokal atau `adb` di `PATH` sistem.
- **Offline-First & Tanpa Telemetri** — semua analisa berjalan lokal di komputer Anda.

## About Cleandro (EN)

**Cleandro** is an open-source desktop utility built with **Rust** and **Rune** (native GPU-rendered UI via `wgpu`) to inspect Android device health, detect bloatware across popular OEMs (with curated Indonesian market coverage), classify package removal safety, and safely disable/restore packages over ADB.

## Workspace Structure

```text
cleandro/
├── assets/brand/        # Logo SVG, multi-size PNG icons, Windows .ico
├── crates/
│   ├── core/            # ADB locator/bundler, runner, dumpsys parsers, backup/restore
│   ├── rules/           # Bloatware database loader, validator, risk classifier
│   ├── i18n/            # 5-language localization engine (id, en, ms, zh, es)
│   └── ui/              # Desktop GUI powered by Rune (wgpu)
├── data/
│   ├── bloatware/       # Curated JSON rules per OEM & region
│   └── profiles/        # Safety presets (Banking/Elderly, Balanced, etc.)
├── locales/             # Translation JSON files
└── scripts/             # ADB bundler helper scripts
```

## Status Proyek

- [x] **Batch 1:** Fondasi Cargo workspace, aset brand (logo SVG/PNG/`.ico`), dokumen open-source, CI, & repository publik.
- [ ] **Batch 2:** `cleandro-core` — ADB locator/bundler, parser performa & `diskstats`, audit keamanan, backup/restore.
- [ ] **Batch 3:** `cleandro-rules` — Database bloatware lintas merek Indonesia & heuristik 4 tingkat risiko.
- [ ] **Batch 4:** `cleandro-i18n` (5 bahasa) + Design System **Rune** (Light/Dark, WCAG AA).
- [ ] **Batch 5:** Integrasi layar MVP lengkap & uji coba ke perangkat nyata.
- [ ] **Batch 6:** Polish, QA, packaging release Windows, & tag `v0.1.0-mvp`.

## Development

```powershell
# Check workspace
cargo check --workspace

# Run tests
cargo test --workspace

# Lint
cargo clippy --workspace --all-targets
```

## License

Licensed under the [Apache License 2.0](LICENSE).
