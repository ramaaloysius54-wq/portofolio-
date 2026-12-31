"""Simulate the exact GitHub Actions deploy commands without connecting to any cluster.

Requires PyYAML, bash, kubectl, OpenSSH client, curl and a debug binary.
All Kubernetes writes, GitHub and SSH are mocked. Rendering and HTTP use real tools.
"""
import os
import json
import importlib.util
from unittest.mock import patch, call
import shutil
import socket
import subprocess
import tempfile
import time
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[1]
WORKFLOW = ROOT / ".github/workflows/ci-cd.yaml"
JOBS = yaml.safe_load(WORKFLOW.read_text())["jobs"]
STEPS = JOBS["deploy"]["steps"]
CHECK_STEP = JOBS["vps"]["steps"][-1]["run"]
BINARY = Path(os.environ.get("RAMA_BIN", ROOT / "target/debug/rama-portfolio")).resolve()


def stub(folder, name, code):
    target = folder / name
    target.write_text("#!/usr/bin/env bash\nset -eu\n" + code)
    target.chmod(0o700)


def test_cache_scope():
    spec = importlib.util.spec_from_file_location("checker", ROOT / "scripts/vps-check.py")
    checker = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(checker)
    assert checker.value("15%", 24883168220) == 3732475233
    assert checker.value("2Gi", 100) == 2 * 1024**3
    with patch.object(checker, "run", return_value="mock"), patch("os.geteuid", return_value=0), \
         patch("shutil.which", return_value=True), patch("os.path.exists", return_value=True), patch.dict(os.environ):
        checker.clean()
        assert checker.run.call_args_list == [
            call(["apt-get", "clean"], timeout=90),
            call(["docker", "--host", "unix:///var/run/docker.sock", "builder", "prune", "--all", "--force"], timeout=240),
        ]
    print("PASS cache cleanup scope (mock)")


