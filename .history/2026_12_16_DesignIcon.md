# 레이블 색상 직접 선택 아이콘 수정

- 날짜: 2026-12-16

## 문제
색상 직접 선택이 추가 버튼처럼 보였다.

## 원인
점선 원 안에 더하기 아이콘을 표시했다.

## 수정
| 파일 | 줄 | 내용 |
|---|---|---|
| `frontend/src/design/DesignIcon.svelte` | 11 | 스포이트 아이콘 추가 |
| `frontend/src/mailbox/MailLabels.svelte` | 71 | 직접 선택에 스포이트 표시 |

## 확인
Svelte 검사와 프런트엔드 빌드 통과.
