# 받은 메일 전달 확인 메일이 고객 도메인 이름으로 나감

- 날짜: 2026-12-16

## 문제
받은 메일 전달 주소를 확인하는 코드 메일이 support@crayon.email이 아니라 고객 주소(예: hello@ducky.build)에서 보내졌다. 받기만 연결한 도메인은 SPF·DKIM 레코드가 아직 없어서 Gmail 등에서 인증 실패로 거부되거나 스팸함으로 갈 수 있었다.

## 원인
`request_destination_for`가 확인 메일의 Return-Path·From과 큐의 발신자에 계정의 기본 주소를 그대로 썼다.

## 수정
| 파일 | 줄 | 내용 |
|---|---|---|
| `crates/core/src/forwarding.rs` | 6-7 | 알림 발신 주소의 로컬 부분 `support` 상수 추가 |
| `crates/core/src/forwarding.rs` | 225-229 | 서비스 도메인이 설정되어 있으면 `support@<서비스 도메인>`을 발신자로 씀(없으면 예전처럼 고객 주소) |
| `crates/core/src/forwarding.rs` | 239, 254 | 메일 머리글과 큐 발신자에 그 주소를 씀 |
| `crates/storage/src/tests.rs` | 5111-5123 | 확인 메일이 서비스 주소에서 나가는지 확인하는 시험 추가 |

## 확인
rmail-storage 전달 시험 14개, rmail-queue 30개, rmail-smtp delivery 2개 통과. 운영의 실제 수신(Gmail 도착)은 미검증.
