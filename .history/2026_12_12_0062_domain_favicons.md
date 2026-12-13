# 옛 스키마에서 올리는 마이그레이션 시험이 domain_favicons 때문에 실패함

- 날짜: 2026-12-12

## 문제
`cargo test -p rmail-storage`에서 스키마 버전을 낮춰 다시 올리는 시험 18개가
`table domain_favicons already exists`로 실패함.

## 원인
시험은 최신 표를 그대로 둔 채 `PRAGMA user_version`만 낮춰 마이그레이션을 다시 돌린다.
0062 마이그레이션만 `CREATE TABLE IF NOT EXISTS`가 아니라 `CREATE TABLE`이라 두 번째 실행에서 오류가 남.

## 수정
| 파일 | 줄 | 내용 |
|---|---|---|
| `migrations/0062_domain_favicons.sql` | 1 | `CREATE TABLE IF NOT EXISTS`로 바꿈 |

같은 이유로 새 0063 마이그레이션(`domain_signup`)도 처음부터 `IF NOT EXISTS`로 만듦.

## 확인
`cargo test --release -p rmail-storage -p rmail-core -p rmail-net -p rmail-web` 모두 통과(저장소 시험 148개).
