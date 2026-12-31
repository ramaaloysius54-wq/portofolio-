#!/usr/bin/env python3
"""Diagnose Ubuntu with a local single-node Kubernetes cluster. No Kubernetes writes."""
import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import time

GIB = 1024**3
NS = "rama-portfolio"


def run(argv, *, optional=False, timeout=20):
    try:
        proc = subprocess.run(argv, stdin=subprocess.DEVNULL, text=True, capture_output=True,
                              check=True, timeout=timeout)
        return proc.stdout.strip()
    except (OSError, subprocess.SubprocessError) as err:
        if optional:
            return ""
        # Never print raw /configz data or environment variables.
        detail = (getattr(err, "stderr", "") or "").strip().splitlines()
        raise RuntimeError(f"{argv[0]} gagal. {detail[-1][:230] if detail else type(err).__name__}") from err


def kubectl(*args, optional=False):
    return run(K + list(args), optional=optional)


def value(quantity, capacity):
    if not quantity:
        return 0
    text = str(quantity)
    if text.endswith("%"):
        pct = float(text[:-1])
        return int(capacity * pct / 100) if 0 < pct < 100 else 0
    hit = re.fullmatch(r"([0-9]+(?:[.][0-9]+)?)([kKMGTPE]?)(i?)", text)
    if not hit:
        return None
    power = " KMGTPE".index(hit[2].upper() or " ")
    return int(float(hit[1]) * (1024 if hit[3] else 1000)**power)


def quantity(value, is_bytes):
    return f"{value / GIB:.3f} GiB" if is_bytes else f"{value:,} inode"


def disk_signals(name):
    prefix = "/api/v1/nodes/" + name + "/proxy/"
    info = json.loads(kubectl("get", "--raw", prefix + "stats/summary", optional=True) or "{}").get("node", {})
    cfg = json.loads(kubectl("get", "--raw", prefix + "configz", optional=True) or "{}").get("kubeletconfig", {})
    # nodes/proxy is a privileged API. If unavailable, still enforce node conditions and taints.
    if not info or not cfg:
        print("Statistik atau konfigurasi kubelet tidak tersedia. Kondisi node dan taint tetap diperiksa.")
    print("Masa transisi kubelet:", cfg.get("evictionPressureTransitionPeriod", "tidak diketahui"))
    runtime = info.get("runtime") or {}
    failures = []
    for category, data in [("nodefs", info.get("fs")), ("imagefs", runtime.get("imageFs")),
                           ("containerfs", runtime.get("containerFs"))]:
        if not data:
            continue
        for field, cap, kind in [("availableBytes","capacityBytes","available"),
                                 ("inodesFree","inodes","inodesFree")]:
            avail, total = data.get(field), data.get(cap)
            if avail is None or not total:
                continue
            sig = category + "." + kind
            is_bytes = kind == "available"
            msg = [sig, f"{quantity(avail, is_bytes)} bebas ({100*avail/total:.1f}%)"]
            for key in ("evictionHard", "evictionSoft"):
                raw = (cfg.get(key) or {}).get(sig)
                if raw is None:
                    continue
                limit = value(raw, total)
                if not limit:
                    msg.append(f"{key}={raw}")
                    continue
                msg.append(f"{key}={raw} ({quantity(limit,is_bytes)})")
                if avail < limit:
                    failures.append(f"{sig} di bawah {key}, kurang {quantity(limit - avail, is_bytes)}")
            print(" | ".join(msg))
    return failures


def nodes():
    data = json.loads(kubectl("get", "nodes", "-o", "json"))["items"]
    if len(data) != 1:
        raise RuntimeError("Pemeriksaan ini khusus VPS satu node. Cek konteks dan jumlah node.")
    return data[0]


def blockers(node):
    conditions = {c["type"]: c["status"] for c in node["status"]["conditions"]}
    reasons = []
    for key, wanted in (("Ready","True"),("DiskPressure","False"),("MemoryPressure","False"),("PIDPressure","False")):
        if conditions.get(key) != wanted:
            reasons.append(f"{key}={conditions.get(key, 'Unknown')}")
    if node["spec"].get("unschedulable"):
        reasons.append("cordon")
    for taint in node["spec"].get("taints", []):
        if taint.get("effect") in ("NoSchedule", "NoExecute"):
            reasons.append(taint["key"] + ":" + taint["effect"])
    return reasons


