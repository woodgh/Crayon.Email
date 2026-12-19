# 운영 Google 로그인 콜백 불일치

- 날짜: 2026-12-20

## 문제
운영 사이트에서 Google 로그인이 redirect_uri_mismatch로 중단됨.

## 원인
게이트웨이 설정이 꺼진 운영 사이트에서 로컬 Google 제공자를 표시함.

## 수정
| 파일 | 줄 | 내용 |
|---|---|---|
| frontend/src/auth/SsoButtons.svelte | 12–20 | SaaS 호스트에서 로컬 Google 제공자 제외 |
| frontend/src/services/cloudAuth.ts | 3–14 | 운영 호스트 판별 공유 |

## 확인
운영 사이트의 이전 콜백 주소와 Worker의 등록된 콜백 주소를 비교함.
