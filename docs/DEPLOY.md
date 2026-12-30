# Rilis portofolio ke Kubernetes di VPS

Tujuan rilis adalah namespace **rama-portfolio** untuk **portofoliorama.my.id**. Sumber [ramaaloysius54-wq/portofolio-](https://github.com/ramaaloysius54-wq/portofolio-) memakai branch main. Tautan profil yang tampil di halaman portofolio tetap Ramaaloysius12 sesuai identitas yang diberikan.

## 1. Isi tiga GitHub Actions Secrets

Buka [Settings → Secrets and variables → Actions](https://github.com/ramaaloysius54-wq/portofolio-/settings/secrets/actions) pada repo itu dan tambahkan tiga repository secret berikut.

| Nama | Nilai |
| --- | --- |
| VPS_HOST | Alamat IP atau hostname SSH yang dapat dijangkau runner, tanpa protokol, port, atau path |
| VPS_USERNAME | Nama pengguna SSH yang mempunyai akses ke cluster tujuan |
| VPS_PASSWORD | Password pengguna tersebut |

Runner menghubungi port SSH 22 dengan sshpass. Password dibaca lewat variabel proses SSHPASS. Jangan meletakkannya di file YAML, perintah terminal, chat, atau repositori. Tidak perlu membuat SSH private key, PAT GitHub, atau secret tambahan untuk menjalankan workflow dengan image publik. Token GitHub untuk akses registry dan pemeriksaan commit disediakan otomatis oleh Actions.

Pada koneksi pertama, SSH menerima kunci host baru secara otomatis dan menyimpan kunci publik server ke cache Actions dengan alias rama-vps. Koneksi berikutnya menolak kunci yang berbeda selama cache tersedia. Identitas sambungan pertama, termasuk setelah cache hilang atau kedaluwarsa, belum diverifikasi melalui jalur independen. Pastikan alamat host benar. Jika kunci berubah, konfirmasikan melalui konsol penyedia VPS sebelum menghapus cache rama-vps-host-key-v1.

## 2. Cek kesiapan VPS

Gunakan akun yang sama dengan VPS_USERNAME. VPS perlu Bash, curl, utilitas Linux standar, dan kubectl atau k3s kubectl dengan kubeconfig yang benar. Workflow memakai konteks aktif pada sesi SSH noninteraktif. Variabel repo opsional VPS_KUBE_CONTEXT dapat mengunci nama konteks. Periksa cluster sebelum push pertama.

~~~bash
kubectl config current-context
kubectl get nodes
kubectl get ingressclass
kubectl get storageclass
kubectl auth can-i get namespaces
kubectl auth can-i patch deployments -n rama-portfolio
kubectl auth can-i create pods/portforward -n rama-portfolio
~~~

Akun perlu membaca namespace, membuatnya bila belum ada, membaca serta menerapkan Deployment, Service, Ingress dan PVC, menunggu rollout, serta memakai port-forward. Bila akses dibatasi, admin cluster dapat membuat namespace terlebih dahulu. Gunakan akun dengan hak secukupnya. Pastikan node tujuan Linux amd64, IngressClass traefik dan StorageClass default yang bisa menyediakan volume ReadWriteOnce 1 GiB. Aplikasi memakai UID/GID 10001 dan SQLite. Satu replika memakai strategi Recreate sehingga pergantian pod dapat menghentikan layanan sebentar. PVC dan pesan tetap dipertahankan.

## 3. Jalankan rilis

Push ke main otomatis menjalankan workflow. Setelah mengisi secret atau memperbaiki akses server, buka [Actions](https://github.com/ramaaloysius54-wq/portofolio-/actions), pilih Rama Portfolio CI-CD, lalu Run workflow dari main. Gunakan Re-run failed jobs jika commit terakhir masih sama dan hanya job deploy yang gagal.

Untuk perubahan berikutnya, clone repo dan tinjau file yang akan dikirim. Jangan menyalin file lingkungan, database, atau kunci privat. Repo bersifat publik.

~~~bash
git clone https://github.com/ramaaloysius54-wq/portofolio-.git Rama-Portfolio
cd Rama-Portfolio
git status
~~~

Setelah mengedit kode, pilih perubahan dengan git add, buat commit, lalu jalankan `git push origin main`. PRATINJAU.html adalah lampiran offline di ZIP. Buat ulang dengan scripts/export-preview.mjs bila perlu.

## 4. Pantau GitHub Actions

Buka [Actions](https://github.com/ramaaloysius54-wq/portofolio-/actions). Workflow bernama **Rama Portfolio CI-CD**.

1. Pull request ke main menjalankan tes unit, tes integrasi, tes dokumentasi, pemeriksaan format dan Clippy, validasi UI, skrip dan Kustomize. Paket lengkap juga menyimulasikan proses deploy dengan server lokal. PR tidak mendapat kredensial VPS.
2. Push atau Run workflow dari main yang lolos pemeriksaan membangun dan menguji container, lalu menerbitkan image `ghcr.io/ramaaloysius54-wq/rama-portfolio` dengan tag commit. Nama image dibuat terpisah dari nama repo yang diakhiri tanda hubung. Workflow memeriksa digest di GHCR dan memakai referensi sha256 pada manifest.
3. Mode default vps memeriksa apakah SHA masih berada di ujung main, masuk lewat SSH, lalu membuat namespace yang belum ada. Pipeline menjalankan server-side dry-run sebelum apply PVC, Deployment, Service dan Ingress. Konflik kepemilikan tidak dipaksa dan penanda kepemilikan ArgoCD menghentikan mode langsung.
4. Runner menunggu rollout maksimal 300 detik, memeriksa digest Deployment lalu melakukan port-forward Service ke loopback VPS. Empat pemeriksaan HTTP membaca /healthz, /readyz, /api/telemetry/summary, dan /api/projects/ciomy.
5. Setelah DNS dan TLS siap, aktifkan variabel repo **CHECK_PUBLIC_HTTPS** bernilai **true** agar pemeriksaan HTTPS publik ikut menjadi syarat sukses. Tanpa opsi ini, kelulusan deploy hanya membuktikan aplikasi menjawab dari cluster.

### Akses image

Untuk memakai tiga secret saja, pastikan Kubernetes bisa menarik package **rama-portfolio** di GHCR. Jika package pertama masih privat dan pod mengalami ImagePullBackOff, atur visibilitas package menjadi publik hanya bila konten memang boleh dipublikasikan. Alternatif untuk cluster yang sudah mempunyai Secret registry bernama ghcr-pull di namespace tujuan adalah mengaktifkan variabel repo GHCR_PRIVATE=true. Ini menambahkan referensi imagePullSecrets saat render mode vps. Jangan memakai token sementara runner sebagai kredensial pull permanen. Tekan Re-run failed jobs setelah mengoreksi akses.

### DNS dan HTTPS

Arahkan DNS portofoliorama.my.id ke alamat Traefik yang melayani VPS. Ingress memakai entrypoint websecure dan Secret TLS portofolio-rama-tls. Gunakan cert-manager atau sertifikat sah yang telah ada pada operator. Jalankan perintah berikut hanya jika perlu memasang sertifikat yang sudah diterbitkan.

~~~bash
kubectl -n rama-portfolio create secret tls portofolio-rama-tls \
  --cert=fullchain.pem --key=privkey.pem --dry-run=client -o yaml | kubectl apply -f -
~~~

Sertifikat, DNS, pemasangan cluster, dan izin akun dikelola di luar workflow. Periksa konfigurasi TRUSTED_PROXY_CIDRS bila semua pengunjung berbagi kuota permintaan di belakang Traefik.

### Diagnosis dan pemulihan

~~~bash
kubectl -n rama-portfolio get deploy,pods,svc,ingress,pvc
kubectl -n rama-portfolio rollout status deployment/rama-portfolio --timeout=300s
kubectl -n rama-portfolio get events --sort-by=.metadata.creationTimestamp
bash scripts/health-check.sh https://portofoliorama.my.id
~~~

PVC Pending memerlukan pemeriksaan StorageClass dan event claim. ImagePullBackOff memerlukan pemeriksaan akses GHCR, nama image dan arsitektur node. Jika rollout gagal, lihat event sebelum mengubah apa pun. Untuk kembali ke konfigurasi sebelumnya, revert commit yang menyebabkan masalah dan push perbaikannya ke main. Workflow tidak menghapus PVC atau memaksa rollback database. Simpan backup dan periksa kompatibilitas skema antarversi.

## Mode ArgoCD opsional

Jika aplikasi sudah dikelola ArgoCD, set **DEPLOY_MODE=gitops** sebagai variabel repository sebelum push. Job promote memperbarui production/portfolio.yaml pada branch gitops melalui scripts/promote.sh. Aplikasi ArgoCD mengambil branch tersebut dari repo yang sama. Setelah branch tersedia dan CRD ArgoCD terpasang, aktifkan sekali dengan `kubectl apply -f k8s/argocd/application.yaml`. Periksa status Synced dan Healthy di ArgoCD. Mode ini tidak menjalankan SSH. Untuk registry privat, referensikan imagePullSecrets langsung di overlay GitOps. Jangan mengaktifkan dua pengelola untuk objek yang sama.
