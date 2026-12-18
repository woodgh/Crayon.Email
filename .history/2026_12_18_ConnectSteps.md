# 도메인 연결 상태에 따라 갱신 버튼 위치가 달라짐

- 날짜: 2026-12-18

## 문제
등록된 도메인의 갱신 버튼이 도메인 선택기 옆에 표시되지 않았다.

## 원인
소유권 확인 대기 화면과 등록 완료 화면이 각각 갱신 버튼을 렌더링했다.

## 수정
| 파일 | 줄 | 내용 |
|---|---|---|
| `frontend/src/domains/ConnectSteps.svelte` | 16–17 | 기존 DNS 검증 동작을 상위 화면에서 호출할 수 있게 했다. |
| `frontend/src/domains/DomainConnections.svelte` | 40–46 | 헤더에서 선택한 도메인의 상태에 맞게 갱신한다. |
| `frontend/src/domains/ManualConnection.svelte` | 39–61 | 검증 중 상태를 공유하고 중복 요청을 방지한다. |

## 확인
프런트엔드 타입 검사, 테스트 및 빌드.
