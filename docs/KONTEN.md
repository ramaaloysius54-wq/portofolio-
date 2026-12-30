# Pengisian profil dan media

Semua perubahan profil dimulai dari **content/**. Edit JSON dengan encoding UTF-8, pertahankan tanda kutip dan koma, lalu jalankan `cargo test --locked`. Muat ulang aplikasi setelah mengubah konten.

## Riwayat kerja

Di **content/experience.json**, isi `period` untuk kedua perusahaan dengan bulan/tahun mulai dan selesai. Urutan array menentukan urutan changelog. Urutkan kembali setelah tanggal terkonfirmasi.

### CV Kunikita Persada

Konfirmasikan konteks recruitment-hr-kunikita / hris, stack, serta hasil yang boleh disebutkan di publik. Nama jabatan formal belum diasumsikan. Diagram ART-12 merangkum alur pendaftaran. Ganti dengan bukti kerja setelah data pelamar disamarkan.

### CV Megah Glory

| Kunci | Isian yang dibutuhkan |
| --- | --- |
| period | Bulan dan tahun dari dokumen kerja |
| role | Nama jabatan atau tugas nyata yang sudah dikonfirmasi |
| scope | Sistem yang ditangani dan batas tanggung jawab pribadi |
| tools | Alat yang benar-benar dipakai pada pekerjaan itu |
| tradeoff | Kendala dan keputusan, atau null jika belum ada |
| result | Perubahan yang dapat ditelusuri ke tiket, laporan atau hasil uji |
| media | Kunci megah di manifest media |

Jika memang relevan, uraikan pekerjaan seperti administrasi server, dukungan database, atau skrip Bash dengan menyebut input, tindakan dan pemeriksaan hasil. Hindari menambahkan angka kinerja tanpa bukti.

## Portal SMK BK Tasik

Di **content/projects.json**, cari slug `smk-bk-tasik`. Isi `note` dengan peran yang terkonfirmasi untuk menggantikan slot [PERAN: pengembangan/migrasi/maintenance]. Tinjau juga `problem`, `implementation`, `tradeoff`, dan `verify`. Nyatakan batas kontribusi, sumber dan rentang observasi uptime serta ruang lingkup peninjauan keamanan yang diizinkan. Jika salah satu belum ada, pertahankan keterangan belum diverifikasi.

Sesudah mengisi catatan peran, ubah `role_pending` ke false untuk menghilangkan peringatan awal di kartu. Catatan lengkap tetap tampil di halaman detail. Contoh daftar periksa ada di **public/artifacts/portal-verification.md**.

## Status, tautan, dan contoh

Klasifikasi awal mengikuti konteks editorial berikut. Konfirmasikan sebelum publikasi.

| Status | Proyek |
| --- | --- |
| Production | Ciomy |
| Archived | Portal SMK BK Tasik |
| Internal | Automated CI/CD & K8s Rollout Engine |
| Lab | AWS, ArgoCD, Grafana, Python/PHP |

Status Archived merujuk pada arsip kontribusi. Status Production tidak mengukur uptime. Diagram MySQL untuk Ciomy mengikuti rancangan yang diminta. Konfirmasikan backend data yang sedang digunakan di server sebelum menyebutnya sebagai konfigurasi aktif.

Edit **content/links.json** untuk identitas dan tiga domain. Jika alamat proyek berubah, sesuaikan juga `external` di proyek terkait. Slug membentuk alamat halaman dan API. Contoh unduhan di **public/artifacts/** ditulis untuk portofolio ini. Jangan menaruh berkas konfigurasi privat atau kode milik institusi di folder publik.

## Foto dan diagram

Enam sumber yang dipilih menghasilkan delapan cuplikan WebP. Yang tersimpan di paket hanya bagian layar yang relevan.

| Nomor foto | ID media | Bagian yang digunakan |
| --- | --- | --- |
| 1000079387 | ART-05, ART-06 | Status cluster EKS dan jumlah resource |
| 1000077952 | ART-04 | Tabel pod tanpa prompt login atau alamat IP |
| 1000077216 | ART-09, ART-10 | Indikator CPU, memori dan kapasitas disk Grafana |
| 1000076595 | ART-07 | Pohon resource ArgoCD pada layar laptop |
| 1000074724 | ART-08 | Resource ArgoCD dari tampilan seluler |
| 1000072926 | ART-03 | Tahap GitHub Actions untuk build dan restart VPS |

Foto 1000079383 mengulang konsol EKS dan foto 1000079642 memperlihatkan identitas instance EC2. Keduanya tidak disertakan. Periksa kembali izin publikasi nama workload dan cluster yang masih terbaca. Angka pada foto hanya berlaku saat pengambilan dokumentasi.

1. Siapkan gambar yang telah dipotong, tanpa data pribadi, IP, identitas akun, token, tab browser atau metadata lokasi. Semua file dalam **public/** dapat diakses langsung.
2. Taruh gambar di **public/media/**, misalnya `ciomy-dashboard.webp`. Ukur dimensi piksel aslinya.
3. Edit **public/media/manifest.json**. Pertahankan kunci dan ID. Isi `type` dengan Arsip, `src` dengan /media/ciomy-dashboard.webp, `width` dan `height` dengan ukuran aktual. Isi `alt` dan `caption` berdasarkan apa yang benar-benar terlihat.
4. Untuk tambahan gambar, buat ID baru dan tambahkan kuncinya ke array `media` pada proyek. Entri pertama menjadi gambar kartu. Halaman detail menampilkan semuanya. Pengalaman kerja memakai satu kunci.
5. Jika belum memiliki media, gunakan diagram yang sesuai atau `src: null` pada entri dengan ID tetap. Ketika file tidak ditemukan, server memakai PENDING_CAPTURE. Hapus aset lama dari public/ jika sudah tidak boleh diakses.

Diagram hero dibuat dengan `node scripts/draw-stack.mjs` dan hasilnya ada di **templates/stack.html**. Aplikasi tidak membutuhkan Node saat berjalan. Untuk membuat ulang **PRATINJAU.html** dari halaman terbaru, mulai Rust lalu jalankan perintah berikut di terminal lain dengan Node.js 22 atau lebih baru.

~~~bash
node scripts/export-preview.mjs http://127.0.0.1:8080
~~~

Pratinjau menyalin aset ke dalam satu file. Buat ulang juga setelah menghapus foto dari paket.
