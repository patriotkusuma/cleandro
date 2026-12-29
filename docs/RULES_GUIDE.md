# Panduan Database Aturan Bloatware (`data/bloatware/*.json`)

Database bloatware Cleandro disimpan sebagai file JSON terbuka agar mudah ditinjau, diperbarui, dan dikontribusikan oleh komunitas melalui Pull Request.

---

## 1. Struktur File

Setiap file mewakili satu ekosistem OEM atau kategori regional:
- `samsung_id.json` — Samsung (One UI / `XID`)
- `xiaomi_id.json` — Xiaomi, Redmi, POCO (MIUI / HyperOS)
- `oppo_realme_id.json` — OPPO (ColorOS) & Realme (Realme UI)
- `vivo_id.json` — Vivo & iQOO (Funtouch OS / OriginOS)
- `transsion_id.json` — Infinix, Tecno, Itel (XOS / HiOS / ItelOS)
- `common_partners.json` — Partner lintas merek (Meta, Microsoft, Google opsional, Amazon, dll.)
- `regional_id.json` — Preload regional Indonesia (`com.srin.*`) & *whitelist* bank/e-wallet/layanan publik Indonesia
- `critical_system.json` — Paket inti sistem yang selalu terkunci

## 2. Skema Entri Paket

```json
{
  "id": "com.aura.oobe.samsung.gl",
  "label": "AppCloud (Aura / ironSource)",
  "category": "adware_installer",
  "risk": "safe",
  "recommended_action": "disable",
  "ad_potential": "high",
  "summary": {
    "id": "Rekomendasi & pengunduh aplikasi sponsor otomatis. Aman dinonaktifkan.",
    "en": "Sponsored app recommender and silent installer. Safe to disable."
  },
  "blocked_in_profiles": [],
  "sources": ["cleandro_xid_a16_2026", "uad_ng"]
}
```

### Nilai `risk`
- `safe` — adware, auto-installer, telemetri murni, promo yang aman dinonaktifkan.
- `optional` — fitur ekosistem atau aplikasi pihak ketiga yang bergantung kebiasaan pengguna.
- `caution` — memiliki dampak samping atau manfaat keamanan (mis. Galaxy Store untuk update sistem, filter spam Hiya).
- `critical` — inti sistem, OTP, kamera/biometrik, atau aplikasi perbankan/pensiun. **Selalu terkunci.**

### Aturan Wajib PR Database
1. Tidak boleh ada `id` paket yang duplikat lintas file (divalidasi otomatis oleh `cargo test -p cleandro-rules`).
2. `label`, `summary.id`, dan `summary.en` wajib terisi jelas.
3. Bersikap konservatif: jika ragu, gunakan `optional` atau `caution` — jangan pernah `safe`.
4. Cantumkan sumber pengujian di field `sources`.
