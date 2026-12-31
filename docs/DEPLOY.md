# Rilis portofolio ke Kubernetes di VPS

Tujuan rilis adalah namespace **rama-portfolio** untuk **portofoliorama.my.id**. Sumber [ramaaloysius54-wq/portofolio-](https://github.com/ramaaloysius54-wq/portofolio-) memakai branch main. Tautan profil yang tampil di halaman portofolio tetap Ramaaloysius12 sesuai identitas yang diberikan.

## Memasang pembaruan dari ZIP

Paket perbaikan ini untuk repo portofolio yang sudah ada. Simpan dulu perubahan lokal, terutama di workflow dan skrip. Ekstrak **seluruh** ZIP di direktori yang berisi Cargo.toml. Folder .github tersembunyi pada beberapa pengelola berkas. Periksa semua perubahan sebelum commit.

~~~bash
git status --short
git add .github/workflows/ci-cd.yaml scripts/ssh-vps.sh scripts/vps-check.py scripts/sync-vps.sh tests/deploy.py docs/DEPLOY.md README.md
git add k8s/overlays/production src/handlers/pages.rs templates/index.html tests/routes.rs
git diff --cached --stat
git commit -m "Manage HTTPS and sync the deployed portfolio checkout"
git push origin main
~~~

Pilih run baru pada main. Tombol Re-run pada run lama memakai workflow lama.

## 1. Isi tiga GitHub Actions Secrets

Buka [Settings → Secrets and variables → Actions](https://github.com/ramaaloysius54-wq/portofolio-/settings/secrets/actions) pada repo itu dan tambahkan tiga repository secret berikut.

| Nama | Nilai |
| --- | --- |
| VPS_HOST | Alamat IP atau hostname SSH yang dapat dijangkau runner, tanpa protokol, port, atau path |
| VPS_USERNAME | Nama pengguna SSH yang mempunyai akses ke cluster tujuan |
| VPS_PASSWORD | Password pengguna tersebut |

Runner menghubungi port SSH 22 dengan sshpass. Password dibaca lewat variabel proses SSHPASS. Jangan meletakkannya di file YAML, perintah terminal, chat, atau repositori. Tidak perlu membuat SSH private key, PAT GitHub, atau secret tambahan untuk menjalankan workflow dengan image publik. Token GitHub untuk akses registry dan pemeriksaan commit disediakan otomatis oleh Actions.

Untuk memverifikasi identitas server sebelum mengirim password, ambil fingerprint kunci publik melalui konsol VPS tepercaya. Simpan bagian SHA256 saja sebagai **variable** opsional VPS_SSH_FINGERPRINT. Tidak perlu membuat SSH key pengguna.

~~~bash
ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub | awk '{print $2}'
~~~

Tanpa fingerprint, pada koneksi pertama SSH menerima kunci host baru secara otomatis dan menyimpan kunci publik server ke cache Actions dengan alias rama-vps. Koneksi berikutnya menolak kunci yang berbeda selama cache tersedia. Identitas sambungan pertama, termasuk setelah cache hilang atau kedaluwarsa, belum diverifikasi melalui jalur independen. Pastikan alamat host benar. Jika kunci berubah, konfirmasikan melalui konsol penyedia VPS sebelum menghapus cache rama-vps-host-key-v1.

## 2. Cek kesiapan VPS

Gunakan akun yang sama dengan VPS_USERNAME. VPS perlu Python 3, Git, Bash, curl, utilitas Linux standar, dan kubectl atau k3s kubectl dengan kubeconfig yang benar. Workflow memakai konteks aktif pada sesi SSH noninteraktif. Variabel repo opsional VPS_KUBE_CONTEXT dapat mengunci nama konteks. Periksa cluster sebelum push pertama.

~~~bash
kubectl config current-context
kubectl get nodes
kubectl get ingressclass
kubectl get storageclass
kubectl auth can-i list nodes
kubectl auth can-i get namespaces
kubectl auth can-i patch deployments -n rama-portfolio
kubectl auth can-i create pods/portforward -n rama-portfolio
~~~

Akun perlu membaca namespace, membuatnya bila belum ada, membaca serta menerapkan Deployment, Service, Ingress, IngressRoute, Middleware dan PVC, menunggu rollout, serta memakai port-forward. Bila akses dibatasi, admin cluster dapat membuat namespace terlebih dahulu. Gunakan akun dengan hak secukupnya. Pastikan node tujuan Linux amd64, IngressClass traefik dan StorageClass default yang bisa menyediakan volume ReadWriteOnce 1 GiB. Aplikasi memakai UID/GID 10001 dan SQLite. Satu replika memakai strategi Recreate sehingga pergantian pod dapat menghentikan layanan sebentar. PVC dan pesan tetap dipertahankan.

## 3. Pulihkan node sebelum deploy

Jalankan di terminal VPS. Jika file proyek hanya ada di GitHub, gunakan pilihan manual di bagian 4.

~~~bash
python3 scripts/vps-check.py cek-vps
kubectl get storageclass local-path
kubectl -n rama-portfolio describe pvc portfolio-inbox
kubectl -n rama-portfolio get events --sort-by=.metadata.creationTimestamp | tail -15
kubectl get pods -A | grep -E 'local-path|traefik|argocd|mysql|rama-portfolio' | grep -vE 'Evicted|Completed' | tail -25
~~~

Pemeriksaan dirancang untuk Kubernetes satu node. Kode keluar 2 berarti rilis diblokir. Kode 1 berarti pemeriksaan tidak selesai. Lihat baris RILIS DITAHAN serta event. Jika diizinkan, pemeriksa membaca statistik dan konfigurasi efektif kubelet. Hanya informasi ambang disk, inode dan masa transisi yang dicetak. Bila akses nodes/proxy tidak tersedia, kondisi dan taint node tetap wajib lolos. Tidak perlu memberi izin tambahan ke API kubelet tersebut hanya untuk menjalankan pemeriksaan.

Apabila ruang menipis, perintah berikut membersihkan cache paket APT dan seluruh cache build Docker lokal yang tidak dipakai. Jalankan hanya sebagai root di VPS target dengan hostname yang sesuai. Build berikutnya bisa lebih lama. Mode ini tidak menjalankan image prune, volume prune, penghapusan data, perubahan taint, restart, atau perubahan kebijakan eviction.

~~~bash
python3 scripts/vps-check.py cache-vps
~~~

Jika kondisi masih True setelah cache dibersihkan, periksa kembali kapasitas aktual. Nilai df yang sudah membaik bisa berbeda dari angka saat kejadian. Masa transisi biasanya lima menit sejak sinyal terakhir reda. Jika pemakaian naik lagi saat image ditarik, menunggu tanpa menambah ruang tidak menyelesaikan masalah.

~~~bash
df -h / /var/lib/containerd /var/lib/kubelet
df -i /
du -sh /root/backup /var/lib/containerd /var/lib/kubelet 2>/dev/null
du -xhd1 /root 2>/dev/null | sort -hr | head
lsblk -o NAME,SIZE,FSTYPE,MOUNTPOINTS
journalctl -u kubelet --since "10 minutes ago" --no-pager | grep -Ei 'reclaim|threshold|disk pressure|garbage collection' | tail -10
~~~

Jika backup besar, pindahkan arsip lama ke penyimpanan lain yang aman. Verifikasi checksum dan kemampuan pemulihan salinan sebelum membuang satu pun sumber. Memindahkan file ke folder lain pada filesystem yang sama tidak menambah ruang. Alternatifnya, perluas disk dan filesystem melalui penyedia VPS. Sisakan ruang di atas ambang untuk penarikan dan ekstraksi image berikutnya. Jangan memindahkan direktori database yang sedang aktif.

### Jika PVC masih Pending

Untuk StorageClass WaitForFirstConsumer, PVC dapat menunggu pod yang bisa dijadwalkan. Jangan menunggu PVC Bound sebelum membuat pod. Jika node sudah sehat dan PVC tetap Pending, cari FailedScheduling, ProvisioningFailed, ExternalProvisioning, atau kegagalan penarikan image di event. Periksa pod provisioner local-path beserta lognya. Jangan hapus claim, PV atau namespace. Periksa layanan lain yang sebelumnya terhenti sebelum melanjutkan rilis.

## 4. Gunakan GitHub Actions

PR dan push main menjalankan verifikasi Rust, UI, manifest, serta simulasi deployment tanpa SSH, publikasi atau deploy. Buka [Actions](https://github.com/ramaaloysius54-wq/portofolio-/actions/workflows/ci-cd.yaml) → Rama Portfolio CI-CD → Run workflow, pilih main dan salah satu operasi.

| Operasi | Hasil |
|---|---|
| cek-vps | Membaca kondisi node, kapasitas, StorageClass, pod, PVC dan event portofolio. Ini pilihan awal. |
| cache-vps | Membersihkan cache seperti langkah 3, lalu memeriksa ulang. Tidak merilis aplikasi. |
| deploy | Menguji kode dan memeriksa VPS. Jika keduanya lolos, workflow membangun image, mengetes container, lalu menerbitkan digest ke GHCR. |

Dalam mode vps, kondisi diperiksa lagi sebelum membuat namespace dan setelah server-side dry-run. Rollout, PVC Bound, digest deployment, dan empat endpoint HTTP di dalam cluster harus lolos. Jika rollout atau pemeriksaan PVC gagal, workflow menampilkan kondisi disk, StorageClass dan event portofolio. Tidak ada rollback atau penghapusan data otomatis. Setelah sinkronisasi folder, runner menguji identitas halaman, pengalihan HTTP, TLS publik dan empat endpoint. Bila pemeriksaan publik gagal, cek hasil rollout dan commit di VPS sebelum mengulang rilis.

### Folder sumber di VPS

Pada setiap operasi `deploy` dalam mode `vps`, skrip `scripts/sync-vps.sh` memeriksa `$HOME/portofolio-` milik pengguna SSH. Untuk akun root, lokasinya `/root/portofolio-`. VPS harus bisa membaca repo publik melalui HTTPS tanpa login. Setelah aplikasi dan PVC siap, skrip membuat checkout pertama atau memajukan branch main dengan fast-forward ke SHA yang dipakai untuk membangun image. Push biasa hanya menjalankan pengujian. Pilih deploy untuk memperbarui Kubernetes dan folder secara bersamaan.

Jika folder merupakan symlink, berisi repo lain, memiliki perubahan lokal pada berkas terlacak, atau memerlukan penggabungan manual, skrip berhenti. Tidak ada `reset --hard`, `git clean`, atau penghapusan folder lama. File lokal seperti `.env` dan `var/` tetap di tempatnya. SQLite aplikasi berada pada PVC terpisah. Workflow tidak memasukkan kata sandi ke dalam checkout. Gunakan perintah berikut untuk mencocokkan SHA dengan log `SYNC_OK`.

~~~bash
git -C "$HOME/portofolio-" rev-parse HEAD
git -C "$HOME/portofolio-" status --short --untracked-files=no
kubectl -n rama-portfolio get deployment rama-portfolio -o jsonpath='{.spec.template.spec.containers[0].image}'
~~~

Mode gitops hanya mempromosikan manifest setelah tes dan publikasi dalam operasi deploy. Mode ini tidak memakai SSH untuk proses promosi dan tidak menyatakan cluster sudah sehat. Jalankan cek-vps secara terpisah bila diperlukan. Jangan serahkan aplikasi ke Argo CD selama node masih bermasalah.

### Akses image

Untuk memakai tiga secret saja, pastikan Kubernetes bisa menarik package **rama-portfolio** di GHCR. Jika package pertama masih privat dan pod mengalami ImagePullBackOff, atur visibilitas package menjadi publik hanya bila konten memang boleh dipublikasikan. Alternatif untuk cluster yang sudah mempunyai Secret registry bernama ghcr-pull di namespace tujuan adalah mengaktifkan variabel repo GHCR_PRIVATE=true. Ini menambahkan referensi imagePullSecrets saat render mode vps. Jangan memakai token sementara runner sebagai kredensial pull permanen. Setelah memperbaiki akses, mulai run deploy baru.

### DNS dan HTTPS

Ingress `rama-portfolio` hanya menangani `portofoliorama.my.id`. Traefik menggunakan resolver ACME yang sudah terpasang, `ciomyle`, untuk menerbitkan dan memperbarui sertifikat secara otomatis. Konfigurasi tidak memerlukan Secret TLS manual. Biarkan validasi HTTP-01 di port 80 mencapai Traefik. Jangan menyalin sertifikat, menghapus penyimpanan ACME, atau mengubah resolver bersama.

Aturan `web.yaml` membutuhkan CRD Traefik v3 IngressRoute dan Middleware. Port 80 mengalihkan pengguna ke HTTPS tanpa mengganggu jalur ACME. Untuk koneksi Cloudflare ke origin yang masih memakai HTTP, rute sementara hanya mengizinkan GET/HEAD dari [IP resmi Cloudflare](https://www.cloudflare.com/ips/) untuk pengunjung HTTPS. Header `X-Rama-Origin: http-read-only` menandai jalur ini. Formulir tidak dirender dan POST tidak diteruskan. Daftar IP di manifest perlu diperiksa ketika Cloudflare menerbitkan perubahan.

Setelah sertifikat VPS valid, pilih [Full (strict)](https://developers.cloudflare.com/ssl/origin-configuration/ssl-modes/full-strict/) khusus untuk domain portofolio. Pastikan header penanda hilang dan formulir tampil lagi tanpa deploy ulang. Jangan mengubah pengaturan domain lain. Periksa sertifikat langsung dari VPS dan bandingkan dengan respons publik.

~~~bash
curl -fsS --resolve portofoliorama.my.id:443:127.0.0.1 https://portofoliorama.my.id/readyz
curl -fsSI https://portofoliorama.my.id/
bash scripts/health-check.sh https://portofoliorama.my.id
~~~

### Diagnosis dan pemulihan

~~~bash
kubectl -n rama-portfolio get deploy,pods,svc,ingress,pvc
kubectl -n rama-portfolio rollout status deployment/rama-portfolio --timeout=300s
kubectl -n rama-portfolio get events --sort-by=.metadata.creationTimestamp
bash scripts/health-check.sh https://portofoliorama.my.id
~~~

PVC Pending memerlukan pemeriksaan StorageClass dan event claim. ImagePullBackOff memerlukan pemeriksaan akses GHCR, nama image dan arsitektur node. Jika rollout gagal, lihat event sebelum mengubah apa pun. Untuk kembali ke konfigurasi sebelumnya, revert commit yang menyebabkan masalah dan push perbaikannya ke main, lalu pilih deploy secara manual. Workflow tidak menghapus PVC atau memaksa rollback database. Simpan backup dan periksa kompatibilitas skema antarversi.

## Mode ArgoCD opsional

Jika aplikasi sudah dikelola ArgoCD, set **DEPLOY_MODE=gitops** sebagai variabel repository sebelum menjalankan deploy manual. Job promote memperbarui production/portfolio.yaml pada branch gitops melalui scripts/promote.sh. Aplikasi ArgoCD mengambil branch tersebut dari repo yang sama. Setelah branch tersedia dan CRD ArgoCD terpasang, aktifkan sekali dengan `kubectl apply -f k8s/argocd/application.yaml`. Periksa status Synced dan Healthy di ArgoCD. Mode ini tidak menjalankan SSH. Untuk registry privat, referensikan imagePullSecrets langsung di overlay GitOps. Jangan mengaktifkan dua pengelola untuk objek yang sama.
