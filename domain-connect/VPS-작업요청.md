# Crayon Email VPS 작업 요청

운영 VPS의 Crayon Email이 Cloudflare Domain Connect 요청에 서명할 수 있도록 기존 개인키와 Docker Compose 설정을 확인해 주세요. 대상은 `/root/compose.yml`의 `mailserver` 서비스입니다.

공식 템플릿은 병합됐고 Cloudflare 온보딩 요청은 접수됐습니다. 현재는 **1단계 점검만** 부탁드립니다. 운영 서비스 재생성은 Cloudflare가 테스트 또는 운영 활성화를 안내하고, 두 DKIM 서명을 지원하는 앱 이미지가 게시된 뒤 진행해 주세요.

## 1. 지금 확인할 항목

VPS에서 아래 명령을 실행해 주세요. 기존 키를 사용하며 개인키 내용은 출력하지 않습니다.

```sh
cd /root
docker compose config -q
sudo test -s /etc/crayon-mail/domain-connect/dc1.der && echo '서명 키 파일 있음'
sudo stat -c '소유자=%u:%g 권한=%a' /etc/crayon-mail/domain-connect/dc1.der
sudo openssl rsa -inform DER -in /etc/crayon-mail/domain-connect/dc1.der -check -noout
```

준비 스크립트 기준 소유자는 `10001:10001`, 권한은 `400`입니다. 키가 없거나 검사에 실패하면 그 결과를 알려 주세요. DNS에 이미 공개키가 등록되어 있으므로 기존 키를 교체하려면 공개키도 함께 갱신해야 합니다.

현재 실행 중인 컨테이너의 마운트와 환경변수는 다음 명령으로 필요한 항목만 확인할 수 있습니다.

```sh
cid=$(docker compose ps -q mailserver)
docker inspect --format '{{range .Mounts}}{{if eq .Destination "/run/secrets/domain-connect.der"}}{{println .Source .Destination "RW=" .RW}}{{end}}{{end}}' "$cid"
docker inspect --format '{{range .Config.Env}}{{println .}}{{end}}' "$cid" | grep '^CRAYON_DOMAIN_CONNECT_KEY_FILE='
```

출력이 비어 있으면 해당 항목이 실행 중인 컨테이너에 아직 적용되지 않은 상태입니다. 이미 적용돼 있으면 중복으로 추가할 필요가 없습니다.

## 2. 활성화 안내와 앱 이미지 게시 후 적용

기존 `mailserver.environment`와 `mailserver.volumes` 목록에 아래 항목을 병합해 주세요. 환경변수에는 **컨테이너 내부 경로**를 지정합니다.

```yaml
environment:
  CRAYON_DOMAIN_CONNECT_KEY_FILE: /run/secrets/domain-connect.der
volumes:
  - /etc/crayon-mail/domain-connect/dc1.der:/run/secrets/domain-connect.der:ro
```

유지보수 시간에 아래 명령으로 메일 서버만 갱신해 주세요. 서비스 재생성 중에는 연결이 잠시 끊길 수 있습니다.

```sh
cd /root
docker compose config -q &&
docker compose pull mailserver &&
docker compose up -d --no-deps --wait mailserver
```

1단계의 컨테이너 점검을 다시 실행해 마운트가 `RW= false`이고 환경변수 값이 `/run/secrets/domain-connect.der`인지 확인해 주세요. 기존 포트 매핑 기준 웹 API도 확인해 주세요.

```sh
curl -fsSk --max-time 5 https://127.0.0.1:8444/api/setup
```

## 회신 요청

키 파일 유무·소유자·권한, 키 검사 결과, 읽기 전용 마운트 여부, 환경변수 적용 여부를 알려 주세요. 2단계까지 진행했다면 서비스 상태와 API 응답 여부도 부탁드립니다. 개인키 내용이나 전체 환경변수 출력은 회신에 포함하지 마세요.
