# Contributing to Cleandro

Terima kasih sudah tertarik berkontribusi pada **Cleandro**!

## Cara Berkontribusi

### 1. Menambah / Memperbaiki Database Bloatware
File aturan berada di `data/bloatware/*.json`. Saat mengajukan Pull Request:
- Sertakan `id` paket yang tepat (contoh: `com.aura.oobe.samsung.gl`).
- Berikan klasifikasi `risk` yang konservatif (`safe`, `optional`, `caution`, `critical`).
- Jika ada risiko mengganggu OTP, kamera, biometrik, update OTA, atau perbankan, **wajib** tandai minimal `caution` atau `critical`.
- Cantumkan sumber verifikasi di field `sources`.

### 2. Terjemahan (i18n)
File terjemahan ada di `locales/{id,en,ms,zh,es}.json`. Jalankan `cargo test -p cleandro-i18n` untuk memastikan semua key lengkap.

### 3. Perubahan Kode Rust
Sebelum membuka PR, pastikan lulus:

```powershell
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Security First
Jangan pernah mengajukan perubahan yang melewati kontrol keamanan Android, menyentuh partisi sistem read-only, atau menonaktifkan paket inti (`android`, `com.android.systemui`, `com.android.phone`, `com.google.android.gms`, dll.).
