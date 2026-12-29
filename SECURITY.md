# Security Policy

## Reporting a Vulnerability

Jika Anda menemukan celah keamanan, bug yang berpotensi menyebabkan *bootloop*, atau kesalahan klasifikasi paket kritis di database bloatware Cleandro, **mohon segera laporkan melalui GitHub Issues atau Private Security Advisory** di repository `patriotkusuma/cleandro`.

## Security Principles

- **Non-root only:** Cleandro hanya menggunakan perintah ADB resmi (`--user 0`).
- **Reversible by default:** Aksi utama adalah `pm disable-user --user 0`, selalu disertai backup otomatis.
- **Offline-first:** Cleandro tidak mengumpulkan atau mengirim informasi perangkat pengguna ke server mana pun.
- **No device backups committed:** Folder `backups/` dikecualikan secara default lewat `.gitignore`.
