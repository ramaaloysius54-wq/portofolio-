# Catatan pengujian

## Hasil paket ini

| Pemeriksaan | Hasil |
| --- | --- |
| cargo build --locked --release | Berhasil dengan Rust 1.92.0 pada Linux x86_64 |
| cargo fmt dan cargo clippy --all-targets --locked -- -D warnings | Lulus |
| cargo test --locked | 10 unit dan 9 integrasi lulus |
| Bash dan JavaScript | Sintaks diperiksa dengan bash -n dan node --check |
| HTTP lokal dari binary release | /healthz, /readyz, /api/telemetry/summary dan /api/projects/ciomy lulus |
| Playwright dengan Chromium | Versi Rust dan HTML offline diuji pada 13 lebar viewport dari 320 sampai 1.920 piksel |
| Pemeriksaan aksesibilitas otomatis | axe-core pada beranda desktop, beranda ponsel dan detail ArgoCD ponsel tanpa temuan pada aturan WCAG 2 A, AA dan 2.1 AA yang diuji |
| YAML GitHub Actions | actionlint 1.7.9 lulus |
| Kubernetes | Kustomize dari kubectl 1.34.1 berhasil merender. Kubeconform strict dengan skema 1.33.0 menerima Deployment, Service, PVC dan Ingress |
| Simulasi deploy VPS | Commit lama, tiga secret kosong, instalasi awal, pembaruan, konteks salah, kepemilikan ArgoCD, dry-run gagal, timeout, digest berbeda serta ada atau tidaknya Secret untuk registry privat diuji |
| Publikasi GitOps lokal | Remote Git sementara berhasil menerima rilis awal dan digest berikutnya. Digest yang sama tidak menghasilkan commit tambahan. Tag tanpa digest ditolak |

Pemeriksaan otomatis mencakup tujuh rute proyek dan artefak, data API, respons untuk rute hilang, batas body, validasi, pembatasan IP, pembacaan CLI dan penyimpanan SQLite. Tes browser memeriksa navigasi, jumlah kartu sesudah filter, mode kisi dan daftar, pratinjau media, pengunduhan, kesalahan input, dan pengiriman valid. Basis data tes dibuat sementara. Tes browser tidak menghubungi situs eksternal.

## Ulangi pemeriksaan

Gunakan Rust 1.92.0 beserta komponen rustfmt dan clippy, compiler C, Bash, Node.js, dan kubectl yang menyediakan Kustomize.

~~~bash
bash scripts/check.sh
cargo build --locked --release
~~~

Jalankan ulang tes unit dan integrasi secara terpisah. Untuk simulasi deployment, siapkan Python 3, PyYAML, curl, OpenSSH client, dan kubectl. Simulasi menjalankan aplikasi lokal sementara. Perintah SSH dan penulisan ke cluster diganti dengan simulasi. Render Kustomize, pengecekan kepemilikan, serta HTTP lokal dijalankan sungguhan.

~~~bash
cargo test --locked --lib --bins
cargo test --locked --test routes
cargo build --locked
python3 tests/deploy.py
~~~

Pengujian browser opsional membutuhkan Python dan Playwright dengan Chromium. Jalankan dari root proyek. Skrip akan memulai server pada port localhost sementara.

~~~bash
python3 -m venv .venv
. .venv/bin/activate
python -m pip install playwright
python -m playwright install chromium
RAMA_BIN=target/release/rama-portfolio python tests/browser.py
~~~

Jika Chromium tersedia di lokasi khusus, isi CHROMIUM_PATH dengan path executable. Jika mengubah konten, buat ulang pratinjau sebelum menjalankan tes.

## Batas pengujian

Hasil di atas dicatat dari pengujian lokal. Periksa run terbaru di GitHub Actions untuk status build image, publikasi GHCR, dan deploy ke VPS. Tahap build container dan smoke test ditulis dalam workflow untuk dijalankan oleh runner. Application ArgoCD memerlukan CRD yang terpasang dan validasi pada cluster tujuan. Uji lokal tidak memverifikasi uptime atau kondisi keamanan portal sekolah atau situs lain. Pemeriksaan otomatis tidak mencakup semua kondisi aksesibilitas atau pengujian beban.
