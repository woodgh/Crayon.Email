# 도메인 연결 시 수신과 발신이 함께 적용됨

- 날짜: 2026-12-16

## 문제
수신만 선택해도 발신 인증 레코드까지 등록되고 승인 후 대상 도메인의 확인 화면이 열리지 않았다.

## 원인
MX와 SPF·DKIM이 같은 그룹에 있었고 복귀 URL에 대상 정보가 없었다.

## 수정
| 파일 | 줄 | 내용 |
|---|---|---|
| `crates/web/src/cloudflare_dns.rs` | 138 | 토큰 방식에서도 선택한 단계에 해당하는 변경만 미리보기와 적용에 포함 |
| `crates/web/src/domain_connect.rs` | 85 | 단계에 따라 요청 그룹과 서명된 복귀 URL 구성 |
| `domain-connect/crayon.email.mail.json` | 12 | 수신·발신 그룹 분리 |
| `frontend/src/App.svelte` | 358 | 로그인한 사용자의 도메인을 확인하고 연결 창으로 복귀 |

## 확인
Domain Connect 온라인 편집기에서 루트와 하위 호스트의 레코드 생성을 확인했다. 운영 Cloudflare 승인 왕복은 미검증.
