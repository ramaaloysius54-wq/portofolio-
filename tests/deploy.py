"""Simulate the exact GitHub Actions deploy commands without connecting to any cluster.

Requires PyYAML, bash, kubectl, OpenSSH client, curl and a debug binary.
All Kubernetes writes, GitHub and SSH are mocked. Rendering and HTTP use real tools.
"""
import os
import shutil
import socket
import subprocess
import tempfile
import time
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[1]
WORKFLOW = ROOT / ".github/workflows/ci-cd.yaml"
STEPS = yaml.safe_load(WORKFLOW.read_text())["jobs"]["deploy"]["steps"]
BINARY = Path(os.environ.get("RAMA_BIN", ROOT / "target/debug/rama-portfolio")).resolve()


def stub(folder, name, code):
    target = folder / name
    target.write_text("#!/usr/bin/env bash\nset -eu\n" + code)
    target.chmod(0o700)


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
        assert env["REAL_KUBECTL"]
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
if [[ "$1" == -n ]]; then
  [[ "$2" == rama-portfolio ]]
  shift 2
fi
echo "$*" >> "$TRACE"
case "$*" in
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
                proc = subprocess.run(["bash", "-e", "-o", "pipefail", "-c", STEPS[index]["run"]],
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
            for case in ("first", "update", "context", "owned", "invalid", "timeout", "wrong", "private", "private-missing"):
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
                success = case in ("first", "update", "private")
                output = run(4, success)
                calls = trace.read_text().splitlines()
                writes = [c for c in calls if c.startswith("apply ")]
                assert ("create namespace rama-portfolio" in calls) == (case == "first")
                if case in ("context", "owned", "private-missing"):
                    assert not writes
                elif case == "invalid":
                    assert len(writes) == 1 and "--dry-run=server" in writes[0]
                else:
                    assert len(writes) == 2 and "--dry-run=server" in writes[0] and "--dry-run" not in writes[1]
                if success:
                    assert "OK  /readyz" in output
                print("PASS", case)
        finally:
            server.terminate()
            server.wait(timeout=12)


if __name__ == "__main__":
    simulate()
