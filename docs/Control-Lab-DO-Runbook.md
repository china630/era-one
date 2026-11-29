# ERA Control — Lab on DigitalOcean (FRA / ~8 GiB)

**Назначение:** tech-eval для технаря (Core + UI + 1 агент).  
**Не является** field pilot / Pilot-ready / AC2 10k. Канон sizing — 16+ GiB (`deploy/prod/README.md`).

| Артефакт | Путь |
|---|---|
| Profile | [`deploy/profiles/control-lab.yaml`](../deploy/profiles/control-lab.yaml) |
| Compose | `docker-compose.prod.yml` + `docker-compose.control-lab.yml` |
| CH memory cap | [`deploy/clickhouse/lab_memory.xml`](../deploy/clickhouse/lab_memory.xml) |

## 0. Предусловия (DevOps)

- Droplet: Ubuntu, Docker + Compose, UFW 22 (и при необходимости tunnel-only).
- **Не публиковать** наружу: 9092, 8123, 9000, 9001, 5432, 8090, 50051.
- Доступ к UI: SSH local-forward или Tailscale.
- Ветка репо: `main`.
- После первого зелёного healthz — snapshot DO.

## 1. Clone + TLS

```bash
git clone <repo-url> /opt/era-one
cd /opt/era-one
git checkout main
git pull

# TLS для ingest/control-plane/detection (dev-CA; SAN включает control-plane)
# На рабочей машине:  pwsh -File scripts/gen-dev-tls.ps1
# Скопировать deploy/tls/* на сервер (не коммитить ключи).
# Если серт старый (без DNS:control-plane) — detection уже использует
# ERA_TLS_SERVER_NAME=localhost; после refresh скрипта можно убрать override.
ls deploy/tls/server.crt deploy/tls/ca.crt deploy/tls/agent.crt deploy/tls/agent.key
```

Lab overlay запускает ingest/detection от `user: "0:0"`, чтобы читать ключи mode 600.  
На хосте ключи можно оставить 600 (предпочтительно).

## 2. Подъём Lab Lite

```bash
cd /opt/era-one
docker compose \
  -f deploy/docker-compose.prod.yml \
  -f deploy/docker-compose.control-lab.yml \
  up -d --build
```

**Запрещено на 8 ГБ:**  
`--profile scale|pg|perimeter|pam|observe|resolve|connected|ctem|sso|itops|object`

MinIO в lab **не стартует** (profile `object`). CH cold — локальный disk.  
Лицензия lab: `ERA_LICENSE_DEV=1` на CP/ingest/ai-core.  
**Не** задавать на платформе `ERA_PRODUCTION=1` / `ERA_LICENSE_STRICT=1` без токена.

Ориентир RAM (mem_limit):

| Сервис | Limit |
|---|---:|
| kafka | 1280m (heap 768m) |
| clickhouse | 2560m (+ lab_memory.xml 2 GiB) |
| ingest / writer / ai-core | 384m each |
| control-plane / detection | 512m each |
| soar | 256m |
| ticket-stub | 64m |

## 3. Healthz (HTTPS + client cert)

С дроплета (TLS включён через `ERA_TLS_*` в compose):

```bash
CERT=deploy/tls/agent.crt
KEY=deploy/tls/agent.key
CA=deploy/tls/ca.crt

curl -sf --cacert "$CA" --cert "$CERT" --key "$KEY" \
  https://127.0.0.1:8090/healthz && echo CP_OK
curl -sf http://127.0.0.1:8089/healthz && echo WRITER_OK
# ingest HTTP также может быть под TLS:
curl -sf --cacert "$CA" --cert "$CERT" --key "$KEY" \
  https://127.0.0.1:8082/healthz && echo INGEST_OK \
  || curl -sf http://127.0.0.1:8082/healthz && echo INGEST_HTTP_OK
curl -sf http://127.0.0.1:8091/healthz && echo AI_OK
curl -sf http://127.0.0.1:8092/healthz && echo SOAR_OK

docker compose -f deploy/docker-compose.prod.yml -f deploy/docker-compose.control-lab.yml ps
free -h
```

## 4. UI

С ноутбука:

```bash
ssh -L 8090:127.0.0.1:8090 -L 50051:127.0.0.1:50051 root@<DROPLET_IP>
```

Браузер / curl:

- **Control shell:** `https://127.0.0.1:8090/ui/control/`
- Импорт client cert (`agent.crt` + `agent.key`) или `-k` только для smoke (хуже для demo).

Канон пути — **`/ui/control/`** (не `/ui/portal/`).

## 5. Агент (1 endpoint)

Агент лучше на **отдельной** VM. На FRA — следить за RAM.

### Linux

```bash
export ERA_PRODUCTION=1
export ERA_GATEWAY_ADDR=http://127.0.0.1:50051   # или https://… при mTLS агента
export ERA_CONTROL_PLANE_URL=https://127.0.0.1:8090
export ERA_TLS_CA=/path/to/ca.crt
export ERA_TLS_CLIENT_CERT=/path/to/agent.crt
export ERA_TLS_CLIENT_KEY=/path/to/agent.key
export ERA_AUDIT_LOG=/var/log/audit/audit.log
./era-agent
```

Install: [`deploy/agent/install-linux.sh`](../deploy/agent/install-linux.sh).

### Windows

```powershell
$env:ERA_PRODUCTION = "1"
$env:ERA_GATEWAY_ADDR = "http://127.0.0.1:50051"
$env:ERA_CONTROL_PLANE_URL = "https://127.0.0.1:8090"
# Sysmon / JSONL — Install-Guide-GA.md
.\era-agent.exe
```

Бюджет агента: CPU < 2%, RAM < 150 МБ (ADR-0009).

## 6. Air-gap posture (lab)

- Egress с платформы: deny по возможности.
- Нет внешних SaaS URL в env.
- Lab license = `ERA_LICENSE_DEV`; партнёрам позже — Ed25519 token.
- SMTP :25 на DO заблокирован — для Control lab не нужен.

## 7. Когда resize → 16 ГБ

1. Resize → 8 vCPU / 16 GiB.
2. Убрать overlay: только `docker-compose.prod.yml`.
3. При необходимости `--profile object` для MinIO (pinned image в prod.yml).

## 8. Honesty

| Утверждение | Статус |
|---|---|
| Software Core stack поднимается в lab | цель этого runbook |
| Field Pilot-ready / editions `ga` field gates | **не** закрывается lab на FRA |
| AC2 ≥10k ev/s | только sizing-сервер 16/32 GiB |
