# 대기열 목록에 상태 사유가 중복 표시됨

- 날짜: 2026-12-15

## 문제
대기 중인 메일에서 상태 배지와 별도로 다음 시도 대기 중이라는 설명을 반복했다.

## 원인
넓은 화면은 상태 아래에 사유를, 좁은 화면은 요약 줄에 같은 사유를 출력했다.

## 수정
| 파일 | 줄 | 내용 |
|---|---|---|
| frontend/src/pages/MailQueue.svelte | 204 | 목록에는 상태 배지를 표시 |
| frontend/src/pages/MailQueue.svelte | 208 | 모바일 요약에는 시도 횟수만 표시 |
| frontend/src/pages/MailQueue.svelte | 234 | 상세 팝업에서 사유 확인 |

## 확인
Svelte 검사와 프런트엔드 빌드 통과.
