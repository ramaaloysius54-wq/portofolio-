# Rama · Portofolio teknis

Website untuk **portofoliorama.my.id** dengan Axum, Tokio, Serde, tower-http dan SQLite. MiniJinja merender HTML dari sumber data JSON yang juga dipakai API. CSS, JavaScript, font, diagram, dan foto dilayani secara lokal.

## Deploy Kubernetes di VPS

Push ke main hanya menjalankan verifikasi, termasuk 10 tes unit dan 10 tes integrasi. Untuk merilis, buka Actions → Rama Portfolio CI-CD → Run workflow dari main, lalu pilih deploy. Dalam mode VPS, rilis memeriksa TLS publik dan menyinkronkan commit yang sama ke `~/portofolio-` setelah rollout berhasil. Cek kondisi node secara terpisah dengan cek-vps. Atur tiga repository secret **VPS_USERNAME**, **VPS_HOST**, dan **VPS_PASSWORD** di [GitHub Actions](https://github.com/ramaaloysius54-wq/portofolio-/settings/secrets/actions). Lihat [panduan deploy](docs/DEPLOY.md) untuk syarat cluster, akses image, HTTPS, dan pilihan GitOps.

## Lihat tampilannya

Untuk paket ZIP, ekstrak lalu buka **PRATINJAU.html** di browser. Pengguna Git dapat membuatnya dengan `node scripts/export-preview.mjs` saat server lokal berjalan. Filter, tampilan daftar, pembesaran gambar, unduhan contoh, dan ketujuh halaman detail tersedia offline. Tautan situs publik tetap memerlukan internet. Form kontak hanya tersedia saat server Rust berjalan.

## Jalankan aplikasi

Ekstrak ZIP, lalu buka folder yang memuat **Cargo.toml** dan **jalankan.sh**. Siapkan Rust 1.92.0 atau lebih baru beserta Cargo. Untuk Termux, ekstrak proyek di bawah direktori HOME, misalnya `~/Rama-Portfolio`. Folder unduhan bersama Android dapat memblokir eksekusi build script.

~~~bash
bash jalankan.sh --install
~~~

Opsi `--install` memasang dependensi C hanya bila pemeriksaan awal gagal. Di Ubuntu atau Debian, skrip menjalankan apt-get dengan sudo bila diperlukan. Di Termux, skrip memakai pkg. Rust tetap dijalankan sebagai pengguna terminal saat ini. Setelah berhasil, buka http://127.0.0.1:8080. Untuk pemakaian berikutnya cukup jalankan `bash jalankan.sh`.

### Mengatasi linker cc tidak ditemukan

Rust membutuhkan linker saat mengompilasi build script. Proyek ini juga mengompilasi SQLite bawaan. Peluncur memeriksa apakah compiler C dan pengarsip tersedia, mencoba cc, clang atau gcc, lalu mengatur CC dan linker Cargo untuk target host. Pengaturan ini berlaku selama perintah berjalan dan tidak mengubah konfigurasi Rust global.

Jika memilih instalasi manual di Ubuntu atau Debian, gunakan perintah berikut. Hilangkan sudo jika sudah login sebagai root.

~~~bash
sudo apt-get update
sudo apt-get install -y build-essential
bash jalankan.sh
~~~

Di Termux gunakan perintah berikut.

~~~bash
pkg update
pkg install clang make llvm
bash jalankan.sh
~~~

Tanpa peluncur, jika cc berfungsi, perintah asli `cargo run --locked` tetap bisa dipakai. Hindari menghapus target/ saat memperbaiki linker agar Cargo bisa memakai ulang hasil kompilasi sebelumnya.

| Perintah | Fungsi |
| --- | --- |
| bash jalankan.sh --check | Uji linker C dan Rust tanpa memulai server |
| bash jalankan.sh --test | Jalankan tes Rust |
| bash jalankan.sh --release | Kompilasi dan jalankan versi teroptimasi |
| bash jalankan.sh --inbox 10 | Baca 10 pesan terbaru dari terminal privat |
| bash scripts/health-check.sh | Cek aplikasi dari terminal kedua saat server berjalan |

Aplikasi membaca data dan templat saat mulai. Setelah perubahan, hentikan proses dengan Ctrl+C lalu jalankan kembali.

### Docker Compose

~~~bash
docker compose up --build -d
bash scripts/health-check.sh
docker compose exec portfolio rama-portfolio --inbox 10
~~~

Compose mengikat port 8080 ke loopback dan menyimpan pesan pada volume bernama inbox. Pertahankan volume saat memperbarui aplikasi. Jangan tambahkan opsi penghapusan volume jika pesan masih diperlukan.

## Isi direktori

| Lokasi | Isi |
| --- | --- |
| Cargo.toml dan Cargo.lock | Konfigurasi paket dan versi dependensi Rust |
| src/main.rs dan src/lib.rs | Server, router, shutdown dan perintah kotak masuk |
| src/handlers/ | Halaman, endpoint JSON dan respons kesalahan |
| src/models/ | Struktur data Serde |
| src/services/ | Pembacaan konten, validasi dan penyimpanan pesan |
| src/middleware/ | Pembatasan permintaan, asal IP, header HTTP |
| content/ | links.json, projects.json, skills.json dan experience.json |
| templates/ | Halaman SSR, komponen HTML, ikon dan diagram isometrik |
| public/ | site.css, site.js, media, manifest, font dan contoh artefak |
| scripts/ | Pemeriksaan, ekspor pratinjau, rendering Kubernetes dan promosi GitOps |
| tests/ | Tes integrasi Rust, simulasi deploy dan tes browser opsional |
| Dockerfile dan compose.yaml | Image multi-stage dan konfigurasi lokal |
| k8s/base/ dan k8s/overlays/production/ | Deployment, Service, PVC dan Ingress Traefik |
| k8s/argocd/application.yaml | Konfigurasi aplikasi ArgoCD |
| .github/workflows/ci-cd.yaml | Tes, GHCR, deploy VPS atau ArgoCD |
| docs/ | Panduan pengisian, deployment dan pengujian |

## Konfigurasi

| Variabel lingkungan | Default lokal | Tujuan |
| --- | --- | --- |
| BIND_ADDR | 127.0.0.1:8080 | Alamat bind server |
| DB_PATH | var/inbox.sqlite3 | Berkas privat di luar public/. Container memakai /data/inbox.sqlite3 |
| TRUSTED_PROXY_CIDRS | kosong | Daftar CIDR tepercaya dipisahkan koma, khusus untuk sumber X-Forwarded-For |

Secara default pembatasan menggunakan IP koneksi TCP. Jika semua koneksi melewati proxy, pengunjung akan berbagi kuota. Setelah memverifikasi IP atau CIDR proxy yang benar-benar terhubung dan kebijakan penerusan header, isi variabel terakhir. Jangan mempercayai semua alamat. Pembatasan dalam memori berlaku per proses dan dimulai ulang setelah restart.

## API

| Metode | Path | Respons |
| --- | --- | --- |
| GET | /api/links | Identitas, domain, GitHub dan tautan ekosistem |
| GET | /api/skills | Matriks area, alat, pekerjaan dan verifikasi |
| GET | /api/experience | Catatan kerja dan referensi media |
| GET | /api/projects | Seluruh proyek |
| GET | /api/projects/ciomy | Contoh satu slug. Nilai yang tidak dikenal mendapat 404 |
| GET | /api/telemetry/summary | Uptime proses, total permintaan termasuk probe, dan jumlah proyek |
| POST | /api/inquiries | Pesan JSON, sukses 201 dengan id dan status stored |
| GET | /media/manifest.json | Pemetaan kunci media ke file, ukuran, teks alternatif dan keterangan |
| GET | /healthz dan /readyz | Liveness proses dan kesiapan baca database |

### Pengujian kontak lokal

~~~bash
curl -i http://127.0.0.1:8080/api/inquiries \
  -H 'Content-Type: application/json' \
  -d '{"name":"Rama","email":"tes@example.org","message":"Uji formulir lokal setelah instalasi."}'
~~~

Nama 2–80 karakter, email ASCII hingga 254 byte, dan pesan teks biasa 20–2.000 karakter hingga 80 baris. Maksimum 12 KiB per permintaan dan lima percobaan dalam sepuluh menit per IP, termasuk input ditolak. Data tambahan, markup, dan karakter kontrol ditolak. Respons kesalahan mencakup 400, 403, 413, 415, 422, 429 atau 503 sesuai penyebab. Baca header Retry-After untuk 429.

Pesan disimpan di SQLite menggunakan parameter SQL. Tidak ada pengiriman email otomatis atau endpoint publik untuk membaca kotak masuk. Gunakan `--inbox` dari terminal privat, dengan batas 1–100 pesan, default 20. Satu objek JSON per baris diurutkan dari yang terbaru. Nama, email dan isi pesan adalah data pribadi. Atur sendiri masa simpan, backup, serta akses operator dan hindari menyalin isi kotak masuk ke log CI.

Telemetri hanya mengukur proses ini. Nilai vps_metrics tetap null sampai ada sumber metrik yang terhubung. Website tidak melakukan polling situs lain.

## Panduan lanjutan

- [Pengisian profil dan foto](docs/KONTEN.md)
- [GitHub Actions, GitOps, TLS dan Kubernetes](docs/DEPLOY.md)
- [Pemeriksaan dan batas pengujian](docs/PENGUJIAN.md)
