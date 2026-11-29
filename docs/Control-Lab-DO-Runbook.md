# ERA Control — Lab on DigitalOcean (FRA / ~8 GiB)

**Назначение:** tech-eval для технаря (Core + portal + 1 агент).  
**Не является** field pilot / Pilot-ready / AC2 10k. Канон sizing — 16+ GiB (`deploy/prod/README.md`).

| Артефакт | Путь |
|---|---|
| Profile | [`deploy/profiles/control-lab.yaml`](../deploy/profiles/control-lab.yaml) |
| Compose | `docker-compose.prod.yml` + `docker-compose.control-lab.yml` |
| CH memory cap | [`deploy/clickhouse/lab_memory.xml`](../deploy/clickhouse/lab_memory.xml) |

## 0. Предусловия (DevOps)

- Droplet: Ubuntu, Docker + Compose, UFW 22 (и при необходимости tunnel-only).
- **Не публиковать** наружу: 9092, 8123, 9000, 9001, 5432, 8090, 50051.
- Доступ к portal: SSH local-forward или Tailscale.
- Ветка репо: `main` (или коммит с Lab Lite).
- После первого зелёного healthz — snapshot DO.

## 1. Clone + TLS

```bash
git clone <repo-url> /opt/era-one
cd /opt/era-one
git checkout main   # или указанный lab-коммит

# TLS для ingest/control-plane (dev-CA)
# Windows workstation:  pwsh -File scripts/gen-dev-tls.ps1
# Linux droplet (если скрипт bash): см. deploy/tls/README.md
ls deploy/tls/server.crt deploy/tls/ca.crt
```

Если `gen-dev-tls` только под PowerShell — сгенерировать на рабочей машине и скопировать `deploy/tls/*` на сервер (не коммитить ключи).

## 2. Подъём Lab Lite

```bash
cd /opt/era-one
docker compose \
  -f deploy/docker-compose.prod.yml \
  -f deploy/docker-compose.control-lab.yml \
  up -d --build
```

**Запрещено на 8 ГБ:** `--profile scale|pg|perimeter|pam|observe|resolve|connected|ctem|sso|itops`.

Лицензия lab: overlay ставит `ERA_LICENSE_DEV=1` на CP/ingest/ai-core.  
**Не** задавать на платформе `ERA_PRODUCTION=1` / `ERA_LICENSE_STRICT=1` без настоящего токена.

Ориентир RAM (mem_limit):

| Сервис | Limit |
|---|---:|
| kafka | 1280m (heap 768m) |
| clickhouse | 2560m (+ lab_memory.xml 2 GiB) |
| minio | 512m |
| ingest / writer / ai-core | 384m each |
| control-plane / detection | 512m each |
| soar | 256m |
| ticket-stub | 64m |

## 3. Healthz

С дроплета:

```bash
curl -sf http://127.0.0.1:8090/healthz && echo CP_OK
curl -sf http://127.0.0.1:8089/healthz && echo WRITER_OK
curl -sf http://127.0.0.1:8082/healthz && echo INGEST_OK
curl -sf http://127.0.0.1:8091/healthz && echo AI_OK
curl -sf http://127.0.0.1:8092/healthz && echo SOAR_OK
docker compose -f deploy/docker-compose.prod.yml -f deploy/docker-compose.control-lab.yml ps
free -h
```

Portal (с ноутбука через tunnel):

```bash
ssh -L 8090:127.0.0.1:8090 -L 50051:127.0.0.1:50051 root@209.38.247.136
# browser: http://127.0.0.1:8090/ui/portal/
```

## 4. Агент (1 endpoint)

Агент лучше на **отдельной** маленькой VM/ноуте. Если только FRA — можно на том же хосте, но следить за RAM.

### Linux

```bash
export ERA_PRODUCTION=1
export ERA_GATEWAY_ADDR=http://127.0.0.1:50051   # или IP платформы в VPC / tunnel
export ERA_CONTROL_PLANE_URL=http://127.0.0.1:8090
export ERA_AUDIT_LOG=/var/log/audit/audit.log
# бинарь: cargo build -r -p era-agent  или артефакт из CI
./era-agent
```

Install helper: [`deploy/agent/install-linux.sh`](../deploy/agent/install-linux.sh).

### Windows

```powershell
$env:ERA_PRODUCTION = "1"
$env:ERA_GATEWAY_ADDR = "http://127.0.0.1:50051"
$env:ERA_CONTROL_PLANE_URL = "http://127.0.0.1:8090"
# Sysmon / JSONL — см. Install-Guide-GA.md
.\era-agent.exe
```

Install helper: [`deploy/agent/install-windows.ps1`](../deploy/agent/install-windows.ps1).

Бюджет агента: CPU < 2%, RAM < 150 МБ (ADR-0009).

## 5. Air-gap posture (lab)

- Egress с платформы: по возможности deny (кроме вашего admin path).
- Нет внешних SaaS URL в env compose.
- Offline license story: lab = `ERA_LICENSE_DEV`; партнёрский показ позже — настоящий Ed25519 token.
- SMTP :25 на DO заблокирован — для Control lab не нужен.

## 6. Когда resize → 16 ГБ

Если OOM, swap thrash, или технарь гоняет больше телеметрии:

1. Resize droplet → 8 vCPU / 16 GiB (диск можно не трогать для lab).
2. Убрать overlay: только `docker-compose.prod.yml`.
3. Опционально вернуть retention Kafka 168h.

## 7. Honesty

| Утверждение | Статус |
|---|---|
| Software Core stack поднимается в lab | цель этого runbook |
| Field Pilot-ready / editions `ga` field gates | **не** закрывается lab на FRA |
| AC2 ≥10k ev/s | только sizing-сервер 16/32 GiB |