def diagnose():
    for title, args in [
        ("StorageClass", ["get", "storageclass", "-o", "custom-columns=NAME:.metadata.name,MODE:.volumeBindingMode,PROVISIONER:.provisioner"]),
        ("Pod portofolio", ["-n", NS, "get", "pods", "-o", "custom-columns=POD:.metadata.name,PHASE:.status.phase,NODE:.spec.nodeName"]),
        ("PVC", ["-n", NS, "get", "pvc", "portfolio-inbox"]),
        ("Event portofolio", ["-n", NS, "get", "events", "--sort-by=.metadata.creationTimestamp",
                              "-o", "custom-columns=TYPE:.type,REASON:.reason,OBJECT:.involvedObject.name,MESSAGE:.message"])]:
        lines = kubectl(*args, optional=True).splitlines()[-12:]
        print(title)
        # Limit data and avoid interpreting an event as an Actions command.
        for line in lines:
            print("  |", line[:480].replace("##[", "# ["))
    print(run(["df","-h","/"]))
    print(run(["df","-i","/"]))


def clean():
    if os.geteuid() != 0:
        raise RuntimeError("Pembersihan cache dijalankan manual sebagai root di VPS. Tidak ada sudo otomatis.")
    if shutil.which("apt-get"):
        run(["apt-get","clean"], timeout=90)
        print("Cache paket APT dibersihkan.")
    if shutil.which("docker") and os.path.exists("/var/run/docker.sock"):
        # Do not use DOCKER_HOST/DOCKER_CONTEXT or a remote BuildKit builder.
        for key in ("DOCKER_HOST", "DOCKER_CONTEXT", "BUILDX_BUILDER", "BUILDKIT_HOST"):
            os.environ.pop(key, None)
        print(run(["docker", "--host", "unix:///var/run/docker.sock", "builder", "prune",
                   "--all", "--force"], timeout=240))
    else:
        print("Docker lokal tidak ditemukan. Lewati cache build.")


def main():
    global K
    parser = argparse.ArgumentParser()
    parser.add_argument("mode", nargs="?", default="cek-vps", choices=["cek-vps","cache-vps","guard"])
    args = parser.parse_args()
    K = ["kubectl"] if shutil.which("kubectl") else ["k3s","kubectl"]
    ctx = kubectl("config","current-context")
    if not ctx or (os.environ.get("KUBE_CONTEXT") and ctx != os.environ["KUBE_CONTEXT"]):
        raise RuntimeError("Konteks Kubernetes tidak cocok.")
    K += ["--context", ctx, "--request-timeout=12s"]
    node = nodes()
    name = node["metadata"]["name"]
    print("Node", name, flush=True)
    if args.mode == "cache-vps":
        if name != os.uname().nodename.split(".")[0]:
            raise RuntimeError("Nama node berbeda dari hostname VPS. Cache tidak diubah.")
        print("Sebelum pembersihan")
        print(run(["df","-h","/"]))
        clean()
        node = nodes()
    issues = blockers(node)
    measured = disk_signals(name)
    if args.mode == "cache-vps" and not measured and "DiskPressure=True" in issues:
        print("Menunggu transisi setelah pembersihan, maksimal sekitar 6 menit.", flush=True)
        for _ in range(24):
            time.sleep(15)
            node = nodes()
            issues = blockers(node)
            if "DiskPressure=True" not in issues:
                break
        measured = disk_signals(name)
    issues.extend(measured)
    print("Kondisi node", " ".join(c["type"] + "=" + c["status"] for c in node["status"]["conditions"]
                                   if c["type"] in ("Ready","DiskPressure","MemoryPressure","PIDPressure")))
    if args.mode != "guard" or issues:
        diagnose()
    if issues:
        sys.stdout.flush()
        print("RILIS DITAHAN | " + " | ".join(issues), file=sys.stderr)
        print("Periksa ruang disk, taint dan event. Jangan hapus PVC atau menonaktifkan eviction.", file=sys.stderr)
        return 2
    print("Node Ready, tanpa tekanan atau taint pemblokir. Status PVC dan aplikasi perlu diperiksa terpisah.")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (RuntimeError, ValueError, KeyError, TypeError) as exc:
        print("Cek VPS gagal:", exc, file=sys.stderr)
        sys.exit(1)
