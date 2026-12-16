# Domain Connect 원클릭 요청이 템플릿에 없는 그룹을 요청함

- 날짜: 2026-12-16

## 문제
서명된 Domain Connect 적용 링크가 `groupId=mail`(DMARC가 없으면 `mail,dmarc`)을 보냈다. 템플릿의 그룹은 `receive`, `send`, `dmarc`라서 승인해도 MX·SPF·DKIM·소유권 레코드가 적용되지 않는다. 승인 뒤에는 항상 첫 화면으로 돌아왔다.

## 원인
템플릿을 받기·보내기 그룹으로 나눌 때 `domain_connect.rs`의 그룹 이름을 함께 바꾸지 않았다. `redirect_uri`는 도메인을 담지 않았다.

## 수정
| 파일 | 줄 | 내용 |
|---|---|---|
| `crates/web/src/domain_connect.rs` | 61-65 | 그룹을 `receive,send`(정책이 없으면 `,dmarc`)로 요청 |
| `crates/web/src/domain_connect.rs` | 66-77 | RSA DKIM 변수(`rsaselector`, `rsadkim`)를 넣고 `redirect_uri`를 `?connected=<도메인 ID>`로 바꿈 |
| `frontend/src/App.svelte` | 시작 처리 | `?connected=`로 돌아오면 그 도메인의 연결 화면을 엶 |

## 확인
`cargo test -p rmail-web` 통과(`finds_each_dkim_key_by_type` 포함). 템플릿 온라인 편집기에서 세 그룹 적용 결과(MX, `_crayon-verify` TXT, SPF, RSA·Ed25519 DKIM, DMARC) 확인. 실제 Cloudflare 승인은 활성화 전이라 미검증.
