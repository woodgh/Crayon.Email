# Crayon Email VPS 점검 요청

운영 VPS에서 Crayon Email이 정상 응답하고, Cloudflare가 템플릿을 활성화하면 원클릭 연결을 제공할 준비가 됐는지 확인해 주세요. 아래 명령은 조회 전용입니다. 이번 요청은 결과 회신까지이며 이미지 교체, 서비스 재시작, 키 생성은 별도 작업입니다.

## 1. 운영 컨테이너와 공개 주소

VPS의 root 셸에서 실행합니다.

```sh
cd /root
docker compose config -q && echo 'Compose 문법 정상'
docker compose ps -a mailserver
cid=$(docker compose ps -q mailserver)
curl -fsS --max-time 10 https://crayon.email/api/health && echo
```

기대 결과는 컨테이너가 실행 중이고 상태가 healthy이며, 공개 주소가 HTTP 200과 `{"status":"ready"}`를 반환하는 것입니다. 컨테이너가 중지되어 있으면 그 상태를 기록하고 다음 컨테이너 점검은 건너뜁니다.

## 2. 기존 서명 키와 마운트

```sh
key=/etc/crayon-mail/domain-connect/dc1.der
stat -c '소유자=%u:%g 권한=%a 크기=%s' "$key"
openssl rsa -inform DER -in "$key" -check -noout
docker inspect --format '{{range .Mounts}}{{if eq .Destination "/run/secrets/domain-connect.der"}}{{println .Source "->" .Destination "RW=" .RW}}{{end}}{{end}}' "$cid"
docker exec --user 10001:10001 "$cid" sh -c 'test -r /run/secrets/domain-connect.der && test -s /run/secrets/domain-connect.der && echo "앱 사용자 키 읽기 가능"'
```

소유자 `10001:10001`, 권한 `400`, `RSA key ok`, 지정된 키 파일의 마운트 `RW= false`, 앱 사용자 읽기 성공을 각각 확인합니다. 개인키 본문은 회신에 넣지 마세요.

## 3. Compose와 실행 중인 환경변수 비교

```sh
docker compose config --format json | python3 -c 'import json,sys; print(json.load(sys.stdin)["services"]["mailserver"].get("environment",{}).get("CRAYON_DOMAIN_CONNECT_KEY_FILE") or "미설정")'
docker inspect --format '{{range .Config.Env}}{{println .}}{{end}}' "$cid" | awk '/^CRAYON_DOMAIN_CONNECT_KEY_FILE=/{print;found=1} END{if(!found)print "미설정"}'
```

양쪽 모두 기대값은 `/run/secrets/domain-connect.der`입니다. Compose에만 있으면 실행 중인 컨테이너에는 아직 반영되지 않은 상태입니다. 양쪽 모두 없으면 다음 운영 변경 시 기존 `mailserver.environment`에 아래 한 줄을 추가하도록 보고해 주세요.

```yaml
CRAYON_DOMAIN_CONNECT_KEY_FILE: /run/secrets/domain-connect.der
```

## 4. Cloudflare와 앱의 활성화 상태

```sh
curl -sS --max-time 15 -w '\nHTTP %{http_code}\n' 'https://api.cloudflare.com/client/v4/dns/domainconnect/v2/domainTemplates/providers/crayon.email/services/mail'
```

| 결과 | 의미 |
|---|---|
| HTTP 200 | Cloudflare가 공개 조회에서 템플릿을 제공합니다. |
| HTTP 404 및 `unknown template` | 공개 활성화 대기 중입니다. VPS 점검은 별도로 정상 판정할 수 있습니다. |
| 타임아웃 또는 기타 응답 | 활성화 상태를 확정할 수 없습니다. 응답 코드나 오류를 기록해 주세요. |

관리자로 로그인한 뒤 서비스 DNS 카드의 **원클릭 연결(Cloudflare)** 상태도 확인해 주세요. 같은 로그인 세션에서 `/api/system/domain-connect`를 열면 `key_configured`, `active`, `checked_at`을 볼 수 있습니다. `key_configured`는 환경변수 설정 여부이므로 파일 읽기 여부는 2단계에서 따로 확인합니다. 앱은 404 결과를 한 시간 동안 캐시하므로 공개 API가 먼저 200으로 바뀔 수 있습니다.

## 회신 양식

| 항목 | 점검 결과 |
|---|---|
| 점검 일시 / 시간대 | |
| 컨테이너 상태 / 공개 헬스 응답 | |
| 키 권한 / RSA 검사 / 컨테이너 읽기 | |
| 마운트 경로 / RW | |
| 환경변수 — Compose / 실행 중인 컨테이너 | |
| Cloudflare HTTP 코드 / 관리자 카드 상태 | |
| 필요한 후속 작업 | |