def simulate():
    with tempfile.TemporaryDirectory() as sandbox:
        root = Path(sandbox)
        tools = root / "bin"
        tools.mkdir()
        shutil.copytree(ROOT / "scripts", root / "scripts")
        shutil.copytree(ROOT / "k8s", root / "k8s")
        host_key = root / "host"
        subprocess.run(["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-f", host_key], check=True)
        with socket.socket() as sock:
            sock.bind(("127.0.0.1", 0))
            port = str(sock.getsockname()[1])
        env = dict(os.environ, PATH=f"{tools}:{os.environ['PATH']}", RUNNER_TEMP=str(root),
                   VPS_HOST="test.invalid", VPS_USERNAME="deploy",
                   SSHPASS="unused-fixture", HOME=str(root),
                   KUBE_CONTEXT="local-test", GITHUB_SHA="1"*40, GHCR_PRIVATE="false",
                   GITHUB_REPOSITORY="ramaaloysius54-wq/portofolio-", GITHUB_REPOSITORY_OWNER="ramaaloysius54-wq",
                   IMAGE="ghcr.io/ramaaloysius54-wq/rama-portfolio@sha256:"+"b"*64,
                   REAL_KUBECTL=shutil.which("kubectl") or "", PORT=port,
                   BIND_ADDR="127.0.0.1:"+port, DB_PATH=str(root / "inbox.db"),
                   TRUSTED_PROXY_CIDRS="", TRACE=str(root / "trace"))
        env.update(VPS_SSH_FINGERPRINT="", OPERATION="cek-vps")
        assert env["REAL_KUBECTL"]
        for case in ["ok", "pressure", "taint", "cordon", "notready", "memory"]:
            node = {"metadata":{"name":"gian-21568"}, "spec":{"unschedulable":case=="cordon"},
                    "status":{"conditions":[{"type":"Ready","status":str(case != "notready")},
                      {"type":"DiskPressure","status":str(case == "pressure")},
                      {"type":"MemoryPressure","status":str(case == "memory")},
                      {"type":"PIDPressure","status":"False"}]}}
            if case == "taint":
                node["spec"]["taints"] = [{"key":"node.kubernetes.io/disk-pressure","effect":"NoSchedule"}]
            (root / (case+".json")).write_text(json.dumps({"items":[node]}))
        for case, available in (("normal", 6000000000), ("low", 3471052*1024)):
            fs = {"capacityBytes":24883168220,"availableBytes":available, "inodes":3145728,"inodesFree":2693921}
            (root / (case+"-stats")).write_text(json.dumps({"node":{"fs":fs,"runtime":{"imageFs":fs}}}))
        (root / "fixture-config").write_text(json.dumps({"kubeletconfig":{
            "evictionHard":{"imagefs.available":"15%","nodefs.available":"10%","nodefs.inodesFree":"5%"},
            "evictionPressureTransitionPeriod":"5m0s"}}))
        stub(tools, "ssh-keyscan", 'cat "$HOME/host.pub" | awk \'{print "test.invalid",$1,$2}\'')
        stub(tools, "gh", 'echo "$HEAD_SHA"')
        stub(tools, "sshpass", r'''
[[ "$1" == "-e" && "$2" == ssh ]]
hosts="$HOME/.ssh/rama_portfolio_known_hosts"
if [[ -s "$hosts" ]]; then
  [[ "$*" == *"StrictHostKeyChecking=yes"* ]]
else
  [[ "$*" == *"StrictHostKeyChecking=accept-new"* ]]
  printf 'rama-vps ' > "$hosts"
  cat "$HOME/host.pub" >> "$hosts"
fi
[[ "$*" == *"-p 22"* && "$*" == *"-l deploy"* && "$*" != *"$SSHPASS"* ]]
unset SSHPASS
exec bash -se
''')
        stub(tools, "kubectl", r'''
case "$1" in
  patch|kustomize) exec "$REAL_KUBECTL" "$@" ;;
  config) echo local-test; exit ;;
esac
[[ "$1" == "--context" && "$2" == local-test ]]
shift 2
if [[ "$1" == --request-timeout=* ]]; then shift; fi
if [[ "$1" == -n ]]; then
  [[ "$2" == rama-portfolio ]]
  shift 2
fi
echo "$*" >> "$TRACE"
case "$*" in
  "get nodes -o json")
    case "$CASE" in
      pressure|taint|cordon|notready|memory) cat "$CASE.json" ;;
      race) if grep -q -- '--dry-run=server' "$TRACE"; then cat pressure.json; else cat ok.json; fi ;;
      *) cat ok.json ;;
    esac ;;
  "get --raw "*/configz) [[ "$CASE" != restricted ]] || exit 1; cat fixture-config ;;
  "get --raw "*/stats/summary)
    [[ "$CASE" != restricted ]] || exit 1
    if [[ "$CASE" == low ]]; then cat low-stats; else cat normal-stats; fi ;;
  "get storageclass "*) echo 'local-path WaitForFirstConsumer rancher.io/local-path' ;;
  "get events "*) echo 'Warning FailedScheduling untolerated taint' ;;
  "get pvc portfolio-inbox -o "*) if [[ "$CASE" == pending ]]; then echo Pending; else echo Bound; fi ;;
  "get namespace "*) [[ "$CASE" == first ]] || echo namespace/rama-portfolio ;;
  "create namespace rama-portfolio") ;;
  "get deployment/"*"go-template="*)
    if [[ "$CASE" == first ]]; then exit 0; fi
    patch='{}'
    if [[ "$CASE" == owned ]]; then patch='{"metadata":{"labels":{"app.kubernetes.io/instance":"rama-portfolio"}}}'; fi
    exec "$REAL_KUBECTL" patch --local -f k8s/base/deployment.yaml -p "$patch" -o "${!#}"
    ;;
  "get secret ghcr-pull "*) [[ "$CASE" != private-missing ]] ;;
  "apply "*)
    [[ "$*" == *"--server-side"* && "$*" == *"--field-manager=rama-portfolio-ci"* ]]
    if [[ "$CASE" == invalid && "$*" == *"--dry-run=server"* ]]; then exit 1; fi
    ;;
  "rollout status "*) [[ "$CASE" != timeout ]] ;;
  "get deployment/"*"jsonpath="*) if [[ "$CASE" == wrong ]]; then echo wrong; else echo "$IMAGE"; fi ;;
  "get pods "*|"get pvc "*) ;;
  "port-forward "*)
    echo "Forwarding from 127.0.0.1:$PORT -> 8080"
    exec sleep 40
    ;;
  *) echo "Unexpected call: $*" >&2; exit 17 ;;
esac
''')
        server = subprocess.Popen([BINARY], env=env, cwd=ROOT)
        try:
            for _ in range(50):
                with socket.socket() as sock:
                    if sock.connect_ex(("127.0.0.1", int(port))) == 0:
                        break
                time.sleep(0.1)
            else:
                raise RuntimeError("Local server did not start")

            def run(index, ok=True):
                command = CHECK_STEP if index == "check" else STEPS[index]["run"]
                proc = subprocess.run(["bash", "-e", "-o", "pipefail", "-c", command],
                                      cwd=root, env=env, text=True, capture_output=True, timeout=40)
                assert (proc.returncode == 0) == ok, (proc.stdout, proc.stderr)
                return proc.stdout

            env.update(HEAD_SHA="2"*40)
            run(2, False)
            env.update(HEAD_SHA=env["GITHUB_SHA"])
            run(2)
            print("PASS current and superseded commits")
            for key in ("VPS_USERNAME", "VPS_HOST", "SSHPASS"):
                value = env.pop(key)
                run(4, False)
                env[key] = value
            print("PASS missing SSH credentials")
            trace = Path(env["TRACE"])
            env.update(CASE="pressure")
            trace.write_text("")
            assert "FailedScheduling" in run("check",False)
            assert "apply " not in trace.read_text()
            env.update(CASE="first", VPS_SSH_FINGERPRINT="SHA256:wrong")
            run("check",False)
            env["VPS_SSH_FINGERPRINT"]=subprocess.check_output(["ssh-keygen","-lf",str(host_key)+".pub"],text=True).split()[1]
            assert "WaitForFirstConsumer" in run("check")
            env.update(OPERATION="deploy",VPS_SSH_FINGERPRINT="")
            assert "Node Ready" in run("check")
            print("PASS manual checks, SSH identity and preflight")
            for case in ("pressure", "low", "taint", "notready", "memory", "cordon", "race", "pending", "restricted", "first", "update", "context", "owned", "invalid", "timeout", "wrong", "private", "private-missing"):
                trace = Path(env["TRACE"])
                trace.write_text("")
                env.update(CASE=case, KUBE_CONTEXT="wrong" if case == "context" else "local-test",
                           GHCR_PRIVATE="true" if case.startswith("private") else "false")
                run(1)
                spec = (root / "portfolio.yaml").read_text()
                objects = list(yaml.safe_load_all(spec))
                assert {o["kind"] for o in objects} == {"PersistentVolumeClaim", "Deployment", "Service", "Ingress"}
                assert all(o["metadata"]["namespace"] == "rama-portfolio" for o in objects)
                assert ("name: ghcr-pull" in spec) == case.startswith("private")
                assert "image: " + env["IMAGE"] in spec
                success = case in ("first", "update", "private", "restricted")
                output = run(4, success)
                calls = trace.read_text().splitlines()
                writes = [c for c in calls if c.startswith("apply ")]
                assert ("create namespace rama-portfolio" in calls) == (case == "first")
                if case in ("context", "owned", "private-missing","pressure","low","taint","notready","memory","cordon"):
                    assert not writes
                elif case in ("invalid","race"):
                    assert len(writes) == 1 and "--dry-run=server" in writes[0]
                else:
                    assert len(writes) == 2 and "--dry-run=server" in writes[0] and "--dry-run" not in writes[1]
                if case in ("timeout","pending","pressure","low","race"):
                    assert "FailedScheduling" in output
                if success:
                    assert "OK  /readyz" in output
                print("PASS", case)
        finally:
            server.terminate()
            server.wait(timeout=12)


if __name__ == "__main__":
    test_cache_scope()
    simulate()
