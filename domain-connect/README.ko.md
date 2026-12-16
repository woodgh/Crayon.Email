# Crayon Email 고객 도메인 연결

고객이 `admin@ducky.build`로 가입하는 경우, Crayon은 앱에 `ducky.build`와 첫 메일함을 만듭니다. 인터넷에서 그 주소로 메일을 받으려면 고객 도메인의 MX가 `mail.crayon.email`을 가리켜야 합니다. 발신 인증에 쓰는 SPF와 DKIM도 고객 도메인의 DNS에 등록합니다. 가입만으로 고객의 Cloudflare DNS가 변경되지는 않습니다.

## 고객이 선택할 수 있는 연결 방법

| 방법 | 고객이 하는 일 | 현재 상태 |
|---|---|---|
| DNS 파일 가져오기 | Crayon의 DNS 메뉴에서 존 파일을 내려받아 Cloudflare의 고객 도메인 영역에 가져옵니다. | 현재 사용 가능. API 토큰이 필요 없습니다. |
| Cloudflare API 토큰 | 도메인 개요에서 Cloudflare 연결을 열고, 해당 영역의 조회·DNS 편집 권한이 있는 토큰으로 변경 내용을 미리 본 뒤 적용합니다. | 현재 사용 가능. 가입 직후에는 토큰을 요구하지 않습니다. |
| Domain Connect | Crayon에서 연결을 시작하고 Cloudflare에 로그인해 해당 도메인의 DNS 변경을 승인합니다. | 앱과 템플릿 구현 완료. Cloudflare 활성화 대기 단계입니다. |
| Entri Connect | 외부 서비스가 제공하는 연결 화면에서 DNS 제공업체에 로그인합니다. | 검토 가능한 대안이며 Crayon에 연동되어 있지 않습니다. |

기존 메일 서비스에서 이전한다면 MX를 바꾸기 전에 받을 메일함을 준비하세요. MX 변경은 이후 수신 경로에 영향을 줍니다. SPF를 직접 등록하거나 가져올 때는 기존 발송 서비스의 권한을 유지하면서 같은 이름에 SPF 레코드가 하나만 남도록 확인하세요. [Cloudflare 존 파일 가져오기](https://developers.cloudflare.com/dns/manage-dns-records/how-to/import-and-export/)

## 고객 도메인에 적용할 레코드

아래는 Domain Connect 템플릿 기준입니다. DKIM 선택자와 공개키, 소유권 확인값은 도메인마다 다르므로 해당 도메인의 Crayon DNS 화면에서 확인합니다.

| 목적 | 고객 DNS의 이름 | 적용 내용 |
|---|---|---|
| 메일 수신 (`receive`) | `@` | MX 우선순위 10, 대상 `mail.crayon.email.` 승인하면 기존 MX는 이 값으로 바뀝니다. |
| 도메인 소유권 (`receive`) | `_crayon-verify` | 해당 도메인의 `crayon-verification=…` 값을 TXT로 게시합니다. 이름을 바꾸기 전에 만든 도메인은 `_rmail-verify`·`rmail-verification=…`을 그대로 씁니다. |
| 발신 서버 인증 (`send`) | `@` | SPF에 `include:_spf.crayon.email`을 추가합니다. 템플릿은 `SPFM`을 사용해 기존 SPF와 병합합니다. |
| 발신 서명 검증 (`send`) | `<RSA 선택자>._domainkey`, `<Ed25519 선택자>._domainkey` | DKIM 공개키 두 개를 TXT로 게시합니다. Gmail·Outlook은 Ed25519 서명을 아직 검증하지 않아 서버가 RSA-2048과 Ed25519로 함께 서명합니다. |
| 발신 인증 정책 (`dmarc`) | `_dmarc` | 조회 결과 정책이 없을 때만 초기값 `v=DMARC1; p=none`을 제안합니다. |

승인 링크는 `receive`·`send` 묶음을 한 번에 요청하고, DMARC 정책이 없을 때만 `dmarc`를 더합니다. 승인 후에는 `https://crayon.email/?connected=<도메인 ID>`로 돌아와 해당 도메인의 연결 화면을 열고 레코드를 다시 확인합니다.

운영 도메인의 `dc1.domainconnect.crayon.email`은 별도 용도입니다. Cloudflare가 **Crayon이 보낸 연결 요청의 서명**을 확인하는 공개키이므로 운영자가 한 번 등록합니다. 고객은 이 값을 복사할 필요가 없습니다. [실제 템플릿](crayon.email.mail.json)

## 운영 진행 상황

2026년 12월 16일 기준입니다.

- 공식 저장소에 템플릿 PR을 제출했습니다. 상태는 `OPEN / REVIEW_REQUIRED`입니다. [PR #4052](https://github.com/Domain-Connect/Templates/pull/4052)
- VPS에 운영 서명 키를 생성했고, Cloudflare 권한 DNS에서 공개키 TXT 두 조각을 확인했습니다. VPS의 Compose 설정도 문법 검사를 통과했습니다.
- 서명된 연결 요청을 만드는 앱 코드는 컨테이너 이미지로 게시했습니다. 운영 서명 키 환경변수는 Cloudflare 활성화 후 적용하도록 준비했습니다.

## 남은 순서

1. 공식 PR이 **병합**되면 `domain-connect@cloudflare.com`에 병합된 템플릿 링크, 공개키 TXT 이름, SVG 로고를 보냅니다. [영문 메일 초안](onboarding-email.md) · [Crayon 로고](../frontend/src/design/assets/crayon-favicon.svg)
2. Cloudflare가 테스트 또는 운영 활성화를 확인하면 VPS의 `mailserver`에 준비한 키를 읽기 전용으로 연결하고 `CRAYON_DOMAIN_CONNECT_KEY_FILE=/run/secrets/domain-connect.der`를 적용합니다. [Compose 설정 예시](README.md)
3. 테스트 도메인으로 연결을 승인하고 권한 DNS에서 MX·SPF·DKIM·소유권 TXT를 확인합니다. 외부 주소와 메일을 양방향으로 주고받아 실제 송수신을 검증합니다.
4. 고객에게 공개하기 전에 승인 후 원래 도메인 화면으로 복귀하는지, 재등록한 도메인에 예전 소유권 TXT가 남았을 때 안내가 정확한지 확인합니다.

Domain Connect는 공개 표준이며 Cloudflare는 이를 지원하는 DNS 제공업체입니다. 공식 템플릿 PR과 Cloudflare 활성화 요청은 운영자가 처리하며, 고객은 자기 도메인을 연결할 때 변경을 승인합니다. [Cloudflare 공식 등록 절차](https://developers.cloudflare.com/dns/reference/domain-connect/)
